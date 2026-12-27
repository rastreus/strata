// Run with STRATA_ORACLE pointing at the Rust web/strata.wasm from aa6330d
// to compare every output byte as well as the loader contract.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');
const path = require('node:path');
const journey = require('./journey.json');

function host(file) {
  const module = new WebAssembly.Module(readFileSync(file));
  assert.deepEqual(WebAssembly.Module.imports(module), []);
  const e = new WebAssembly.Instance(module).exports;
  function send(name, raw) {
    const bytes = Buffer.from(raw);
    const p = e.wasm_alloc(bytes.length);
    Buffer.from(e.memory.buffer, p, bytes.length).set(bytes);
    const rc = e[name](p, bytes.length);
    e.wasm_dealloc(p, bytes.length);
    return rc;
  }
  function read(name) {
    const n = name === 'save' ? e.game_save_prepare() : e['game_' + name + '_len']();
    return Buffer.from(e.memory.buffer, e['game_' + name + '_ptr'](), n).toString();
  }
  return { e, send, read };
}

const candidate = process.env.STRATA_WASM || path.join(__dirname, '../web/strata.wasm');
const files = [candidate];
if (process.env.STRATA_ORACLE) files.push(process.env.STRATA_ORACLE);

test('the loader can open before init, keep all 64 seed bits and refuse input atomically', () => {
  const games = files.map(host);
  for (const { e, send, read } of games) {
    assert.equal(read('save'), '');
    assert.equal(read('view'), '');
    assert.equal(send('game_step', '"Confirm"'), -3);
    e.game_init(0x87654321, 0xfedcba98);
    const save = read('save');
    assert.ok(save.includes('"seed":' + 0xfedcba9887654321n));
    assert.equal(read('events'), '{"sounds":[],"events":[]}');
    const fresh = host(candidate);
    assert.equal(fresh.send('game_load', save.replace('"save_version":1,', '')), 0);
    assert.equal(fresh.read('events'), '{"sounds":[],"events":["loaded"]}');
    assert.equal(fresh.read('save'), save);
    assert.equal(fresh.read('view'), read('view'));
    const before = ['view', 'events', 'save'].map(read);
    for (const name of ['game_load', 'game_step']) {
      assert.equal(send(name, [255]), -1);
      for (const bad of ['', '{}', 'null', '"Confirm"!', '{"Move":"North"}',
        '{"Lead":4294967296}', '{"NewRun":{"seed":1,"seed":2}}',
        '{"TendCompanion":{"index":0}}', save.replace('"save_version":1', '"save_version":2')]) {
        assert.equal(send(name, bad), -2);
      }
    }
    assert.deepEqual(['view', 'events', 'save'].map(read), before);
  }
});

test('the browser reads commands outside the journey and a pre-revision map', () => {
  for (const { e, read, send } of files.map(host)) {
    e.game_init(42, 0);
    const old = JSON.parse(read('save'));
    delete old.run.map_revision;
    delete old.run.heard;
    old.player.x = 14;
    old.player.y = 2;
    assert.equal(send('game_load', JSON.stringify(old)), 0);
    const { player } = JSON.parse(read('save'));
    assert.deepEqual([player.x, player.y], [7, 11]);
    for (const cmd of [
      '"NewGame"', '"OpenMenu"', '{"MenuTab":1}', '{"Select":2}', '{"Lead":0}',
      '{"TendCompanion":{"kind":"Feed","index":0}}',
      '{"SwapParty":{"sanctuary_idx":0,"party_idx":0}}',
      '{"UseFieldItem":"Tidestone"}', '"Cancel"', '{"Interact":"Left"}',
      '{"BattleAction":{"SwapCompanion":0}}', '{"BattleAction":{"Item":"SaltBiscuit"}}',
      '{"BattleAction":"Speak"}', '"ContinueAfterVictory"',
      '{"NewRun":{"echo":"quiet","seed":18446744073709551615}}',
    ]) assert.equal(send('game_step', cmd), 0, cmd);
    assert.ok(read('save').includes('"seed":18446744073709551615'));
  }
});

test('the browser plays the whole journey across saves and reopens', () => {
  const games = files.map(host);
  for (const { e } of games) e.game_init(42, 0);
  for (const [i, command] of journey.entries()) {
    const raw = JSON.stringify(command);
    for (const g of games) assert.equal(g.send('game_step', raw), 0, raw);
    const save = games[0].read('save');
    if (games.length === 2) {
      for (const name of ['view', 'events', 'save']) {
        assert.ok(games[0].read(name) === games[1].read(name), name + ' at ' + i);
      }
    }
    if (i % 97 === 0) {
      for (const g of games) {
        const view = g.read('view');
        assert.equal(g.send('game_load', save), 0);
        assert.equal(g.read('view'), view);
        assert.equal(g.read('save'), save);
      }
    }
  }
  const end = JSON.parse(games[0].read('save'));
  assert.equal(end.turn, journey.length - 1);
  assert.equal(end.mode, 'Victory');
  assert.equal(end.visited_beats.length, 12);
});

test('Journal queries reveal a walked bit and bounded depth without changing the session', () => {
  const { e, send, read } = host(candidate);
  e.game_init(42, 0);
  const saved = JSON.parse(read('save'));
  saved.run.walked = ['a'];
  saved.run.familiar = { a: ['met:1', 'met:2', 'read:1'], b: ['a', 'b', 'c', 'd'] };
  assert.equal(send('game_load', JSON.stringify(saved)), 0);
  const before = read('save');
  assert.equal(send('game_walked', 'a'), 1);
  assert.equal(send('game_walked', 'b'), 0);
  assert.equal(send('game_familiarity', 'a'), 2);
  assert.equal(send('game_familiarity', 'b'), 3);
  assert.equal(send('game_familiarity', 'c'), 0);
  assert.equal(read('save'), before);
});

test('the page can keep playing after a refused command and a refused save', async () => {
  const page = {};
  const loader = readFileSync(path.join(__dirname, '../web/strata-wasm.js'), 'utf8');
  const bytes = readFileSync(candidate);
  const fetch = async () => new Response(bytes, { headers: { 'Content-Type': 'application/wasm' } });
  new Function('window', 'fetch', loader)(page, fetch);
  const game = await page.StrataWasm.load('web/strata.wasm');
  const title = game.init(0xfedcba9887654321n);
  const before = game.save();
  assert.ok(before.includes('"seed":' + 0xfedcba9887654321n));
  assert.throws(() => game.step({ Move: 'North' }), /game_step failed \(-2\)/);
  assert.equal(game.load('{}'), null);
  assert.deepEqual(game.view(), title);
  assert.equal(game.save(), before);
  const next = game.step('NewGame').view;
  assert.notDeepEqual(next, title);
  assert.deepEqual(game.load(before), title);
  assert.deepEqual(game.step('NewGame').view, next);
});
