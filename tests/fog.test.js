// The fog closes at its edges: what the eye cannot see, the page and the live words do not say,
// and what it can see they do. In a real browser: node --test tests/fog.test.js
// journey.json is one whole journey, command by command. When the walk changes on purpose:
//   cargo run --release -p strata-cli -- --run befriend --seed 42 --trace tests/journey.json
const { describe, test, before, after } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { launch, missing } = require('./chrome.js');

const CORE = path.join(__dirname, '..', 'crates/strata-core/assets');
const JOURNEY = JSON.parse(fs.readFileSync(path.join(__dirname, 'journey.json'), 'utf8'));
const PLACES = Object.fromEntries(fs.readdirSync(path.join(CORE, 'maps')).map(file => {
  const text = fs.readFileSync(path.join(CORE, 'maps', file), 'utf8');
  return [text.match(/^id: (.+)$/m)[1], text.match(/^name: (.+)$/m)[1]];
}));

let chrome;
before(async () => { if (!missing) chrome = await launch(); });
after(async () => { if (chrome) await chrome.close(); });

async function start() {
  const page = await chrome.open('index.html', { still: true });
  await page.until('window.StrataGame');
  await page.run(() => {
    window.heard = () => document.querySelector('#strata-live').textContent.trim();
    window.listen = () => {
      document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'l', bubbles: true }));
      return heard();
    };
    window.wayTo = (dx, dy) => [[-dy, 'north'], [dy, 'south'], [dx, 'east'], [-dx, 'west']]
      .filter(w => w[0] > 0).map(w => w.join(' ')).join(', ') || 'here';
    window.stand = (map_id, x, y, extra = {}) => {
      const save = JSON.parse(StrataGame.save());
      const view = StrataGame.load(JSON.stringify({ ...save, mode: 'Overworld', dialogue: null, toast: null, step_counter: 0, ...extra, player: { ...save.player, map_id, x, y } }));
      return Boolean(view) && view.map.id === map_id && view.player_x === x && view.player_y === y;
    };
  });
  return page;
}

describe('The fog', { skip: missing, concurrency: 4, timeout: 60000 }, () => {

/* The picture is the judge. A thing is taken away and she looks all four ways again: if no pixel
   has changed, it could not be seen from there. A creature or a stone leaves its shade and the
   growth it has trodden, so a few pixels may change for something that is itself hidden. */
test('eye and ear are held to one list, from the same tiles in the same countries', async () => {
  const page = await start();
  await page.run('ashore(42)');
  const SPOTS = [
    ['shallows', 7, 11], ['shallows', 13, 6], ['shallows', 15, 22], ['shallows', 14, 27], ['shallows', 26, 11], ['shallows', 13, 13],
    ['doorstep', 5, 17], ['doorstep_pier', 3, 3], ['cottage', 5, 6], ['cairn_study', 5, 6], ['conservatory', 6, 6], ['loom_vault', 11, 12],
    ['grown', 12, 16], ['grown', 24, 23], ['stone', 27, 6], ['stone', 24, 25], ['deep', 15, 22], ['deep', 20, 20], ['sky', 13, 20], ['quiet_rim', 16, 19], ['quiet_rim', 16, 26], ['quiet_rim', 14, 3]
  ];
  for (const at of SPOTS) assert.ok(await page.run((...at) => { const on = stand(...at); listen(); return on; }, ...at), at.join()); // every drawing is asked for
  await page.pause(700);
  const wrong = [];
  let told = 0, kept = 0;
  for (const at of SPOTS) {
    const seen = await page.run((...at) => {
      stand(...at);
      const said = listen(), v = StrataGame.view(), { map } = v;
      const canvas = document.querySelector('#strata-canvas'), pen = canvas.getContext('2d'), bar = Math.ceil(32 * canvas.height / 320);
      const round = () => ['Up', 'Right', 'Down', 'Left'].map(way => {
        StrataGame.face(way);
        return new Uint32Array(pen.getImageData(0, bar, canvas.width, canvas.height - bar).data.buffer);
      });
      const whole = round();
      const without = (off, on) => {
        off();
        const now = round();
        on();
        return now.reduce((sum, p, i) => { for (let n = 0; n < p.length; n++) if (p[n] !== whole[i][n]) sum++; return sum; }, 0) / (canvas.width / 480) ** 2;
      };
      const tile = (x, y, ch) => { map.tiles[y] = map.tiles[y].slice(0, x) + ch + map.tiles[y].slice(x + 1); };
      const out = [];
      for (const e of map.entities) {
        if (!e.active && e.kind !== 'portal') continue;
        const dx = e.x - v.player_x, dy = e.y - v.player_y, was = { ...e }, floor = map.tiles[e.y][e.x];
        let gone;
        if (e.kind === 'npc') gone = without(() => { e.svg_file = null; }, () => { e.svg_file = was.svg_file; });
        else if (e.kind === 'portal') {
          gone = without(() => { e.active = !e.active; }, () => { e.active = was.active; });
          // A shut bar is a line seen from its end, where the posts still stand. (A door is a part
          // of its house, and without it the house is another.)
          const door = !map.interior && (map.tiles[e.y][e.x - 1] === '#' || map.tiles[e.y][e.x + 1] === '#');
          if (!gone && !door) gone = floor === 'd' ? without(() => tile(e.x, e.y, '.'), () => tile(e.x, e.y, floor)) : without(() => { e.x = -99; }, () => { e.x = was.x; });
        } else gone = without(() => { e.active = false; }, () => { e.active = true; });
        out.push({ what: e.kind + ' ' + e.id, far: Math.abs(dx) + Math.abs(dy), gone, told: said.includes(': ' + wayTo(dx, dy) + '.') });
      }
      return out;
    }, ...at);
    for (const { what, far, gone, told: is } of seen) {
      const where = `${what} from ${at.join(' ')}, ${Math.round(gone)} pixels`;
      if (is && !(gone > 0)) wrong.push('told but not to be seen: ' + where);
      if (!is && gone >= 60) wrong.push('to be seen but not told: ' + where);
      if (far === 1 && !is) wrong.push('beside her and not told: ' + where);
      if (process.env.FOG) console.log(is ? 'told' : 'kept', where);
      if (is) told++; else kept++;
    }
  }
  assert.deepEqual(wrong, []);
  assert.ok(told > 60 && kept > 60, `${told} told and ${kept} kept back, so neither side of it is idle`);
  assert.deepEqual(page.errors, []);
});

// Include unchosen replies, encounters, later runs' echoes and seed-dependent marks.
test('the other shore lines and field hints keep the same silence', () => {
  const read = file => fs.readFileSync(path.join(CORE, file), 'utf8');
  const roads = read('graph/roads.graph').split(/(?=^@)/m)
    .filter(h => /^@(graft lost_line|mark stray_name) /m.test(h));
  assert.equal(roads.length, 2);
  const sources = [
    ...roads, ...['shallows', 'creatures', 'threads', 'accounts'].map(id => read('graph/' + id + '.graph')),
    ...['doorstep', 'folk', 'raising'].map(id => read('../src/' + id + '.rs')),
    ...read('graph/endings.graph').match(/^echo .+$/gm),
    ...read('../src/species.rs').match(/^ +inspect_hint: .+$/gm)
  ];
  for (const source of sources) {
    for (const line of source.split('\n')) {
      if (/^\s*\/\//.test(line)) continue;
      assert.doesNotMatch(line, /\bmola\b|great sleeper|out of tune|too deeply|wake her|waking chord|quiet rim|four-chime lock/i);
    }
  }
});

test('the shore asks for four notes and only the roads say who and why', async () => {
  const page = await start();
  const result = await page.run(async trace => {
    // Use the registered tool even in Chrome versions without WebMCP.
    const tools = {};
    Object.defineProperty(document, 'modelContext', { value: { registerTool(t) { tools[t.name] = t; } } });
    const script = document.createElement('script');
    script.src = './webmcp.js';
    await new Promise((resolve, reject) => {
      script.onload = resolve;
      script.onerror = reject;
      document.head.append(script);
    });
    const state = () => tools.strata_state.execute({});
    const early = /\bmola\b|\bsleeper\b|sle(?:pt|eps?) too|dreams? (?:beneath|too)|deep asleep|out of tune|wake her|waking chord|quiet rim/i;
    const wrong = [], answers = [], journals = [], call = [];
    const check = (source, words) => {
      if (early.test(words)) wrong.push([source, words.match(early)[0]]);
    };
    for (const cmd of trace) {
      const v = StrataGame.step(cmd);
      if (v.mode === 'title') continue;
      if (v.act.startsWith('II')) {
        if (v.act.startsWith('III')) break;
        if (v.dialogue && early.test(v.dialogue.text)) {
          answers.push([v.dialogue.speaker, v.dialogue.text, heard(), (await state()).text]);
        }
        continue;
      }
      check('live', heard());
      check('state', JSON.stringify(await state()));
      check('dialogue', JSON.stringify(v.dialogue));
      check('Journal', JSON.stringify([v.beats, v.threads, v.decisions]));
      if (v.dialogue?.id === 'roundel_call') call.push(v.dialogue.text);
      if (v.mode !== 'overworld') continue;
      check('L', listen());
      check('people', v.map.entities.map(e => e.name).join(' '));
      if (!journals.includes(v.current_beat_index)) {
        journals.push(v.current_beat_index);
        const save = StrataGame.save();
        StrataGame.step({ MenuTab: 3 });
        check('open Journal', document.querySelector('#strata-menu-panel').textContent);
        check('Journal state', JSON.stringify(await state()));
        StrataGame.load(save);
      }
    }
    return { wrong, call, answers, journals };
  }, JOURNEY);
  assert.deepEqual(result.wrong, []);
  assert.ok(result.journals.includes(2) && result.journals.includes(3));
  assert.equal(result.call.length, 4);
  assert.match(result.call[2], /Growth.*Stone.*Deep.*Sky.*flat.*Will you sound/);
  assert.match(result.call[3], /Nautilus Cairn.*quilt/);
  for (const [who, part, other] of [
    ['Chorus Tufa', /layers drift out of tune/, /Mola/],
    ['Cetus Marl', /Mola Strata dreams/, /out of tune/]
  ]) {
    const [, line, live, state] = result.answers.find(([speaker]) => speaker === who) || [];
    for (const words of [line, live, state]) {
      assert.match(words, part);
      assert.doesNotMatch(words, other);
    }
  }
  assert.deepEqual(page.errors, []);
});

test('through a whole journey the words and L name no place unvisited, and no total before Act III', async () => {
  const page = await start();
  const run = await page.run((trace, places) => {
    const wrong = [], count = { steps: 0, looks: 0, gates: 0, reached: 0, journals: 0 }, acts = {};
    const been = new Set();
    const cry = (what, text) => { if (wrong.length < 12) wrong.push(`${what} at turn ${StrataGame.view().turn}: ${text}`); };
    // What the picture prints is the game's own word, and may speak of anywhere. The rest is the shell's.
    const own = (text, v) => v.toast ? text.replace(v.toast, '') : text;
    const names = text => Object.keys(places).filter(id => !been.has(id) && new RegExp('\\b' + places[id] + '\\b', 'i').test(text));
    const total = text => /\bof (?:12|twelve)\b|\/ ?12\b|\btwelve\b/i.test(text);
    const fits = /how it all|what it all|why it all|it all (?:makes|fits|comes)|the whole (?:point|reason|answer)|the answer to everything|everything happens for|all of it was meant|was all leading|everything was leading|now i (?:see|know)|now we know|at last i understand|finally understand|the truth is|the reason is|it was never about/i;
    const drawn = [], write = CanvasRenderingContext2D.prototype.fillText;
    CanvasRenderingContext2D.prototype.fillText = function (text, ...at) { drawn.push(text); return write.call(this, text, ...at); };

    const hold = (text, v, where) => {
      const said = own(text, v);
      for (const id of names(said)) cry(where + ' names ' + id, said);
      for (const e of v.map.entities) if (e.kind === 'mark' && said.includes(e.name)) cry(where + ' reads a mark', said);
      if (!v.act.startsWith('III') && total(said)) cry(where + ' gives the total', said);
      // The last audit listens for one more thing: any voice that claims to
      // know how it all fits. It is heard in every act.
      if (fits.test(said)) cry(where + ' claims to know it all', said);
    };
    const journal = v => {
      count.journals++;
      const save = StrataGame.save();
      StrataGame.step({ MenuTab: 3 });
      const panel = document.querySelector('#strata-menu-panel'), rail = panel.querySelector('.beat-rail');
      const pips = rail.children.length, label = rail.getAttribute('aria-label');
      const known = v.beats.filter(b => b.visited || b.current).length;
      const last = v.act.startsWith('III');
      if (pips !== (last ? 12 : known)) cry('the rail', pips + ' pips');
      if (total(label) !== last) cry('the rail', label);
      if (!last && total(panel.textContent)) cry('the Journal', panel.textContent);
      if (fits.test(panel.textContent)) cry('the Journal claims to know it all', panel.textContent);
      if (/Paths/.test(panel.textContent) !== v.decisions.length > 0) cry('Paths', String(v.decisions.length));
      acts[v.act] = label;
      StrataGame.load(save);
    };

    let beat = -1;
    for (const cmd of trace) {
      const was = StrataGame.view();
      // By ear alone: whatever a step walks into was told of, that way, before it was taken
      if (cmd.Move && was.mode === 'overworld') {
        const [dx, dy] = { Up: [0, -1], Down: [0, 1], Left: [-1, 0], Right: [1, 0] }[cmd.Move];
        const met = was.map.entities.find(e => e.x === was.player_x + dx && e.y === was.player_y + dy && (e.active || e.kind === 'portal'));
        if (met) {
          count.reached++;
          const text = listen();
          if (!text.includes(': ' + wayTo(dx, dy) + '.')) cry('not told of ' + met.id, text);
        }
      }
      drawn.length = 0;
      const v = StrataGame.step(cmd);
      if (v.mode === 'title') continue;
      count.steps++;
      been.add(v.map.id);
      if (v.mode === 'overworld') {
        hold(heard(), v, 'the live words');
        for (const word of drawn.filter(w => w.startsWith('→'))) {
          count.gates++;
          for (const id of names(word)) cry('the bar names ' + id, word);
        }
        if (v.turn % 8 === 0) { count.looks++; hold(listen(), v, 'L'); }
        if (v.current_beat_index !== beat || v.turn % 400 === 0) { beat = v.current_beat_index; journal(StrataGame.view()); }
      }
    }
    CanvasRenderingContext2D.prototype.fillText = write;
    const end = StrataGame.view();
    return { wrong, count, acts, end: [end.mode, end.beats_visited], been: been.size };
  }, JOURNEY, PLACES);
  assert.deepEqual(run.wrong, []);
  assert.deepEqual(run.end, ['victory', 12], 'journey.json no longer wins: see the head of this file');
  assert.equal(run.been, 12, 'it goes everywhere');
  assert.ok(run.count.looks > 100 && run.count.reached > 100 && run.count.gates > 10 && run.count.journals > 10, JSON.stringify(run.count));
  assert.deepEqual(Object.keys(run.acts).map(act => act.split(' ')[0]), ['I', 'II', 'III']);
  assert.match(Object.values(run.acts)[1], /^Beats: \d so far$/);
  assert.match(Object.values(run.acts)[2], /^Beats: \d+ of 12$/);
  assert.deepEqual(page.errors, []);
});

test('by ear alone the road leads to every gate and to everybody who keeps it', async () => {
  const page = await start();
  await page.run('ashore(42)');
  for (const [map, x, y] of [['doorstep', 5, 17], ['shallows', 7, 11], ['grown', 3, 11], ['stone', 3, 11], ['deep', 15, 28], ['sky', 4, 26], ['quiet_rim', 16, 26]]) {
    // A listener who knows nothing but the words, and goes where they say the road runs
    const missed = await page.run((map, x, y) => {
      stand(map, x, y);
      const STEP = { north: [0, -1], south: [0, 1], east: [1, 0], west: [-1, 0] };
      const told = new Set(), seen = new Set([x + ',' + y]), next = [[x, y]];
      while (next.length) {
        const [x, y] = next.pop();
        if (!stand(map, x, y)) continue;
        const text = listen(), runs = (text.match(/The road runs ([^.]+)\./) || [])[1];
        for (const [, way] of text.matchAll(/: ((?:\d+ (?:north|south|east|west)(?:, )?)+)\./g)) {
          const at = way.split(', ').reduce((p, w) => { const [n, to] = w.split(' '); return [p[0] + STEP[to][0] * n, p[1] + STEP[to][1] * n]; }, [x, y]);
          told.add(at.join());
        }
        for (const run of runs ? runs.split(', ') : []) {
          const [n, to] = run.split(' ');
          for (let i = 1; i <= n; i++) {
            const at = [x + STEP[to][0] * i, y + STEP[to][1] * i];
            if (!seen.has(at.join())) { seen.add(at.join()); next.push(at); }
          }
        }
      }
      stand(map, x, y);
      return StrataGame.view().map.entities.filter(e => (e.kind === 'portal' || e.kind === 'npc') && !told.has(e.x + ',' + e.y)).map(e => e.id);
    }, map, x, y);
    assert.deepEqual(missed, [], map);
  }
  assert.deepEqual(page.errors, []);
});

/* The two boards of the Rim stand in gateways, where nobody stops. Whoever walks the road has to
   learn on the way past that there is something to read: this walks it as the journey does, by
   key, from the last gate and then home, and is put down nowhere. */
test('on foot along the Rim, eye and ear both notice what there is to read, and not what it says', async () => {
  const page = await start();
  await page.run(async () => {
    const tools = {};
    Object.defineProperty(document, 'modelContext', { value: { registerTool(t) { tools[t.name] = t; } } });
    const script = document.createElement('script');
    script.src = './webmcp.js';
    await new Promise((resolve, reject) => { script.onload = resolve; script.onerror = reject; document.head.append(script); });
    window.agent = async () => JSON.stringify(await tools.strata_state.execute({}));
    // What of the picture, as it is now, is this thing's own: the pixels that change without it
    window.shows = id => {
      const e = StrataGame.view().map.entities.find(e => e.id === id);
      const canvas = document.querySelector('#strata-canvas'), pen = canvas.getContext('2d');
      const now = () => { StrataGame.face(StrataGame.heading()); return new Uint32Array(pen.getImageData(0, 0, canvas.width, canvas.height).data.buffer); };
      const whole = now();
      e.active = false;
      const without = now();
      e.active = true;
      now();
      let n = 0;
      for (let i = 0; i < whole.length; i++) if (whole[i] !== without[i]) n++;
      return n / (canvas.width / 480) ** 2;
    };
    window.where = () => { const v = StrataGame.view(); return [v.map.id, v.player_x, v.player_y].join(' '); };
  });
  const LINE = /ochre|measured|counting|starting its count|not done/i, WORD = /a word|walking|letter by letter|headed for|footprint|smaller print/i;

  // In through the last gate, as anybody comes
  const way = JOURNEY.map(cmd => cmd.Move);
  const at = await page.run(trace => trace.findIndex(cmd => StrataGame.step(cmd).map.id === 'quiet_rim'), JOURNEY);
  assert.ok(at > 0);
  assert.equal(await page.run('where()'), 'quiet_rim 16 26');
  const arrived = await page.run('StrataGame.save()');
  const stone = 'Stone with a line round it';
  const landed = await page.run('heard()');
  assert.ok(landed.includes(stone + ': 1 north, 1 west.'), landed);
  assert.equal(await page.run('StrataGame.heading()'), 'Up');
  assert.ok(await page.run('shows("ringed_stone")') > 400, 'it is in the picture before a step is taken');
  assert.ok((await page.run('listen()')).includes(stone + ': 1 north, 1 west.'));
  const told = await page.run('agent()');
  assert.match(told, /stone with a line round it: face it and interact/);
  assert.doesNotMatch(landed + told + await page.run('listen()'), LINE, 'what is written there is not given away');
  await page.press('ArrowUp');
  await page.until('where() === "quiet_rim 16 25"');
  assert.match(await page.run('heard()'), /Stone with a line round it to the west\./);
  await page.press('ArrowLeft'); // a turn, and it is ahead
  await page.press('Enter');
  await page.until('StrataGame.view().mode === "dialogue"');
  assert.match(await page.run('heard()'), /An ochre line lies along the ground here/);

  // Then on from the gate to the journey's last unbroken walk: home, by the way it takes
  let end = JOURNEY.length;
  while (!way[end - 1]) end--;
  let home = end;
  while (way[home - 1]) home--;
  await page.run((save, trace) => { StrataGame.load(save); trace.forEach(cmd => StrataGame.step(cmd)); }, arrived, JOURNEY.slice(at + 1, home));
  const noticed = [];
  for (const cmd of JOURNEY.slice(home, end)) {
    const seen = await page.run(cmd => {
      StrataGame.step(cmd);
      if (!where().startsWith('quiet_rim')) return null;
      return { at: where(), save: StrataGame.save(), heard: heard(), asked: listen(), pixels: shows('letters') };
    }, cmd);
    if (!seen) break;
    assert.doesNotMatch(seen.heard + seen.asked, WORD, seen.at);
    if ([seen.heard, seen.asked].every(said => said.includes('Row of small letters')) && seen.pixels > 60) noticed.push(seen);
  }
  assert.ok(noticed.length, 'the way home goes by without a word or a sight of the letters');
  assert.equal(await page.run('where()'), 'shallows 12 12', 'and it did go home');

  // And whoever turns aside from there reads the board
  await page.run(save => StrataGame.load(save), noticed.at(-1).save);
  assert.equal(await page.run('where()'), 'quiet_rim 14 3');
  await page.run('StrataGame.face("Down")');
  await page.press('ArrowUp');
  await page.until('where() === "quiet_rim 14 4"');
  await page.press('ArrowRight');
  await page.press('Enter');
  await page.until('StrataGame.view().mode === "dialogue"');
  assert.match(await page.run('heard()'), /A word is walking the path here/);
  assert.deepEqual(page.errors, []);
});

test('a gate gives its name once it has been gone through, to the eye and to the ear alike', async () => {
  const page = await start();
  await page.run('ashore(42)');
  const bar = () => page.run(() => {
    const drawn = [], write = CanvasRenderingContext2D.prototype.fillText;
    CanvasRenderingContext2D.prototype.fillText = function (text, ...at) { drawn.push(text); return write.call(this, text, ...at); };
    StrataGame.face(StrataGame.heading());
    CanvasRenderingContext2D.prototype.fillText = write;
    return drawn.filter(w => w.startsWith('→'));
  });
  await page.run('stand("shallows", 13, 4)');
  assert.deepEqual(await bar(), []);
  assert.match(await page.run('listen()'), / Door: 1 north\./);
  await page.run('StrataGame.step({ Move: "Up" })');
  assert.equal(await page.run('StrataGame.view().map.id'), 'cottage');
  assert.deepEqual(await bar(), ['→ Tide Village'], 'the way she came is known');
  await page.run('StrataGame.step({ Move: "Down" })');
  assert.equal(await page.run('StrataGame.view().map.id'), 'shallows');
  assert.deepEqual(await bar(), ['→ Your Cottage']);
  assert.match(await page.run('listen()'), / Your Cottage: 1 north\./);
  // What a shut gate asks for is on its board, and is told with it
  await page.run('stand("shallows", 40, 19, { flags: ["threshold_crossed"] })');
  assert.match(await page.run('listen()'), / Gate \(asks for Vigilia\): 1 north\./);
  assert.deepEqual(page.errors, []);
});

});
