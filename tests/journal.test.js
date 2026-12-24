const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { launch, missing } = require('./chrome.js');

const core = path.join(__dirname, '../crates/strata-core');
const old = JSON.parse(fs.readFileSync(path.join(core, 'tests/fixtures/phase1.json')));
const graph = fs.readFileSync(path.join(core, 'assets/graph/threads.graph'), 'utf8');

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
          steps: Math.ceil((panel.scrollHeight - panel.clientHeight) / 120) + 1
        };
      }, old);
      assert.deepEqual(seen.rows, seen.expected);
      assert.deepEqual(seen.styles, ['dashed', 'dotted', 'double']);
      assert.deepEqual(seen.count, ['threads']);
      assert.ok(seen.labels.includes('Threads'));
      assert.doesNotMatch(seen.html, /Meeting the Mentor|\d+\s+threads?|threads?\s*[:(]?\s*\d+|[✓%]/i);
      assert.equal(seen.over, 0);
      assert.ok(seen.steps > 2);
      for (let i = 0; i < seen.steps; ++i) await page.press('ArrowDown');
      await page.until('panel.scrollTop + panel.clientHeight >= panel.scrollHeight - 1');
      for (let i = 0; i < seen.steps; ++i) await page.press('ArrowUp');
      await page.until('panel.scrollTop === 0');
      assert.deepEqual(page.errors, []);
    }
  } finally { await chrome.close(); }
});
