// Real replies from the journey. Turn the pages by hand, compare the save and
// the words on the glass, including near the end of the journey on a phone.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { launch, missing } = require('./chrome.js');
const journey = require('./journey.json');

test('turning long replies leaves the picture, type and save alone', { skip: missing }, async t => {
  const chrome = await launch();
  t.after(() => chrome.close());
  for (const width of [320, 390, 1280]) {
    const page = await chrome.open('./', { width, height: width === 320 ? 568 : 844, touch: width < 500, still: true });
    await page.until('window.StrataGame');
    const results = await page.run(async trace => {
      await document.fonts.ready;
      const game = StrataGame, oracle = await StrataWasm.load('web/strata.wasm');
      oracle.init(42);
      const samples = {};
      for (const cmd of trace) {
        const { view: v } = oracle.step(cmd);
        if (v.dialogue?.choices.length === 6) samples.talk = oracle.save();
        if (v.battle?.log.join(' ').length > 260) samples.log = oracle.save();
        if (v.ending) samples.end = oracle.save();
      }
      const words = [], boxes = [], proto = CanvasRenderingContext2D.prototype;
      const write = proto.fillText, fill = proto.fillRect;
      proto.fillText = function (text, x, y, max) {
        words.push({ text, x, y, size: parseFloat(this.font.match(/([\d.]+)px/)[1]) });
        return write.call(this, text, x, y, max);
      };
      proto.fillRect = function (x, y, w, h) {
        if (this.canvas.id === 'strata-canvas' && w > 440 && w < 480) boxes.push([y, h]);
        return fill.call(this, x, y, w, h);
      };
      const result = {};
      function key(name) {
        document.body.dispatchEvent(new KeyboardEvent('keydown', { key: name, bubbles: true }));
      }
      for (const [mode, raw] of Object.entries(samples)) {
        words.length = boxes.length = 0;
        const v = game.load(raw);
        const want = mode === 'talk' ? [v.dialogue.text, ...v.dialogue.choices] :
          mode === 'log' ? v.battle.log : v.ending.lines;
        const seen = [];
        const canvas = document.querySelector('#strata-canvas');
        const picture = () => {
          const data = canvas.getContext('2d').getImageData(0, 0, canvas.width, canvas.height / 4).data;
          const ink = new Uint32Array(data.buffer);
          return ink.some(pixel => pixel !== ink[0]);
        };
        let count = 0;
        while (true) {
          const mark = words.find(w => w.text.startsWith('‹  '));
          const lines = words.filter(w => w.y > (mode === 'talk' ? 210 : 120) && want.some(line => line.includes(w.text)) && w.text.length > 1);
          if (!picture()) throw Error(mode + ' lost the picture');
          if (game.save() !== raw) throw Error(mode + ' spent a turn');
          if (mode !== 'end' && !boxes.some(([top, h]) => mode === 'talk' ?
            top === 184 && h === 126 : top === 186 && h === 98)) throw Error(mode + JSON.stringify(boxes));
          if (lines.length > (mode === 'talk' ? 4 : mode === 'log' ? 3 : 5)) throw Error(mode + JSON.stringify(lines));
          if (lines.some(w => w.y < (mode === 'end' ? 130 : 190) || w.y > (mode === 'end' ? 240 : mode === 'talk' ? 306 : 260))) throw Error('outside the seat');
          seen.push(...lines);
          count++;
          if (!mark || count === Number(mark.text.split('/')[1].trim().split(' ')[0])) break;
          if (count > 12) throw Error('stuck on a page');
          words.length = boxes.length = 0;
          key('ArrowRight');
        }
        result[mode] = { count, complete: seen.map(w => w.text).join(' ') === want.join(' '),
          sizes: [...new Set(seen.map(w => w.size))] };
        if (mode === 'talk') {
          key('ArrowDown');
          key('ArrowUp');
          if (game.save() !== raw) throw Error('answer cursor changed the save');
          key('ArrowLeft');
          key('ArrowRight');
          const index = v.dialogue.choices.findIndex(c => document.querySelector('#strata-live').textContent.includes('› ' + c));
          if (index < 0) throw Error('no answer marked');
          oracle.load(raw);
          oracle.step({ Select: index });
          key('Enter');
          if (oracle.save() !== game.save()) throw Error('wrong answer');
        }
      }
      return result;
    }, journey);
    assert.deepEqual(Object.keys(results).sort(), ['end', 'log', 'talk']);
    for (const [mode, result] of Object.entries(results)) {
      assert.ok(result.complete && result.count >= (mode === 'end' && width === 1280 ? 1 : 2), JSON.stringify({ mode, width, result }));
      assert.deepEqual(result.sizes, [width < 500 ? 17 : 12]);
    }
    assert.deepEqual(page.errors, []);
  }
});

test('the system menu and every controller page fit and work from the deck', { skip: missing }, async t => {
  const chrome = await launch();
  t.after(() => chrome.close());
  for (const width of [320, 390, 1280]) {
    const page = await chrome.open('./', { width, height: width === 320 ? 568 : 844, touch: true });
    await page.until('window.StrataGame');
    const result = await page.run(() => {
      ashore(42);
      const tap = key => document.querySelector('[data-deck="' + key + '"]').click();
      tap('b');
      tap('left');
      tap('down');
      tap('down');
      const before = StrataGame.save();
      tap('a');
      const still = document.querySelector('.game-cabinet').classList.contains('is-still');
      tap('down');
      tap('a');
      const panel = document.querySelector('#strata-pad-panel');
      const pages = [], keys = [];
      for (let i = 0; i < 6; i++) {
        if (panel.hidden || panel.scrollHeight > panel.clientHeight || panel.scrollWidth > panel.clientWidth) throw Error('Controller ' + i);
        pages.push(panel.querySelector('#strata-pad-page').textContent);
        for (const el of panel.querySelectorAll('.pad-row')) if (el.offsetHeight) keys.push(el.dataset.action);
        tap('right');
      }
      tap('b');
      return [pages, keys, StrataPad.ACTIONS.map(a => a.id), still, StrataGame.save() === before, StrataGame.screen()];
    });
    assert.deepEqual(result, [['1/6', '2/6', '3/6', '4/6', '5/6', '6/6'], result[2], result[2], true, true, 'menu']);
    assert.deepEqual(page.errors, []);
  }
});

test('the whole book costs no turns, and an action costs exactly its own', { skip: missing }, async t => {
  const chrome = await launch();
  t.after(() => chrome.close());
  const page = await chrome.open('./', { width: 320, height: 568, touch: true, still: true });
  await page.until('window.StrataGame');
  const outcome = await page.run(async trace => {
    const oracle = await StrataWasm.load('web/strata.wasm');
    oracle.init(42);
    let latest;
    for (const cmd of trace) {
      if (oracle.step(cmd).view.mode === 'overworld') latest = oracle.save();
    }
    const game = StrataGame;
    game.load(latest);
    const tap = key => document.querySelector('[data-deck="' + key + '"]').click();
    const paper = document.querySelector('#strata-menu-panel');
    tap('b');
    const sizes = [];
    for (const name of ['Journal', 'Party', 'Bag']) {
      if (paper.getAttribute('aria-label') !== name) throw Error(name);
      sizes.push(+paper.dataset.entries);
      for (let i = 0; i < +paper.dataset.entries; i++) {
        if (+paper.dataset.entry !== i) throw Error(name + " skipped " + i);
        if (paper.scrollHeight > paper.clientHeight || paper.scrollWidth > paper.clientWidth) throw Error(name + ' ' + paper.dataset.entry);
        tap('down');
      }
      tap('right');
    }
    if (game.screen() !== 'bestiary') throw Error('missing Bestiary');
    tap('down');
    tap('a');
    tap('a');
    tap('right');
    tap('right');
    tap('b');
    if (game.save() !== latest || game.screen() !== 'overworld') throw Error('reading spent a turn');
    game.choose('party');
    tap('down');
    tap('a');
    tap('right');
    tap('a');
    oracle.load(latest);
    oracle.step({ Lead: 1 });
    if (game.save() !== oracle.save()) throw Error('wrong companion or extra turns');
    return sizes;
  }, journey);
  assert.deepEqual(outcome, [98, 39, 10]);
  assert.deepEqual(page.errors, []);
});

test('Speak keeps the battle above its words and the sub-actions stay below it', { skip: missing }, async t => {
  const chrome = await launch();
  t.after(() => chrome.close());
  const page = await chrome.open('./', { width: 320, height: 568, touch: true, still: true });
  await page.until('window.StrataGame');
  await page.run(async trace => {
    const game = await StrataWasm.load('web/strata.wasm');
    game.init(42);
    for (const cmd of trace) {
      const v = game.step(cmd).view;
      if (v.battle?.can_speak && v.battle.outcome === 'ongoing' && v.party.length > 1) {
        StrataGame.load(game.save());
        return;
      }
    }
    throw Error('no battle with Speak');
  }, journey);
  await page.until("performance.getEntriesByType('resource').some(e => e.name.endsWith(StrataGame.view().battle.enemy_svg))");
  const seen = await page.run(() => {
    const game = StrataGame, canvas = document.querySelector('#strata-canvas');
    const stage = () => {
      const h = canvas.width / 480 * 174;
      const data = canvas.getContext('2d').getImageData(0, 0, canvas.width, h).data;
      return new Uint32Array(data.buffer);
    };
    const first = stage();
    const same = () => stage().every((pixel, i) => pixel === first[i]);
    const save = game.save();
    const rows = [];
    for (const id of ['act', 'item', 'swap']) {
      if (!game.choose(id)) continue;
      rows.push([id, same(), game.choices().some(c => c.id === 'back')]);
      game.choose('back');
    }
    const unchanged = game.save() === save;
    game.choose('speak');
    return [rows, unchanged, game.view().mode, same(), game.view().dialogue.speaker === game.view().battle.enemy_name];
  });
  assert.deepEqual(seen, [[['act', true, true], ['item', true, true], ['swap', true, true]], true, 'dialogue', true, true]);
  assert.deepEqual(page.errors, []);
});
