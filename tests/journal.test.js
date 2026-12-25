const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { launch, missing } = require('./chrome.js');

const core = path.join(__dirname, '../crates/strata-core');
const old = JSON.parse(fs.readFileSync(path.join(core, 'tests/fixtures/phase1.json')));
const graph = ['threads.graph', 'accounts.graph']
  .map(name => fs.readFileSync(path.join(core, 'assets/graph', name), 'utf8')).join('\n');

test('a thread wonders, never directs, scores or names a destination', () => {
  const lines = [...graph.matchAll(/^(question|kept) (.+)$/gm)];
  assert.ok(lines.length);
  for (const [, kind, line] of lines) {
    if (kind === 'question') assert.match(line, /^(Who|What|Where|Which|Why|How) [^?.!]+\?$/);
    assert.doesNotMatch(line, /\b(you|your|should|must|need to|go to|head to|return to|find|bring|visit|ask|talk to|look for|collect|seek|try|seed|threads?|remaining|missed)\b|[\d%✓]/i);
    assert.doesNotMatch(line, /\b(Stair|Roundel|Quiet Rim|Vault|Chime|Mola Strata)\b/i);
  }
});

test('the phone Journal reads from the crossing to the last path and back', { skip: missing }, async () => {
  const chrome = await launch();
  try {
    for (const width of [390, 320]) {
      const page = await chrome.open('./', { width, height: width === 320 ? 568 : 844, still: true, touch: true, dark: width === 320 });
      await page.until('window.StrataGame');
      await page.press('Enter');
      const first = await page.run(() => {
        const before = StrataGame.view().current_beat_label;
        while (StrataGame.view().mode === 'dialogue') StrataGame.step('Confirm');
        StrataGame.choose('journal');
        window.panel = document.querySelector('#strata-menu-panel');
        return [before, panel.firstElementChild.firstElementChild.textContent,
          panel.querySelectorAll('.strata-node').length,
          panel.querySelector('.strata-node text').getBoundingClientRect().height >= 12, panel.textContent.match(/\?/g)?.length,
          /Ordinary World|Threads|Paths/.test(panel.textContent)];
      });
      assert.deepEqual(first, ['', 'What is the Stair?', 1, true, 1, false]);
      const seen = await page.run(save => {
        save.run.closed.push('writing_desk');
        save.run.decisions.push({ hub: 'walker', node: 'start', choice: 5, unpicked: false });
        StrataGame.load(JSON.stringify(save));
        StrataGame.choose('journal');
        const v = StrataGame.view();
        return {
          rows: [...panel.querySelectorAll('.game-thread')].map(el => el.textContent),
          expected: v.threads.map(t => t.place + ' · ' + t.question + (t.kept || '')),
          styles: [...new Set([...panel.querySelectorAll('.game-thread')].map(el => getComputedStyle(el).borderLeftStyle))].sort(),
          count: Object.keys(v).filter(k => /thread/i.test(k)),
          labels: [...panel.querySelectorAll('.game-subhead')].map(el => el.textContent),
          html: panel.innerHTML, over: panel.scrollWidth - panel.clientWidth,
          steps: Number(panel.dataset.entries) - 1
        };
      }, old);
      assert.deepEqual(seen.rows, seen.expected);
      assert.deepEqual(seen.styles, ['dashed', 'dotted', 'double']);
      assert.deepEqual(seen.count, ['threads']);
      assert.ok(seen.labels.includes('Threads'));
      assert.doesNotMatch(seen.html, /Meeting the Mentor|\d+\s+threads?|threads?\s*[:(]?\s*\d+|[✓%]/i);
      assert.equal(seen.over, 0);
      assert.ok(seen.steps > 2);
      for (let i = 0; i < seen.steps; ++i) {
        await page.press('ArrowDown');
        assert.deepEqual(await page.run('[+panel.dataset.entry, panel.scrollTop, panel.scrollHeight - panel.clientHeight]'), [i + 1, 0, 0]);
      }
      assert.ok(await page.run("panel.querySelector('.game-decisions li:last-child').offsetHeight"));
      for (let i = 0; i < seen.steps; ++i) await page.press('ArrowUp');
      await page.until('panel.dataset.entry === "0" && !panel.scrollTop');
      assert.deepEqual(page.errors, []);
    }
  } finally { await chrome.close(); }
});

test('the threads draw together on the stair, and not a step before', { skip: missing }, async () => {
  const chrome = await launch();
  try {
    const page = await chrome.open('./', { width: 390, height: 844, still: true, touch: true });
    await page.until('window.StrataGame');
    const seen = await page.run(save => {
      StrataGame.load(JSON.stringify(save));
      StrataGame.choose('journal');
      const panel = document.querySelector('#strata-menu-panel');
      const before = {
        lines: [...panel.querySelectorAll('.gather-line')].map(el => el.textContent),
        keys: Object.keys(StrataGame.view()).filter(k => /gather/i.test(k)),
        threads: StrataGame.view().threads.map(t => t.gather === undefined),
      };
      const later = JSON.parse(JSON.stringify(save));
      later.current_beat = 'ApproachInmostCave';
      StrataGame.load(JSON.stringify(later));
      StrataGame.choose('journal');
      const fresh = document.querySelector('#strata-menu-panel');
      const v = StrataGame.view();
      const after = {
        lines: [...fresh.querySelectorAll('.gather-line')].map(el => el.textContent),
        under: (() => {
          const line = fresh.querySelector('.gather-line');
          return line ? line.nextElementSibling.className : null;
        })(),
        gathered: v.threads.map(t => t.gather).filter(Boolean),
        members: v.threads.filter(t => t.gather).map(t => t.status),
        over: fresh.scrollWidth - fresh.clientWidth,
      };
      return { before, after };
    }, old);
    assert.deepEqual(seen.before.lines, [], 'nothing gathers before the stair');
    assert.deepEqual(seen.before.keys, [], 'and the view says nothing of it');
    assert.ok(seen.before.threads.every(Boolean), 'nor any thread of it');
    assert.deepEqual(seen.after.lines,
      ['Everything held up here is held up from underneath.', 'What is written here is written for somebody.'],
      'each line arrives once, with any of its threads missing');
    assert.deepEqual(seen.after.gathered,
      ['Everything held up here is held up from underneath.',
        'What is written here is written for somebody.',
        'What is written here is written for somebody.'],
      'three threads, two lines: they were one thing all along');
    assert.deepEqual(seen.after.under, 'game-thread is-loose',
      'the thread stands under the line');
    assert.deepEqual(seen.after.members, ['loose', 'loose', 'loose']);
    assert.equal(seen.after.over, 0);
    assert.deepEqual(page.errors, []);
  } finally { await chrome.close(); }
});

test('only the weave changes as a pier becomes familiar, even with the save alone', { skip: missing }, async () => {
  const chrome = await launch();
  try {
    const page = await chrome.open('./', { width: 390, height: 844, still: true, touch: true });
    await page.until('window.StrataGame');
    const seen = await page.run(() => {
      ashore(42);
      const g = StrataGame;
      const save = JSON.parse(g.save());
      const { x, y } = save.run.marks.find(m => m.hub === 'stray_name');
      Object.assign(save.player, { x, y });
      g.load(JSON.stringify(save));
      const chart = () => {
        const raw = g.save();
        g.choose('journal');
        const svg = document.querySelector('.strata-graph').cloneNode(true);
        const pier = svg.querySelector('.strata-pier');
        const fill = pier.getAttribute('fill'), said = svg.getAttribute('aria-label');
        const dark = svg.querySelector(fill.slice(4, -1) + ' path').getAttribute('d').split('M').length - 1;
        // The pier and its cap, which is all there is to see of the lowest, wear one weave
        const worn = [...svg.querySelectorAll('[fill^="url("]')];
        if (worn.length !== 2 || worn.some(el => el.getAttribute('fill') !== fill)) throw Error('two weaves');
        worn.forEach(el => el.removeAttribute('fill'));
        svg.removeAttribute('aria-label');
        g.load(raw);
        return { fill, dark, said, html: svg.outerHTML };
      };
      const thin = chart();
      g.step('Confirm');
      g.step('Cancel');
      const read = chart();
      g.step('Confirm');
      g.step({ Select: 0 });
      g.step({ Select: 1 });
      const tied = chart();
      const raw = g.save();
      const as = change => {
        const next = JSON.parse(raw);
        change(next.run);
        g.load(JSON.stringify(next));
        return chart();
      };
      localStorage.removeItem('strata-trail-v1');
      ashore(7);
      const restored = as(() => {});
      const hearsay = as(run => { run.standing.sky = 9; run.familiar.sky = ['met:cometes', 'read:slow_clock', 'tied:clock']; });
      const full = as(run => run.familiar.shallows.push('met:hydra'));
      const more = as(run => run.familiar.shallows.push('met:hydra', 'met:nodus', 'read:tide_pool'));
      const passing = as(run => { run.decisions = []; run.familiar.shallows = ['met:catena', 'met:hydra', 'met:nodus', 'met:oniscus']; });
      return { thin, read, tied, restored, hearsay, full, more, passing, here: JSON.parse(raw).run.familiar.shallows };
    });
    assert.deepEqual(seen.here, ['read:stray_name', 'tied:ink']);
    const steps = [seen.thin, seen.read, seen.tied, seen.full];
    assert.equal(new Set(steps.map(s => s.fill)).size, 4);
    steps.reduce((a, b) => { assert.ok(a.dark < b.dark, 'each step is a fuller weave'); return b; });
    // The ear gets the weave in words, and never a number of them
    assert.deepEqual(steps.map(s => s.said), ['', ', a little known', ', half known', ', well known']
      .map(known => `World routes. Been to: Tide Village${known}. Here: Tide Village.`));
    for (const other of Object.values(seen).filter(s => s.html)) assert.equal(other.html, seen.thin.html);
    assert.deepEqual(seen.restored, seen.tied);
    assert.deepEqual(seen.hearsay, seen.tied, 'a place not visited draws nothing');
    assert.deepEqual(seen.more, seen.full, 'and there is nothing past full');
    assert.deepEqual(seen.passing, seen.read, 'meeting everybody the road meets is not seeking');
    assert.deepEqual(page.errors, []);
  } finally { await chrome.close(); }
});

test('conflicting accounts stand side by side until looked at, while a companion’s part stays', { skip: missing }, async () => {
  const chrome = await launch();
  try {
    const sizes = [
      { width: 1000, height: 900, dark: false, touch: false },
      { width: 390, height: 844, dark: false, touch: true },
      { width: 390, height: 844, dark: true, touch: true },
      { width: 320, height: 568, dark: true, touch: true }
    ];
    for (const opts of sizes) {
      const page = await chrome.open('./', { ...opts, still: true });
      await page.until('window.StrataGame');
      const seen = await page.run(() => {
        ashore(42);
        const save = JSON.parse(StrataGame.save());
        save.run.decisions.push({ hub: 'full_bucket', node: 'start', choice: 0, unpicked: false });
        save.run.heard.push(
          { thread: 'bucket', telling: 'home', who: 'oniscus-basalt', map: 'shallows' },
          { thread: 'bucket', telling: 'away', who: 'cometes-rime', map: 'sky' }
        );
        StrataGame.load(JSON.stringify(save));
        StrataGame.choose('journal');
        const panel = document.querySelector('#strata-menu-panel');
        const next = () => document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true }));
        next();
        const looseCards = [...panel.querySelectorAll('.thread-account')];
        const loose = {
          count: looseCards.length,
          tops: looseCards.map(el => Math.round(el.getBoundingClientRect().top)),
          texts: looseCards.map(el => el.textContent),
          over: panel.scrollWidth - panel.clientWidth,
          kept: panel.querySelector('.game-thread > span')?.textContent || ''
        };
        if (window.SHOT_ACCOUNTS) {
          panel.querySelector('.game-thread').scrollIntoView({ block: 'center', behavior: 'instant' });
        }
        save.run.heard.push({ thread: 'bucket', telling: 'Gravitas', who: 'nodus-gneiss', map: 'shallows' });
        save.run.decisions.push({ hub: 'full_bucket', node: 'legs', choice: 0, unpicked: false });
        StrataGame.load(JSON.stringify(save));
        StrataGame.choose('journal');
        next();
        const tiedCards = [...panel.querySelectorAll('.thread-account')];
        const tied = {
          count: tiedCards.length,
          texts: tiedCards.map(el => el.textContent),
          kept: panel.querySelector('.game-thread > span')?.textContent || '',
          over: panel.scrollWidth - panel.clientWidth
        };
        return { loose, tied };
      });
      assert.equal(seen.loose.count, 2);
      assert.match(seen.loose.texts[0], /Oniscus Basalt.*Tide Village.*every evening/);
      assert.match(seen.loose.texts[1], /Cometes Rime.*Sky.*every morning/);
      assert.equal(seen.loose.kept, '');
      assert.equal(seen.loose.over, 0, `${opts.width} ${opts.dark}`);
      if (opts.width >= 390) {
        assert.equal(seen.loose.tops[0], seen.loose.tops[1], `side by side at ${opts.width}`);
      }
      assert.equal(seen.tied.count, 1, 'hearsay leaves the page once looked at');
      assert.match(seen.tied.texts[0], /Nodus Gneiss.*Tide Village.*No hands carried it/);
      assert.match(seen.tied.kept, /crab in it/);
      assert.equal(seen.tied.over, 0, `tied ${opts.width} ${opts.dark}`);
      assert.deepEqual(page.errors, []);
    }
  } finally { await chrome.close(); }
});
