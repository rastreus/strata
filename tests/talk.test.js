// Talk stays in the world, and a turned head floats: node --test tests/talk.test.js
// The pictures are held to talk.json. When a change to them is meant, look at it, then:
// RECORD=1 node --test tests/talk.test.js
const { describe, test, before, after } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { launch, missing } = require('./chrome.js');
const Lens = require('../web/strata-lens.js');
const journey = require('./journey.json');

const FILE = path.join(__dirname, 'talk.json');
const RECORD = Boolean(process.env.RECORD);
const kept = fs.existsSync(FILE) ? JSON.parse(fs.readFileSync(FILE, 'utf8')) : {};
const seen = {};
let chrome;
before(async () => { if (!missing) chrome = await launch(); });
after(async () => {
  if (chrome) await chrome.close();
  if (RECORD) fs.writeFileSync(FILE, JSON.stringify(Object.fromEntries(Object.entries(seen).sort()), null, 1) + '\n');
});

// In the page: what is to be seen between the bar and the plates of the window, and all of it below the bar
function eyes() {
  const canvas = document.querySelector('#strata-canvas'), pen = canvas.getContext('2d', { willReadFrequently: true });
  const s = canvas.width / 480;
  const part = (top, high) => pen.getImageData(0, top * s, canvas.width, high * s).data;
  window.above = () => new Uint32Array(part(30, 152).buffer);
  window.below = () => part(40, 280);
  window.alike = (a, b) => a.every((n, i) => n === b[i]);
  // Of the 84 blocks above the window, how many have something in them. A page of paper has none.
  window.world = () => {
    const at = above(), wide = canvas.width, block = 40 * s;
    let n = 0;
    for (let top = 0; top + block <= at.length / wide; top += block / 2) for (let left = 0; left < wide; left += block) {
      const first = at[top * wide + left];
      let mixed = false;
      for (let y = top; y < top + block / 2 && !mixed; y += s) for (let x = left; x < left + block && !mixed; x += s) mixed = at[y * wide + x] !== first;
      n += mixed;
    }
    return n;
  };
  window.print = async data => Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256', data)), b => b.toString(16).padStart(2, '0')).join('');
  // How often the country is drawn
  window.drawn = 0;
  const develop = StrataCountry.develop;
  StrataCountry.develop = function () { window.drawn++; return develop.apply(this, arguments); };
  // And at what moment of its own time
  window.moment = 0;
  const look = StrataCountry.look;
  StrataCountry.look = function (scene) { window.moment = scene.time; return look.apply(this, arguments); };
}
async function start(size = {}) {
  const page = await chrome.open('index.html', size);
  await page.until('window.StrataGame');
  await page.run('ashore(42)');
  await page.run(eyes);
  return page;
}
const stand = (page, x, y, way, map_id = 'shallows') => page.run((x, y, way, map_id) => {
  const save = JSON.parse(StrataGame.save());
  StrataGame.load(JSON.stringify({ ...save, mode: 'Overworld', dialogue: null, toast: null, flags: [], player: { ...save.player, map_id, x, y } }));
  StrataGame.face(way);
}, x, y, way, map_id);
const yaw = page => page.run('StrataGame.eye().yaw');
const ways = page => page.until('!StrataGame.eye().moving', 3000);
async function hold(page, name, part = 'below()') {
  const print = await page.run(`print(${part})`);
  seen[name] = print;
  if (!RECORD) assert.equal(print, kept[name], name + ': the picture changed');
  return print;
}

describe('Talk in the world, and a head that floats', { skip: missing, concurrency: 3, timeout: 60000 }, () => {

test('the country stays over the window, and the same country, whoever speaks', async () => {
  const page = await start({ still: true });
  await stand(page, 15, 18, 'Up');
  await page.until("performance.getEntriesByType('resource').some(r => r.name.endsWith('corvus-flint.svg'))");
  await page.pause(300);
  await page.press('Enter');
  assert.equal(await page.run('StrataGame.view().dialogue.speaker'), 'Corvus Flint');
  await page.pause(100);
  assert.ok(await page.run('world()') > 40, 'the country is over the window');
  await hold(page, 'Corvus Flint speaks, faced', 'below()');

  // Everyone in the journey, where they first speak
  const talks = await page.run(async trace => {
    const oracle = await StrataWasm.load('web/strata.wasm'), met = new Set(), out = [];
    oracle.init(42);
    for (const cmd of trace) {
      const { view: v } = oracle.step(cmd);
      if (!v.dialogue || met.has(v.dialogue.speaker + Boolean(v.battle))) continue;
      met.add(v.dialogue.speaker + Boolean(v.battle));
      StrataGame.load(oracle.save());
      const here = StrataGame.view();
      await new Promise(resolve => setTimeout(resolve, 30));
      out.push([here.dialogue.speaker, here.map.id, Boolean(here.battle), world()]);
    }
    return out;
  }, journey);
  assert.ok(talks.length > 25, talks.length + ' speakers');
  for (const [who, map, , blocks] of talks) assert.ok(blocks >= 12, `${who} on ${map} speaks out of the world: ${blocks} blocks of 84 have anything in them`);
  assert.deepEqual(page.errors, []);
});

test('nothing goes on behind the window, and reading draws nothing twice', async () => {
  const page = await start();
  await stand(page, 15, 18, 'Up');
  await page.pause(400);
  await page.press('Enter');
  await page.until('StrataGame.view().mode === "dialogue"');
  const began = await page.run('performance.now()');
  await page.pause(1300); // the horizon has risen, and it has turned to her
  const quiet = await page.run(async () => {
    const was = above(), from = drawn;
    let same = true;
    for (let i = 0; i < 12; i++) {
      await new Promise(resolve => setTimeout(resolve, 100));
      same = same && alike(was, above());
    }
    return [same, drawn - from];
  });
  assert.deepEqual(quiet, [true, 0], 'left alone, the country is still and is not drawn again');
  // Shut it, and the country goes on from the moment it stopped at, however long that was
  const stopped = await page.run('moment');
  for (let i = 0; i < 12 && await page.run('StrataGame.view().mode') === 'dialogue'; i++) await page.press('Enter');
  assert.equal(await page.run('StrataGame.view().mode'), 'overworld');
  const [again, since] = await page.run(`[moment, (performance.now() - ${began}) / 1000]`);
  assert.ok(again >= stopped && again - stopped < since / 2, `it stopped at ${stopped} and went on at ${again}, ${since} later`);
  await page.until('drawn > 0 && (window.drawn = 0, true)');
  await page.pause(900);
  assert.ok(await page.run('drawn') > 0, 'the country is alive again');

  // A long one: every page and every answer, over one picture, each drawn once
  const long = await page.run(async trace => {
    const oracle = await StrataWasm.load('web/strata.wasm');
    oracle.init(42);
    let raw;
    for (const cmd of trace) if (oracle.step(cmd).view.dialogue?.choices.length === 6) raw = oracle.save();
    StrataGame.load(raw);
    await new Promise(resolve => setTimeout(resolve, 1300));
    const was = above(), save = StrataGame.save(), out = [];
    for (const key of ['ArrowRight', 'ArrowDown', 'ArrowDown', 'ArrowDown', 'ArrowDown', 'ArrowLeft', 'ArrowUp']) {
      const from = drawn;
      document.body.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true }));
      out.push([alike(was, above()), drawn - from <= 1]);
    }
    return [out.every(([same, once]) => same && once), StrataGame.save() === save];
  }, journey);
  assert.deepEqual(long, [true, true]);

  // From one line to the next through the game, even where it has moved somebody meanwhile
  const lines = await page.run(async trace => {
    const oracle = await StrataWasm.load('web/strata.wasm'), out = [];
    let was = oracle.init(42), raw = oracle.save(), plain = 0;
    for (const cmd of trace) {
      const v = oracle.step(cmd).view;
      if (was.mode === 'dialogue' && v.mode === 'dialogue' && !was.battle && !v.battle) {
        const moved = JSON.stringify(was.map) !== JSON.stringify(v.map);
        if (moved || plain++ % 60 === 0) {
          StrataGame.load(raw);
          await new Promise(resolve => setTimeout(resolve, 250));
          const at = above();
          StrataGame.step(cmd);
          await new Promise(resolve => setTimeout(resolve, 50));
          out.push([moved, alike(at, above())]);
        }
      }
      was = v;
      if (v.mode === 'dialogue') raw = oracle.save();
    }
    return out;
  }, journey);
  assert.ok(lines.length > 8 && lines.some(([moved]) => moved), JSON.stringify(lines));
  assert.ok(lines.every(([, same]) => same), 'the country moved between two lines: ' + JSON.stringify(lines));
  assert.deepEqual(page.errors, []);
});

test('turned and left alone, she floats between two ways until she steps', async () => {
  const page = await start();
  await stand(page, 9, 11, 'Up');
  await page.pause(200);
  const before = await page.run('StrataGame.save()');
  const way = await page.run(async () => {
    const out = [];
    document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }));
    for (const from = performance.now(); performance.now() - from < 450;) {
      out.push(StrataGame.eye().yaw);
      await new Promise(requestAnimationFrame);
    }
    return out;
  });
  const rest = Lens.floating('Right', 'Right');
  assert.ok(way[0] < 0.1, 'it starts from where she looked');
  assert.ok(way.every((n, i) => !i || n >= way[i - 1]) && way.some(n => n > 0.02 && n < rest - 0.02), 'and is eased: ' + way);
  await page.pause(1500);
  assert.equal(await yaw(page), rest, 'and there it stays');
  assert.ok(rest > Math.PI / 4 + 0.1 && rest < Math.PI / 2 - 0.1, 'between the two, and nearer the new');
  assert.equal(await page.run('StrataGame.heading()'), 'Right');
  assert.equal(await page.run('StrataGame.save()'), before);
  // The book, and a turn back
  await page.press('m');
  await page.press('Escape');
  await page.pause(100);
  assert.equal(await yaw(page), rest, 'the book leaves her head where it is');
  await page.press('ArrowLeft');
  await ways(page);
  assert.equal(await yaw(page), Lens.floating('Up', 'Left'));
  await page.press('ArrowRight');
  await ways(page);
  // Reaching where there is nothing leaves it too, and the step brings her round
  await page.press('Enter');
  await page.pause(100);
  assert.equal(await page.run('StrataGame.view().mode'), 'overworld');
  assert.equal(await yaw(page), rest, 'reaching leaves her head where it is');
  await page.press('ArrowUp');
  await ways(page);
  assert.equal(await yaw(page), Math.PI / 2);
  assert.deepEqual(await page.run('[StrataGame.view().player_x, StrataGame.view().player_y]'), [10, 11]);
  assert.deepEqual(page.errors, []);
});

test('at rest between two ways it is a picture of its own, and she speaks from there', async () => {
  const page = await start({ still: true });
  await stand(page, 15, 18, 'Up');
  await page.until("performance.getEntriesByType('resource').some(r => r.name.endsWith('corvus-flint.svg'))");
  await page.pause(400);
  const square = [await page.run('print(below())')];
  await stand(page, 15, 18, 'Left');
  await page.pause(300);
  square.push(await page.run('print(below())'));
  await page.press('ArrowRight');
  assert.equal(await yaw(page), Lens.nearest(await yaw(page), Lens.floating('Up', 'Right')), 'with reduced motion she is there at once');
  await page.pause(300);
  assert.ok(!square.includes(await hold(page, 'Corvus Flint, turned to and not yet walked to')), 'neither the one way nor the other');
  await page.press('Enter');
  await page.pause(100);
  assert.equal(await page.run('StrataGame.view().dialogue.speaker'), 'Corvus Flint');
  await hold(page, 'Corvus Flint speaks, from the side');
  for (let i = 0; i < 12 && await page.run('StrataGame.view().mode') === 'dialogue'; i++) await page.press('Enter');
  // A step into somebody is a step: she comes round to it
  await page.press('ArrowUp');
  await page.pause(100);
  assert.equal(await page.run('StrataGame.view().mode'), 'dialogue');
  assert.ok(Math.abs(Math.sin(await yaw(page))) < 1e-9, 'and faces it');
  assert.deepEqual(page.errors, []);
});

test('in battle the stage stays over the window', async () => {
  const page = await start({ still: true });
  await page.run(async trace => {
    const game = await StrataWasm.load('web/strata.wasm');
    game.init(42);
    for (const cmd of trace) {
      const v = game.step(cmd).view;
      if (v.battle?.can_speak && v.battle.outcome === 'ongoing') return void StrataGame.load(game.save());
    }
    throw Error('no battle with Speak');
  }, journey);
  await page.pause(500);
  await page.run('StrataGame.choose("speak")');
  await page.pause(200);
  assert.equal(await page.run('StrataGame.view().mode'), 'dialogue');
  assert.ok(await page.run('world()') > 10);
  await hold(page, 'Speak, over the stage');
  assert.deepEqual(page.errors, []);
});

test('the window fits the frame and the page at every size, in both themes', async () => {
  for (const [width, height, dark] of [[1280, 860, false], [1280, 860, true], [390, 844, false], [390, 844, true], [320, 568, false], [320, 568, true]]) {
    const page = await start({ width, height, dark, still: true, touch: width < 500 });
    const out = await page.run(async trace => {
      await document.fonts.ready;
      const oracle = await StrataWasm.load('web/strata.wasm'), long = {};
      oracle.init(42);
      // The longest name, the longest line and the longest answer of the journey
      for (const cmd of trace) {
        const { view: { dialogue: d, battle } } = oracle.step(cmd);
        if (!d || battle) continue;
        for (const [k, n] of [['name', d.speaker.length], ['line', d.text.length], ['answer', Math.max(0, ...d.choices.map(c => c.length))]]) {
          if (n > (long[k]?.n || 0)) long[k] = { n, raw: oracle.save() };
        }
      }
      const write = CanvasRenderingContext2D.prototype.fillText, over = [];
      CanvasRenderingContext2D.prototype.fillText = function (text, x, y, most) {
        const wide = this.measureText(text).width, left = this.textAlign === 'right' ? x - wide : this.textAlign === 'center' ? x - wide / 2 : x;
        if (y > 180 && (left < 14 || left + wide > 466 || y > 306)) over.push([text, Math.round(left), Math.round(left + wide), y]);
        return write.call(this, text, x, y, most);
      };
      for (const { raw } of Object.values(long)) {
        StrataGame.load(raw);
        for (let i = 0; i < 6; i++) document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }));
      }
      return { over, page: document.documentElement.scrollWidth <= innerWidth, world: world() };
    }, journey);
    assert.deepEqual(out.over, [], `${width} ${dark}`);
    assert.ok(out.page && out.world >= 12, JSON.stringify([width, dark, out]));
    assert.deepEqual(page.errors, []);
  }
});

});
