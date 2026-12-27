// Live cross-platform save interchange between browser localStorage['strata-save-v1']
// (in headless Chrome under /strata/) and Playdate /Data/com.rastreus.strata/journey.json
// (executed by the real Blood Playdate cartridge via target/blood/play/host-interchange).
const { test } = require('node:test');
const assert = require('node:assert/strict');
const { execFileSync } = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { launch, missing } = require('./chrome.js');
const journey = require('./journey.json');

const ROOT = path.join(__dirname, '..');
const SITE_ROOT = process.env.STRATA_ROOT || ROOT;
const ASSETS = path.join(ROOT, 'target/blood/play/cartridge-assets');
const HOST_BIN = process.env.INTERCHANGE_HOST || path.join(ROOT, 'target/blood/play/host-interchange');
const CLI_BIN = path.join(ROOT, 'target/release/strata-cli');
const SAVE_KEY = 'strata-save-v1';

const hasHost = () => {
  if (fs.existsSync(HOST_BIN) && fs.existsSync(path.join(ASSETS, 'Strata-10.fnt'))) return true;
  if (process.env.INTERCHANGE_HOST) return false;
  try {
    execFileSync('sh', [path.join(ROOT, 'blood/play/interchange.sh'), '--build-only'], { stdio: 'pipe' });
    return fs.existsSync(HOST_BIN) && fs.existsSync(path.join(ASSETS, 'Strata-10.fnt'));
  } catch {
    return false;
  }
};

const skipReason = missing || (!hasHost() ? 'needs Blood Playdate host-interchange binary' : false);

function makeWasm() {
  const { exports: w } = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(path.join(ROOT, 'web/strata.wasm'))));
  const read = k => {
    const n = k === 'save' ? w.game_save_prepare() : w[`game_${k}_len`]();
    return Buffer.from(w.memory.buffer, w[`game_${k}_ptr`](), n).toString();
  };
  const step = cmd => {
    const raw = Buffer.from(JSON.stringify(cmd));
    const p = w.wasm_alloc(raw.length);
    new Uint8Array(w.memory.buffer, p, raw.length).set(raw);
    const rc = w.game_step(p, raw.length);
    w.wasm_dealloc(p, raw.length);
    assert.equal(rc, 0, JSON.stringify(cmd));
    return JSON.parse(read('view'));
  };
  const load = raw => {
    const b = Buffer.from(raw);
    const p = w.wasm_alloc(b.length);
    new Uint8Array(w.memory.buffer, p, b.length).set(b);
    const rc = w.game_load(p, b.length);
    w.wasm_dealloc(p, b.length);
    return rc;
  };
  w.game_init(42, 0);
  return { w, read, step, load, save: () => read('save'), view: () => JSON.parse(read('view')) };
}

function makeDataDir(t) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'strata-ic-'));
  const dir = path.join(root, 'Data/com.rastreus.strata');
  fs.mkdirSync(dir, { recursive: true });
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  return dir;
}

function runPlaydate(dataDir, overwrite, script) {
  const out = execFileSync(HOST_BIN, [ASSETS, dataDir, overwrite ? '1' : '0', script], { encoding: 'utf8' });
  const parsed = JSON.parse(out.trim().split('\n').pop());
  assert.equal(parsed.ok, true);
  // Assert no leftover temp files remain on the Playdate data disk
  const files = fs.readdirSync(dataDir);
  assert.ok(!files.includes('new.tmp'), `leftover new.tmp: ${files}`);
  assert.ok(!files.includes('old.tmp'), `leftover old.tmp: ${files}`);
  return parsed;
}

async function openWithSave(chrome, saveText) {
  const page = await chrome.open('./', { width: 1280, height: 800, still: true });
  await page.until('window.StrataGame');
  if (saveText !== null) {
    await page.run((k, v) => localStorage.setItem(k, v), SAVE_KEY, saveText);
    await page.go('./');
    await page.until('window.StrataGame');
    const titleChoices = await page.run(() => StrataGame.choices().map(c => c.id));
    assert.ok(titleChoices.includes('continue'), 'title did not offer Continue for injected save');
    await page.run(() => StrataGame.choose('continue'));
    await page.until('StrataGame.view().mode !== "title"');
  }
  return page;
}

function ensureCli() {
  if (!fs.existsSync(CLI_BIN)) {
    execFileSync('cargo', ['build', '--locked', '--release', '-p', 'strata-cli'], { cwd: ROOT, stdio: 'pipe' });
  }
}

test('Act I, Act II, Act III, dialogue and battle saves round-trip byte-identically', { skip: skipReason }, async t => {
  const wasm = makeWasm();
  const wanted = new Set([11, 35, 246, 711, 1306, 1799, 2354, 2905, 4062, 4311]);
  const checkpoints = [];
  let gotDialogue = false;
  let gotBattle = false;

  for (let i = 0; i < journey.length; i++) {
    const view = wasm.step(journey[i]);
    const idx = i + 1;
    if (wanted.has(idx)) {
      checkpoints.push({
        label: `cmd-${idx}-${view.map.id}-${view.act}`,
        idx,
        view,
        save: wasm.save(),
        nextCmd: journey[idx],
        afterCmd: journey[idx + 1],
      });
    }
    if (!gotDialogue && view.mode === 'dialogue' && view.dialogue.choices.length === 0 && view.map.id === 'shallows') {
      gotDialogue = true;
      checkpoints.push({ label: `dialogue-${idx}-${view.map.id}`, idx, view, save: wasm.save() });
    }
    if (!gotBattle && view.mode === 'battle' && view.battle.outcome === 'ongoing' && view.map.id === 'grown') {
      gotBattle = true;
      checkpoints.push({ label: `battle-${idx}-${view.map.id}`, idx, view, save: wasm.save() });
    }
  }
  assert.equal(checkpoints.length, 12, 'expected 10 act/map checkpoints + 1 dialogue + 1 battle');

  // Compute oracle post-move and post-second-command saves for every overworld checkpoint.
  const MOVE_KEYS = { Up: 'U', Right: 'R,U', Down: 'D', Left: 'L,U' };
  for (const cp of checkpoints) {
    if (cp.view.mode === 'overworld' && cp.nextCmd && cp.nextCmd.Move) {
      const o = makeWasm();
      assert.equal(o.load(cp.save), 0);
      o.step(cp.nextCmd);
      cp.afterNextMoveSave = o.save();
      o.step(cp.afterCmd);
      cp.afterTwoCmdsSave = o.save();
    }
  }

  const chrome = await launch({ root: SITE_ROOT });
  t.after(() => chrome.close());

  for (let cIdx = 0; cIdx < checkpoints.length; cIdx++) {
    const cp = checkpoints[cIdx];
    const overwrite = cIdx % 2; // exercise both Playdate OS 3.1.2 (0) and POSIX (1) rename paths
    const dataDir = makeDataDir(t);
    const journeyFile = path.join(dataDir, 'journey.json');

    // 1. Load checkpoint in live Chrome & persist to localStorage['strata-save-v1']
    const page1 = await chrome.open('./', { width: 1280, height: 800, still: true });
    await page1.until('window.StrataGame');
    const loaded = await page1.run(raw => {
      const v = StrataGame.load(raw);
      StrataGame.persist();
      return { view: v, stored: localStorage.getItem('strata-save-v1'), save: StrataGame.save() };
    }, cp.save);
    assert.equal(loaded.stored, cp.save, `${cp.label}: localStorage drift on save`);
    assert.equal(loaded.save, cp.save, `${cp.label}: StrataGame.save drift`);
    assert.deepEqual(page1.errors, [], cp.label);

    // 2. Write browser localStorage verbatim to /Data/com.rastreus.strata/journey.json
    fs.writeFileSync(journeyFile, loaded.stored, 'utf8');

    // 3. Playdate Continue + harmless look/book/crank (must NOT mutate save) + Save
    const pdScript = cp.view.mode === 'overworld'
      ? 'A,C17,C-17,SETTLE,B,C46,B,SAVE'
      : 'A,C17,C-17,SETTLE,SAVE';
    const pd1 = runPlaydate(dataDir, overwrite, pdScript);
    const afterPdSame = fs.readFileSync(journeyFile, 'utf8');
    assert.equal(afterPdSame, loaded.stored, `${cp.label}: Playdate altered save on load/crank/book/save`);
    if (cp.view.mode === 'overworld') {
      assert.equal(pd1.country, true, `${cp.label}: Playdate did not render country`);
    }

    // 4. Advance Playdate on every overworld checkpoint across Act I-III, reload in Chrome,
    //    advance one more command in Chrome, persist to localStorage, and reload on Playdate.
    if (cp.view.mode === 'overworld' && cp.afterNextMoveSave) {
      const moveKeys = MOVE_KEYS[cp.nextCmd.Move];
      assert.ok(moveKeys, `${cp.label}: unmapped move ${JSON.stringify(cp.nextCmd)}`);
      runPlaydate(dataDir, overwrite, `A,${moveKeys},SAVE`);
      const pdMoved = fs.readFileSync(journeyFile, 'utf8');
      assert.notEqual(pdMoved, afterPdSame, `${cp.label}: Playdate move did not advance save`);
      assert.equal(pdMoved, cp.afterNextMoveSave, `${cp.label}: Playdate continuation differed from Wasm`);

      const page2 = await openWithSave(chrome, pdMoved);
      const web2 = await page2.run(cmd => {
        const before = StrataGame.save();
        StrataGame.step(cmd);
        StrataGame.persist();
        return {
          before,
          after: StrataGame.save(),
          stored: localStorage.getItem('strata-save-v1'),
        };
      }, cp.afterCmd);
      assert.equal(web2.before, pdMoved, `${cp.label}: Chrome failed byte-identical resume from Playdate`);
      assert.equal(web2.stored, web2.after, `${cp.label}: Chrome failed to persist continuation`);
      assert.equal(web2.after, cp.afterTwoCmdsSave, `${cp.label}: Chrome continuation differed from Wasm`);
      assert.deepEqual(page2.errors, [], `${cp.label} resume`);

      // Hand Chrome's continued save back to Playdate and verify byte-identical reload + save
      fs.writeFileSync(journeyFile, web2.stored, 'utf8');
      runPlaydate(dataDir, overwrite, 'A,SAVE');
      assert.equal(fs.readFileSync(journeyFile, 'utf8'), web2.stored, `${cp.label}: Playdate round-trip back differed`);
    } else {
      // Fresh Chrome context loads straight from Playdate journey.json via localStorage
      const page2 = await openWithSave(chrome, afterPdSame);
      const web2 = await page2.run(() => ({
        save: StrataGame.save(),
        mode: StrataGame.view().mode,
        map: StrataGame.view().map.id,
        beats: StrataGame.view().beats_visited,
      }));
      assert.equal(web2.save, afterPdSame, `${cp.label}: Chrome failed byte-identical resume`);
      assert.equal(web2.mode, cp.view.mode);
      assert.equal(web2.map, cp.view.map.id);
      assert.equal(web2.beats, cp.view.beats_visited);
      assert.deepEqual(page2.errors, [], `${cp.label} resume`);
    }
  }
});

test('Playdate-originated journey round-trips through browser localStorage and back', { skip: skipReason }, async t => {
  const dataDir = makeDataDir(t);
  const journeyFile = path.join(dataDir, 'journey.json');

  // Start fresh on Playdate (empty data dir, non-overwriting rename), cross from Portitor, step, save
  const pdStart = runPlaydate(dataDir, 0, 'A,ADVANCE_TALK,U,R,U,C20,SETTLE,SAVE');
  assert.equal(pdStart.country, true);
  assert.ok(fs.existsSync(journeyFile), 'Playdate did not create journey.json');
  const pdSave1 = fs.readFileSync(journeyFile, 'utf8');

  // Resume inside fresh Chrome via localStorage['strata-save-v1']
  const chrome = await launch({ root: SITE_ROOT });
  t.after(() => chrome.close());
  const page = await openWithSave(chrome, pdSave1);

  const webCheck = await page.run(() => {
    const before = StrataGame.save();
    // Free camera look + Bestiary/Journal must NOT touch the save
    document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }));
    document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'b', bubbles: true }));
    document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    const afterLook = StrataGame.save();
    // Advance one step in browser and persist to localStorage
    StrataGame.step({ Move: 'Up' });
    StrataGame.persist();
    return {
      before,
      afterLook,
      afterStep: StrataGame.save(),
      stored: localStorage.getItem('strata-save-v1'),
    };
  });
  assert.equal(webCheck.before, pdSave1, 'Chrome resume differed from Playdate-originated save');
  assert.equal(webCheck.afterLook, pdSave1, 'Browser look/Bestiary altered Playdate save');
  assert.equal(webCheck.stored, webCheck.afterStep, 'Browser failed to persist step to localStorage');
  assert.notEqual(webCheck.afterStep, pdSave1, 'Step did not advance journey');
  assert.deepEqual(page.errors, []);

  // Copy updated browser localStorage save back to Playdate and continue
  fs.writeFileSync(journeyFile, webCheck.stored, 'utf8');
  runPlaydate(dataDir, 0, 'A,SAVE');
  const pdSave2 = fs.readFileSync(journeyFile, 'utf8');
  assert.equal(pdSave2, webCheck.stored, 'Playdate failed byte-identical resume from browser step');
});

test('all five endings round-trip byte-identically across Victory and ContinueAfterVictory', { skip: skipReason }, async t => {
  ensureCli();
  const profiles = [
    ['befriend', 'The Chord Held'],
    ['fight', 'The Struck Bell'],
    ['opportunist', 'The Tide on Loan'],
    ['quiet', 'The Open Quiet'],
    ['idler', 'The Traded Quilt'],
  ];

  const chrome = await launch({ root: SITE_ROOT });
  t.after(() => chrome.close());

  for (const [profile, title] of profiles) {
    const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'strata-trace-'));
    t.after(() => fs.rmSync(tmp, { recursive: true, force: true }));
    const traceFile = path.join(tmp, `${profile}.json`);
    execFileSync(CLI_BIN, ['--run', profile, '--seed', '42', '--trace', traceFile], { stdio: 'pipe' });
    const trace = JSON.parse(fs.readFileSync(traceFile, 'utf8'));

    const wasm = makeWasm();
    let endView;
    for (const cmd of trace) endView = wasm.step(cmd);
    assert.equal(endView.mode, 'victory', profile);
    assert.equal(endView.ending.title, title, profile);
    const victorySave = wasm.save();

    wasm.step('ContinueAfterVictory');
    const postSave = wasm.save();

    // Browser persists Victory save to localStorage['strata-save-v1']
    const page1 = await chrome.open('./', { width: 1280, height: 800, still: true });
    await page1.until('window.StrataGame');
    const stored = await page1.run(raw => {
      StrataGame.load(raw);
      StrataGame.persist();
      return localStorage.getItem('strata-save-v1');
    }, victorySave);
    assert.equal(stored, victorySave, `${profile}: browser Victory localStorage drift`);
    assert.deepEqual(page1.errors, [], profile);

    // Playdate loads Victory, renders ending title, saves byte-identically
    const dataDir = makeDataDir(t);
    const journeyFile = path.join(dataDir, 'journey.json');
    fs.writeFileSync(journeyFile, stored, 'utf8');
    const pdVic = runPlaydate(dataDir, 0, 'A,SAVE');
    assert.ok(pdVic.words.includes(title), `${profile}: Playdate did not show ${title}`);
    assert.equal(fs.readFileSync(journeyFile, 'utf8'), stored, `${profile}: Playdate altered Victory save`);

    // Playdate advances past ending (ContinueAfterVictory) -> fresh Chrome resumes post-victory overworld
    runPlaydate(dataDir, 0, 'A,ADVANCE_ENDING,SAVE');
    const pdPost = fs.readFileSync(journeyFile, 'utf8');
    assert.equal(pdPost, postSave, `${profile}: Playdate ContinueAfterVictory differed from Wasm`);

    const page2 = await openWithSave(chrome, pdPost);
    const webPost = await page2.run(() => ({
      save: StrataGame.save(),
      mode: StrataGame.view().mode,
      beats: StrataGame.view().beats_visited,
    }));
    assert.equal(webPost.mode, 'overworld', `${profile}: post-victory mode`);
    assert.equal(webPost.beats, 12, `${profile}: post-victory beats`);
    assert.equal(webPost.save, pdPost, `${profile}: Chrome post-victory differed from Playdate`);
    assert.deepEqual(page2.errors, [], `${profile} post-victory`);
  }
});

test('legacy save migration and Playdate old.tmp recovery produce byte-identical saves', { skip: skipReason }, async t => {
  const wasm = makeWasm();
  for (let i = 0; i < 82; i++) wasm.step(journey[i]);
  const legacyObj = JSON.parse(wasm.save());
  delete legacyObj.run.map_revision;
  delete legacyObj.run.heard;
  legacyObj.player.x = 14;
  legacyObj.player.y = 2;
  const legacyRaw = JSON.stringify(legacyObj);

  // Place ONLY at old.tmp (simulating power loss between backup rename and replacement rename)
  const dataDir = makeDataDir(t);
  const oldFile = path.join(dataDir, 'old.tmp');
  const journeyFile = path.join(dataDir, 'journey.json');
  fs.writeFileSync(oldFile, legacyRaw, 'utf8');

  runPlaydate(dataDir, 0, 'A,SAVE');
  assert.ok(fs.existsSync(journeyFile), 'Playdate failed to recover journey.json from old.tmp');
  const pdMigrated = fs.readFileSync(journeyFile, 'utf8');
  const pdParsed = JSON.parse(pdMigrated);
  assert.equal(pdParsed.run.map_revision, 1, 'Playdate did not migrate map_revision');
  assert.deepEqual([pdParsed.player.x, pdParsed.player.y], [7, 11], 'Playdate did not reset legacy coords');

  // Same legacy save in Chrome localStorage migrates to byte-identical JSON
  const chrome = await launch({ root: SITE_ROOT });
  t.after(() => chrome.close());
  const page = await openWithSave(chrome, legacyRaw);
  const webMigrated = await page.run(() => {
    StrataGame.persist();
    return localStorage.getItem('strata-save-v1');
  });
  assert.equal(webMigrated, pdMigrated, 'Browser and Playdate migrated legacy save differently');
  assert.deepEqual(page.errors, []);
});

// ---------- The phone ----------
//
// Its own Blood, store and disk, built for the iOS simulator and run there by
// `bash ios/saves.sh --build-only`, over real files, with the scripts of the
// Playdate's host. ios/saves-app.sh has the same trips through the app by touch.
const IOS_HOST = process.env.INTERCHANGE_IOS || path.join(ROOT, 'target/ios/saves/ios-host');
const phoneSkip = skipReason || (!fs.existsSync(IOS_HOST) ? 'needs the phone host: bash ios/saves.sh --build-only' : false);

function runPhone(dataDir, overwrite, script) {
  const out = execFileSync(IOS_HOST, [ASSETS, dataDir, overwrite ? '1' : '0', script], { encoding: 'utf8' });
  const parsed = JSON.parse(out.trim().split('\n').pop());
  assert.equal(parsed.ok, true);
  assert.deepEqual(fs.readdirSync(dataDir), ['journey.json'], 'the phone left more than the journey');
  return parsed;
}

// Three shells that each take a save, do something, and give one back. The web is live
// Chrome over localStorage. A console's walk is by its buttons, the web's by the command.
function shells(t, chrome) {
  const onDisk = run => async (raw, walk, rename) => {
    const dir = makeDataDir(t);
    const file = path.join(dir, 'journey.json');
    fs.writeFileSync(file, raw);
    run(dir, rename, `A${walk ? `,${walk.keys}` : ''},SAVE`);
    return fs.readFileSync(file);
  };
  return {
    web: async (raw, walk) => {
      const page = await openWithSave(chrome, raw.toString('utf8'));
      const stored = await page.run(cmds => {
        for (const cmd of cmds) StrataGame.step(cmd);
        StrataGame.persist();
        return localStorage.getItem('strata-save-v1');
      }, walk ? walk.cmds : []);
      assert.deepEqual(page.errors, []);
      return Buffer.from(stored);
    },
    playdate: onDisk(runPlaydate),
    phone: onDisk(runPhone),
  };
}
const same = (got, want, label) => {
  assert.equal(got.length, want.length, `${label}: length`);
  assert.ok(got.equals(want), `${label}: bytes`);
};
const PAIRS = [['web', 'phone'], ['phone', 'web'], ['playdate', 'phone'], ['phone', 'playdate'], ['web', 'playdate'], ['playdate', 'web']];

test('one play from the beginning is one save on web, Playdate and phone', { skip: phoneSkip }, async t => {
  const play = 'A,ADVANCE_TALK,U,R,U,SAVE';
  const saves = {};
  for (const [name, run] of [['playdate', runPlaydate], ['phone', runPhone]]) {
    for (const rename of [0, 1]) {
      const dir = makeDataDir(t);
      run(dir, rename, play);
      saves[`${name}-${rename}`] = fs.readFileSync(path.join(dir, 'journey.json'));
    }
  }
  const seed = JSON.parse(saves['playdate-0']).seed;
  const chrome = await launch({ root: SITE_ROOT });
  t.after(() => chrome.close());
  const page = await chrome.open('./', { width: 1280, height: 800, still: true });
  await page.until('window.StrataGame');
  const web = Buffer.from(await page.run(seed => {
    StrataGame.step({ NewRun: { seed, echo: null } });
    for (let i = 0; i < 40 && StrataGame.view().mode === 'dialogue'; i++) StrataGame.step('Confirm');
    StrataGame.step({ Move: 'Up' });
    StrataGame.step({ Move: 'Right' });
    StrataGame.persist();
    return localStorage.getItem('strata-save-v1');
  }, seed));
  assert.deepEqual(page.errors, []);
  for (const [name, save] of Object.entries(saves)) same(save, web, name);
  // And each opens on the other two.
  const by = shells(t, chrome);
  for (const [from, to] of PAIRS) same(await by[to](from === 'web' ? web : saves[`${from}-0`], null, 0), web, `${from} to ${to}`);
});

test('saves pass every way between web, Playdate and phone, and on around all three', { skip: phoneSkip }, async t => {
  // Early, middle and late, then a conversation and a battle, which no one steps in.
  const wasm = makeWasm();
  const at = [];
  let talk, battle;
  for (let i = 0; i < journey.length; i++) {
    const view = wasm.step(journey[i]);
    if ([11, 711, 1799, 4062].includes(i + 1)) at.push({ label: `cmd-${i + 1}`, save: wasm.save() });
    if (!talk && view.mode === 'dialogue' && view.map.id === 'shallows') at.push(talk = { label: 'talk', save: wasm.save(), still: true });
    if (!battle && view.mode === 'battle' && view.battle.outcome === 'ongoing' && view.map.id === 'grown') at.push(battle = { label: 'battle', save: wasm.save(), still: true });
  }
  assert.equal(at.length, 6);
  // A seed past what a JavaScript number holds, which no shell may round.
  const large = makeWasm();
  large.w.game_init(0xfffffffb, 0xffffffff);
  assert.match(large.save(), /"seed":18446744073709551611\b/);
  large.step('NewGame');
  for (let i = 0; i < 40 && large.view().mode === 'dialogue'; i++) large.step('Confirm');
  if (/"seed":18446744073709551611\b/.test(large.save())) at.push({ label: 'large seed', save: large.save() });

  const chrome = await launch({ root: SITE_ROOT });
  t.after(() => chrome.close());
  const by = shells(t, chrome);
  const ways = { U: 'Up', D: 'Down' };
  let trips = 0;
  for (const [n, { label, save, still }] of at.entries()) {
    const raw = Buffer.from(save);
    for (const [from, to] of PAIRS) {
      const sent = await by[from](raw, null, n % 2);
      same(sent, raw, `${label}, written by ${from}`);
      same(await by[to](sent, null, n % 2), raw, `${label}, ${from} to ${to}`);
      trips++;
    }
    if (still) continue;
    // Around, with a step on each, against one game that takes the same steps.
    for (const round of [['web', 'playdate', 'phone', 'web'], ['web', 'phone', 'playdate', 'web']]) {
      const alone = makeWasm();
      assert.equal(alone.load(save), 0);
      let now = raw;
      for (const [i, on] of round.entries()) {
        const keys = 'DU'[i % 2];
        // A step may be into talk. The rest of the round is then without one.
        const walk = alone.view().mode === 'overworld' ? { keys, cmds: [{ Move: ways[keys] }] } : null;
        if (walk) alone.step(walk.cmds[0]);
        now = await by[on](now, walk, i % 2);
        same(now, Buffer.from(alone.save()), `${label}, ${round.join(' to ')}, at ${i}`);
        trips++;
      }
    }
  }
  t.diagnostic(`${at.length} saves, ${trips} trips`);
});

test('endings and older saves are the same on the phone as on the web and Playdate', { skip: phoneSkip }, async t => {
  ensureCli();
  const chrome = await launch({ root: SITE_ROOT });
  t.after(() => chrome.close());
  const by = shells(t, chrome);
  for (const profile of ['befriend', 'fight', 'opportunist', 'quiet', 'idler']) {
    const traceFile = path.join(makeDataDir(t), 'trace.json');
    execFileSync(CLI_BIN, ['--run', profile, '--seed', '42', '--trace', traceFile], { stdio: 'pipe' });
    const wasm = makeWasm();
    for (const cmd of JSON.parse(fs.readFileSync(traceFile, 'utf8'))) wasm.step(cmd);
    assert.equal(wasm.view().mode, 'victory', profile);
    const won = Buffer.from(wasm.save());
    wasm.step('ContinueAfterVictory');
    const after = Buffer.from(wasm.save());
    const went = await by.phone(won, { keys: 'ADVANCE_ENDING' }, 1);
    same(await by.phone(won, null, 1), won, `${profile}: an ending on the phone`);
    same(went, after, `${profile}: past it on the phone`);
    for (const on of ['web', 'playdate']) same(await by[on](went, null, 0), after, `${profile}: phone to ${on}`);
  }

  // A save from before the map was changed, found only under the other name.
  const wasm = makeWasm();
  for (let i = 0; i < 82; i++) wasm.step(journey[i]);
  const old = JSON.parse(wasm.save());
  delete old.run.map_revision;
  delete old.run.heard;
  Object.assign(old.player, { x: 14, y: 2 });
  const raw = Buffer.from(JSON.stringify(old));
  const dir = makeDataDir(t);
  fs.writeFileSync(path.join(dir, 'old.tmp'), raw);
  runPhone(dir, 1, 'A,SAVE');
  const moved = fs.readFileSync(path.join(dir, 'journey.json'));
  assert.equal(JSON.parse(moved).run.map_revision, 1);
  for (const on of ['web', 'playdate']) same(await by[on](raw, null, 0), moved, `older save on ${on}`);

  // One that does not open is left as it is.
  const broken = Buffer.from(raw);
  broken[broken.length >> 1] = 1;
  fs.writeFileSync(path.join(dir, 'journey.json'), broken);
  assert.ok(runPhone(dir, 1, 'A').words.includes('That journey does not open.'));
  same(fs.readFileSync(path.join(dir, 'journey.json')), broken, 'a save that does not open');
});
