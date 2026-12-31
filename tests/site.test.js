// The site around the game: three pages under one directory, in one masthead and foot.
// Run: node --test tests/site.test.js. Set SHOTS to a directory for pictures of them.
const { describe, test, before, after } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { launch, missing } = require('./chrome.js');

const ROOT = path.join(__dirname, '..');
const read = file => fs.readFileSync(path.join(ROOT, file), 'utf8');
const PAGES = { play: '', bestiary: 'bestiary/', country: 'country/' };
const FILES = Object.values(PAGES).map(dir => dir + 'index.html');

// Every address in a page or a stylesheet, but data and fragments
const links = (file, text = read(file)) => (file.endsWith('.css')
  ? [...text.matchAll(/url\((?!["']?data:)["']?([^"')]+)/g)]
  : [...text.matchAll(/\s(?:href|src|poster)="([^"]*)"/g)]).map(m => m[1]).filter(to => !to.startsWith('#'));

// The one address outside: the Playdate build, a release on GitHub
const RELEASE = 'https://github.com/rastreus/strata/releases/download/v2026.12.30/Strata.pdx.zip';

test('every address is relative, and leads to something in the project', () => {
  const css = ['web/strata.css', 'web/site.css', 'web/fonts/type.css', 'bestiary/bestiary.css'];
  for (const file of [...FILES, ...css]) {
    for (const to of links(file)) {
      if (file === 'index.html' && to === RELEASE) continue;
      assert.doesNotMatch(to, /^(\/|[a-z][a-z+.-]*:)/i, `${file}: ${to}`);
      const at = path.join(ROOT, path.dirname(file), to.replace(/[?#].*/, ''));
      assert.ok(at === ROOT || at.startsWith(ROOT + path.sep), `${file}: ${to} leaves the project`);
      assert.ok(fs.existsSync(at.endsWith(path.sep) || fs.statSync(at).isDirectory() ? path.join(at, 'index.html') : at), `${file}: ${to}`);
    }
  }
  // Nor is one put together from the root of the host in a script
  for (const file of ['bestiary/bestiary.js', 'dex.js', 'blink.js', 'theme.js', 'webmcp.js', ...fs.readdirSync(path.join(ROOT, 'web')).filter(f => f.endsWith('.js')).map(f => 'web/' + f)]) {
    assert.doesNotMatch(read(file), /(?:src|href)\s*=\s*['"]\/|(?:fetch|URL)\(['"]\/|rastreus\.com/, file);
  }
});

test('the three pages wear one masthead and one foot', () => {
  const part = (file, tag) => {
    const [found] = read(file).match(new RegExp(`<${tag}[ >][\\s\\S]*?</${tag}>`, 'g')).filter(s => /class="(masthead|foot)"/.test(s));
    return found.replaceAll('../', '').replaceAll('href="./"', 'href=""').replace(' aria-current="page"', '');
  };
  for (const file of FILES.slice(1)) for (const tag of ['header', 'footer']) assert.equal(part(file, tag), part(FILES[0], tag), file);
  for (const file of FILES) assert.equal(read(file).match(/aria-current="page"/g).length, 1, file);
});

// What the ferryman says is quoted as he says it, and what the game keeps is not given away.
test('the country page keeps the game’s secrets', () => {
  const page = read('country/index.html');
  const seen = page.replace(/<!--[\s\S]*?-->|<(script|style)[\s\S]*?<\/\1>/g, '').replace(/<[^>]+>/g, ' ').replace(/\s+/g, ' ');
  const endings = [...read('crates/strata-core/assets/graph/endings.graph').matchAll(/^title (.+)$/gm)].map(m => m[1]);
  for (const word of ['Stair', 'ending', 'chime', 'Roundel', 'Rim', 'Vault', 'Mola', 'seed', 'spoiler', 'threads', 'fog of war', 'quiet hour', 'gather', 'ochre', 'small print', 'callback', ...endings]) {
    assert.ok(!seen.toLowerCase().includes(word.toLowerCase()), word);
  }
  const boat = read('crates/strata-core/src/doorstep.rs');
  const quoted = [...page.match(/<blockquote>([\s\S]*?)<\/blockquote>/)[1].matchAll(/<p>(.*?)<\/p>/g)].map(m => m[1]);
  assert.equal(quoted.length, 3);
  for (const line of quoted) assert.ok(boat.includes(line), line);
});

// The strip under the game says no more than is so: the Playdate runs it, the iPhone does not yet
test('what is under the game keeps the secrets, and claims nothing early', () => {
  const [strip] = read('index.html').match(/<section class="wrap-wide elsewhere"[\s\S]*?<\/section>/);
  const endings = [...read('crates/strata-core/assets/graph/endings.graph').matchAll(/^title (?:The )?(.+)$/gm)].map(m => m[1]);
  for (const word of ['stair', 'ending', 'chime', 'roundel', 'rim', 'vault', 'mola', 'sleep', 'asleep', ...endings]) assert.doesNotMatch(strip, new RegExp(`\\b${word}`, 'i'), word);
  assert.match(strip, /<h3>Playdate <span>running on the console<\/span>/);
  assert.match(strip, /<h3>iPhone<\/h3>/);
  assert.match(strip, /alt="Strata in the iPhone simulator:/);
  // One link, the Playdate's badge. The iPhone's says it is coming, once to the eye and once to the ear
  const links = [...strip.matchAll(/<a\b[^>]*>[\s\S]*?<\/a>/g)].map(m => m[0]);
  assert.equal(links.length, 1);
  assert.ok(links[0].includes(`href="${RELEASE}"`) && links[0].includes('alt="Download for Playdate"'));
  const [coming] = strip.match(/<span class="badge is-coming"[\s\S]*?<\/span><\/span>/);
  assert.match(coming, /role="img" aria-label="Download on the App Store — coming soon"/);
  assert.match(coming, /<span aria-hidden="true">Coming Soon<\/span>/);
  assert.doesNotMatch(strip.replace(links[0], '').replace(coming, ''), /app store|testflight|download|available|catalog|coming soon/i);
  for (const file of ['llms.txt', 'llms-full.txt']) assert.ok(read(file).includes(`(${RELEASE})`), file);
  for (const name of ['playdate', 'iphone']) {
    const png = fs.readFileSync(path.join(ROOT, `web/on-${name}.png`));
    assert.deepEqual([png.readUInt32BE(16), png.readUInt32BE(20)], [400, 240], name);
  }
});

// The files for readers and for agents keep them too: where the crossing leads, and how it can
// end. What pieces.mjs writes between its marks is the Bestiary's own text, creatures and places
// by name, so there only the Stair and the names of the endings are looked for.
test('the README and both files for agents keep the game’s secrets', () => {
  const endings = [...read('crates/strata-core/assets/graph/endings.graph').matchAll(/^title (?:The )?(.+)$/gm)].map(m => m[1]);
  assert.equal(endings.length, 5);
  const holds = (text, words) => words.filter(word => new RegExp(`\\b${word}\\b`, 'i').test(text));
  for (const file of ['llms.txt', 'llms-full.txt', 'README.md']) {
    const text = read(file);
    const flat = s => s.replace(/[\s*_`]+/g, ' ');
    assert.deepEqual(holds(flat(text), ['the Stair', ...endings]), [], file);
    const own = flat(text.replace(/<!-- (\w+): written by pieces\.mjs -->[\s\S]*?<!-- \/\1 -->/g, ''));
    assert.deepEqual(holds(own, ['stairs?', 'endings?', 'chimes?', 'sleeper', 'sleeping', 'Roundel', 'Rim', 'Vault', 'Excubitor', 'Hematite Key', 'threads?', 'fog of war', 'quiet hours?', 'gathers?', 'small print', 'callback']), [], file);
    // Nor how long the journey is, which the game itself keeps until its last act
    assert.doesNotMatch(own, /\b(?:12|twelve)\b[^.]{0,24}\bbeats?\b|\bbeats?\b[^.]{0,12}\b(?:12|twelve)\b/i, file);
  }
});

// Nor what a search engine, a shared link or an open tab says of a page before it is opened
test('no page’s own description gives away who is asleep, or where the roads lead', () => {
  let read = 0;
  for (const dir of Object.values(PAGES)) {
    const html = fs.readFileSync(path.join(ROOT, dir, 'index.html'), 'utf8');
    const told = [...html.matchAll(/<meta\b[^>]*\bcontent="([^"]*)"|<title>([^<]*)</g)].map(m => m[1] || m[2]);
    read += told.length;
    assert.ok(told.some(words => /Strata/.test(words)), dir);
    for (const words of told) assert.doesNotMatch(words, /\bmola\b|asleep|sleep|dream|chime|\bstairs?\b|\brim\b|roundel|ending/i, dir + 'index.html');
  }
  assert.ok(read >= 6);
});

// A card is fetched by whoever shows it, so its addresses are whole. The words are the page's own
test('a shared link to the game shows its card', () => {
  const html = read('index.html');
  const [, title] = html.match(/<title>([^<]*)</);
  const [, description] = html.match(/<meta name="description" content="([^"]*)"/);
  const image = 'https://rastreus.com/strata/og-image.png';
  const told = kind => [...html.matchAll(new RegExp(`<meta ${kind}:([a-z_:]+)" content="([^"]*)"`, 'g'))].map(m => [m[1], m[2]]);
  assert.deepEqual(told('property="og'), [
    ['type', 'website'], ['site_name', 'rastreus.com'], ['url', 'https://rastreus.com/strata/'],
    ['title', title], ['description', description],
    ['image', image], ['image:type', 'image/png'], ['image:width', '1200'], ['image:height', '630'], ['image:alt', 'Strata']
  ]);
  assert.deepEqual(told('name="twitter'), [['card', 'summary_large_image'], ['title', title], ['description', description], ['image', image]]);
  const png = fs.readFileSync(path.join(ROOT, 'og-image.png'));
  assert.deepEqual([png.toString('latin1', 1, 4), png.readUInt32BE(16), png.readUInt32BE(20)], ['PNG', 1200, 630]);
});

describe('the site in a browser, under its directory', { skip: missing, concurrency: 4, timeout: 60000 }, () => {
let chrome;
before(async () => { chrome = await launch(); });
after(async () => { await chrome.close(); });

test('every page fits, in both themes, asks for nothing outside, and holds still', async () => {
  for (const [name, dir] of Object.entries(PAGES)) {
    await Promise.all([1440, 1000, 768, 390, 320].flatMap(width => [false, true].map(async dark => {
      const phone = width < 600;
      const page = await chrome.open(dir || './', { width, height: phone ? 844 : 900, touch: phone, scale: phone ? 2 : 1, dark, still: true });
      if (name === 'play') await page.until('window.StrataGame');
      await page.run('document.fonts.ready.then(() => {})');
      const where = `${name} ${width} ${dark ? 'dark' : 'light'}`;
      const seen = await page.run(() => ({
        over: document.documentElement.scrollWidth - document.documentElement.clientWidth,
        rows: new Set([...document.querySelectorAll('.wordmark, .masthead nav a')].map(a => { const b = a.getBoundingClientRect(); return Math.round((b.top + b.bottom) / 2); })).size,
        moving: document.getAnimations().length,
        broken: [...document.images].filter(img => img.complete && img.getAttribute('src') && !img.naturalWidth).map(img => img.src),
        asked: performance.getEntriesByType('resource').map(r => r.name),
        ink: getComputedStyle(document.documentElement).getPropertyValue('--color-scheme').trim(),
        current: document.querySelector('.masthead [aria-current]').getAttribute('href')
      }));
      assert.deepEqual([seen.over, seen.rows, seen.moving, seen.broken, seen.ink], [0, 1, 0, [], dark ? 'dark' : 'light'], where);
      assert.deepEqual(seen.asked.filter(url => !url.startsWith(page.site)), [], where);
      if (process.env.SHOTS) await page.shot(path.join(process.env.SHOTS, `${name}-${width}-${dark ? 'dark' : 'light'}.png`), name === 'country');
      assert.deepEqual(page.errors, [], where);
    })));
  }
});

test('the masthead leads from page to page and back, and a theme goes along', async () => {
  const page = await chrome.open('./', { still: true });
  await page.until('window.StrataGame');
  await page.click('[data-theme-value="dark"]');
  const at = async (word, dir) => {
    await page.run(word => { window.old = true; [...document.querySelectorAll('.masthead nav a')].find(a => a.textContent === word).click(); }, word);
    await page.until('!window.old && document.readyState === "complete"');
    assert.equal(await page.run('location.href'), page.site + dir);
    assert.equal(await page.run('document.querySelector(".masthead [aria-current]").textContent'), word);
    assert.equal(await page.run('document.querySelector("meta[name=color-scheme]").content'), 'dark');
    assert.equal(await page.run('document.querySelector("[data-theme-value=dark]").getAttribute("aria-checked")'), 'true');
  };
  await at('Bestiary', 'bestiary/');
  await at('Country', 'country/');
  await at('Play', '');
  await page.until('window.StrataGame');
  await at('Country', 'country/');
  await page.click('.core .is-deep .piece-link');
  await page.until('location.hash === "#talpa-anthracite" && document.querySelector(".dex-name")?.textContent === "Talpa Anthracite"');
  await at('Country', 'country/');
  await page.click('.begin');
  await page.until('window.StrataGame && StrataGame.view().mode === "title"');
  assert.deepEqual(page.errors, []);
});

test('the game is whole on the first screen, and the masthead never in its way', async () => {
  const sizes = [[390, 844], [390, 664], [375, 553], [320, 568], [430, 932], [768, 1024],
    [844, 390], [932, 430], [667, 375], [1024, 768], [1280, 600], [1280, 720], [1366, 768], [1440, 900]];
  await Promise.all(sizes.map(async ([width, height]) => {
    const page = await chrome.open('./', { width, height, touch: true, still: true });
    await page.until('window.StrataGame');
    const seen = await page.run(() => {
      const box = q => document.querySelector(q).getBoundingClientRect();
      const game = box('.game-cabinet'), head = box('.masthead');
      return { whole: game.top >= 0 && Math.floor(game.bottom) <= innerHeight, apart: head.bottom <= game.top || head.top >= game.bottom, y: scrollY };
    });
    assert.deepEqual(seen, { whole: true, apart: true, y: 0 }, width + 'x' + height);
  }));
});

test('the other machines’ screens land on whole pixels, between the game and the foot', async () => {
  for (const [width, height, scale] of [[1440, 900, 1], [1000, 900, 2], [768, 1024, 2], [390, 844, 3], [390, 844, 2], [320, 568, 2], [844, 390, 3]]) {
    const page = await chrome.open('./', { width, height, scale, touch: width < 900, still: true });
    await page.until('window.StrataGame');
    const seen = await page.run(async () => {
      const images = [...document.querySelectorAll('.elsewhere .screen-frame img')];
      images.forEach(img => { img.loading = 'eager'; });
      await Promise.all(images.map(img => img.decode()));
      const top = q => document.querySelector(q).getBoundingClientRect().top;
      return {
        badges: [...document.querySelectorAll('.badge')].map(b => b.getBoundingClientRect().height),
        whole: images.map(img => img.getBoundingClientRect().width * devicePixelRatio / img.naturalWidth).map(n => Math.round(n) >= 1 && Math.abs(n - Math.round(n)) < 0.01),
        order: document.querySelector('.game-cabinet').getBoundingClientRect().bottom <= top('.elsewhere') && top('.masthead') < top('.elsewhere') && top('.elsewhere') < top('.foot')
      };
    });
    assert.deepEqual(seen, { badges: [48, 48], whole: [true, true], order: true }, `${width}x${height}@${scale}`);
    assert.deepEqual(page.errors, []);
  }
});

// The film waits to be asked, and its keys are its own: Space starts it and does not press the game
test('the film under the game loads on its button, and leaves the game alone', async () => {
  for (const [width, scale] of [[1440, 1], [390, 3], [320, 2]]) {
    const page = await chrome.open('./', { width, height: 844, scale, still: true });
    await page.until('window.StrataGame');
    const seen = await page.run(() => {
      const film = document.querySelector('.elsewhere video.film');
      const box = film.getBoundingClientRect();
      const list = document.querySelector('.elsewhere ul').getBoundingClientRect();
      return {
        waits: film.paused && !film.autoplay && film.preload === 'none' && film.networkState !== film.NETWORK_LOADING && film.readyState === 0,
        shown: film.controls && film.playsInline && !!film.poster && !!film.getAttribute('aria-label'),
        shape: Math.abs(box.width / box.height - 16 / 9) < 0.02,
        width: Math.abs(box.left - list.left) < 1 && Math.abs(box.right - Math.max(list.right, box.right)) < 1 && box.right <= innerWidth,
        under: document.querySelector('.game-cabinet').getBoundingClientRect().bottom <= box.top
      };
    });
    assert.deepEqual(seen, { waits: true, shown: true, shape: true, width: true, under: true }, `${width}`);
    if (width === 1440) {
      const passed = await page.run(() => {
        const film = document.querySelector('video.film');
        const before = JSON.stringify(StrataGame.view());
        const open = ['Enter', ' ', 'ArrowUp', 'm'].map(key => film.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true })));
        return open.every(Boolean) && JSON.stringify(StrataGame.view()) === before;
      });
      assert.ok(passed);
      await page.run(() => { const film = document.querySelector('video.film'); film.muted = true; return film.play(); });
      await page.until('document.querySelector("video.film").currentTime > 0.2');
      assert.deepEqual(await page.run(() => { const f = document.querySelector('video.film'); return [f.videoWidth, f.videoHeight, Math.round(f.duration)]; }), [1920, 1080, 36]);
    }
    assert.deepEqual(page.errors, [], `${width}`);
  }
});

test('a thumb on the buttons while the page scrolls is no error', async () => {
  const page = await chrome.open('./', { width: 390, height: 844, scale: 3, touch: true, still: true });
  await page.until('window.StrataGame');
  const [under, a] = await page.run(() => ['.elsewhere', '.deck-a'].map(q => {
    const box = document.querySelector(q).getBoundingClientRect();
    return { x: Math.round(box.left + box.width / 2), y: Math.round(box.top + 40) };
  }));
  const tell = (type, touchPoints) => page.tell('Input.dispatchTouchEvent', { type, touchPoints });
  await tell('touchStart', [{ ...under, id: 1 }]);
  for (const by of [30, 60, 90]) await tell('touchMove', [{ x: under.x, y: under.y - by, id: 1 }]);
  await page.until('scrollY > 0');
  const y = a.y - await page.run('Math.round(scrollY)');
  await tell('touchStart', [{ x: under.x, y: under.y - 90, id: 1 }, { x: a.x, y, id: 2 }]);
  await tell('touchEnd', []);
  await page.pause(100);
  assert.deepEqual(page.errors, []);
});

test('keys on the masthead are the page’s, and do not press the game', async () => {
  const page = await chrome.open('./', { still: true });
  await page.until('window.StrataGame');
  await page.run('document.querySelector(".masthead nav a[href=\\"country/\\"]").focus()');
  await page.press('Enter');
  await page.until('location.pathname.endsWith("/country/")');
  assert.deepEqual(page.errors, []);
});

test('the country page needs no scripts for what it says', async () => {
  const page = await chrome.open('country/', { still: true });
  assert.deepEqual(await page.run(() => [
    [...document.querySelectorAll('.core h3')].map(h => h.textContent),
    [...document.querySelectorAll('.five h3')].map(h => h.firstChild.data.trim()),
    document.querySelectorAll('.keys dt').length
  ]), [['The Sky', 'Shallows', 'Grown Country', 'Stone Country', 'The Deep'], ['Sonus', 'Somnus', 'Gravitas', 'Silentium', 'Vigilia'], 8]);
});

});
