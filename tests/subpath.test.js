const { test } = require('node:test');
const assert = require('node:assert/strict');
const path = require('node:path');
const { launch, missing } = require('./chrome.js');

test('the project directory boots, plays and remembers the theme under its prefix', { skip: missing }, async t => {
  const chrome = await launch();
  t.after(() => chrome.close());
  for (const width of [1440, 390]) for (const dark of [false, true]) {
    const phone = width === 390;
    const page = await chrome.open('./', { width, height: phone ? 844 : 900, touch: phone, dark, still: true });
    await page.until('window.StrataGame && StrataGame.view().mode === "title"');
    const info = await page.run(() => ({
      url: location.href,
      overflow: document.documentElement.scrollWidth - innerWidth,
      resources: performance.getEntriesByType('resource').map(r => r.name),
      scheme: getComputedStyle(document.documentElement).getPropertyValue('--color-scheme').trim()
    }));
    assert.equal(info.url, page.site);
    assert.equal(info.overflow, 0);
    assert.equal(info.scheme, dark ? 'dark' : 'light');
    assert.ok(info.resources.includes(page.site + 'web/strata.wasm'));
    assert.deepEqual(info.resources.filter(url => !url.startsWith(page.site)), []);
    if (process.env.SHOTS) await page.shot(path.join(process.env.SHOTS, width + '-' + info.scheme + '.png'));
    assert.equal(await page.run('StrataGame.begin(42); StrataGame.view().seed'), 42);
    const choice = dark ? 'light' : 'dark';
    await page.click('[data-theme-value="' + choice + '"]');
    await page.go('index.html');
    await page.until('window.StrataGame');
    assert.equal(await page.run('document.querySelector("meta[name=color-scheme]").content'), choice);
    assert.deepEqual(page.errors, []);
  }
});
