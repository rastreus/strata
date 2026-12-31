// Films the game itself, in its own browser shell, a frame at a time and on the film's beat.
// Run: node promo/strata-intro/capture.cjs OUT_DIR [take...]
//
// Every take is the shipped page in the light theme, under clock.js, from a save of the recorded
// journey (tests/journey.json) on the shore. A beat is thirty frames. Leaves OUT_DIR/TAKE.mov,
// lossless.
const fs = require('node:fs');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const { launch } = require('../../tests/chrome.js');

const [out, ...only] = process.argv.slice(2);
const root = path.join(__dirname, '../..');
const clock = fs.readFileSync(path.join(__dirname, 'clock.js'), 'utf8');
const journey = JSON.parse(fs.readFileSync(path.join(root, 'tests/journey.json'), 'utf8'));
const BEAT = 30;

const PICTURE = { size: { width: 1920, height: 1080 } };
// Two pixels of the film to one of the game's, whose picture is PHONE_PICTURE of the page's own pixels across
const PHONE_PICTURE = 356;
const PHONE = { size: { width: 390, height: Math.round(1080 * PHONE_PICTURE / 480), touch: true, scale: 960 / PHONE_PICTURE }, phone: true };
// `at` is where she stands and looks. `play` is what is pressed, by frame.
// `grain` takes the picture's own 480x320 and shows 480x270 of it from under the bar, at four to one.
// On this page it is kept at three to one.
const move = to => page => page.run(to => { StrataGame.step({ Move: to }); }, to);
const face = to => page => page.run(to => { StrataGame.face(to); }, to);
const key = name => page => page.press(name);
const WILD = { step_counter: 9, rng: { state: 18 * 7919e9 } }; // the state that deals Strix Burl
const deck = (name, type) => async page => {
  const at = await page.run(name => { const b = document.querySelector(`[data-deck="${name}"]`).getBoundingClientRect(); return { x: b.left + b.width / 2, y: b.top + b.height / 2 }; }, name);
  await page.tell('Input.dispatchTouchEvent', { type, touchPoints: type === 'touchEnd' ? [] : [at] });
};
const pressed = (name, from, to) => ({ [from]: deck(name, 'touchStart'), [to]: deck(name, 'touchEnd') });

const FIGHT = { at: [37, 13, 'Left', WILD], frames: 10 * BEAT, play: { 0: move('Left'), [3.5 * BEAT]: key('ArrowLeft'), [4 * BEAT]: key('Enter'), [8 * BEAT]: key('Enter') } };

const TAKES = {
  // Up the pier, off the boat: a step to a beat
  pier: { ...PICTURE, grain: true, at: [14, 27, 'Up'], frames: 8 * BEAT, play: Object.fromEntries([1, 2, 3, 4, 5, 6, 7].map(b => [b * BEAT, move('Up')])) },
  // Over the planks, two to a beat
  bridge: { ...PICTURE, grain: true, at: [25, 11, 'Right'], frames: 4 * BEAT, play: Object.fromEntries([0, 1, 2, 3, 4, 5, 6].map(b => [b * BEAT / 2, move('Right')])) },
  // Looking is free: a look aside in the wood, and back
  wood: { ...PICTURE, grain: true, at: [20, 20, 'Up'], frames: 2 * BEAT, play: { 0: face('Right'), [BEAT]: face('Up') } },
  // Up to a door in the village
  house: { ...PICTURE, grain: true, at: [13, 6, 'Up'], frames: 2 * BEAT, play: { 0: move('Up'), [BEAT / 2]: move('Up') } },
  // Strix Burl, out of the wild growth by the road: met from behind, and struck twice
  battle: { ...PICTURE, ...FIGHT },
  // The first blow again, at ten to one
  close: { size: { width: 1920, height: 1080, scale: 10 / 3 }, ...FIGHT, clip: { x: 672, y: 60 + 3 * 25, width: 576, height: 324 }, from: 4 * BEAT, to: 6 * BEAT },
  phone: { ...PHONE, at: [26, 11, 'Right'], frames: 5 * BEAT, play: { ...pressed('up', 15, 27), ...pressed('up', 45, 57), ...pressed('up', 75, 87), ...pressed('right', 105, 117), ...pressed('up', 130, 142) } }
};

async function film(chrome, name, take) {
  const page = await chrome.open('LICENSE', take.size);
  await page.tell('Page.addScriptToEvaluateOnNewDocument', { source: clock });
  await page.go('./');
  for (let i = 0; !(await page.run('Boolean(window.StrataGame)')); i++) {
    if (i > 2000) throw new Error('the game never came');
    await page.run('tick(16)');
    await page.pause(5);
  }
  const settle = async n => { for (let i = 0; i < n; i++) { await page.run('tick(50)'); if (i % 4 === 0) await page.pause(4); } };
  // The page as it is under the phone, less the film this is a shot in
  if (take.phone) await page.run('document.querySelector(".film").hidden = true; document.querySelector(".film").style.display = "none"');
  if (!take.phone) await page.run('document.querySelector(".game-cabinet").classList.add("is-theatre"); dispatchEvent(new Event("resize"))');
  await settle(20);
  // The journey as far as its last step on the shore: three companions, and a morning's walk
  await page.run(journey => {
    StrataGame.begin(journey[0].NewRun.seed);
    for (const cmd of journey.slice(1)) {
      const { map, mode, party } = StrataGame.step(cmd);
      if (!['doorstep', 'doorstep_pier', 'shallows', 'cottage', 'cairn_study'].includes(map.id)) break;
      if (map.id === 'shallows' && mode === 'overworld' && party.length) window.kept = StrataGame.save();
    }
  }, journey);
  const stand = () => page.run((x, y, facing, more) => {
    const save = Object.assign(JSON.parse(kept), { toast: null }, more);
    Object.assign(save.player, { x, y, facing });
    StrataGame.load(JSON.stringify(save));
    StrataGame.face(facing);
  }, ...take.at);
  // Once through unseen, so that every picture it wants has come
  for (const seen of [false, true]) {
    await stand();
    await settle(40);
    await page.run('document.querySelector("#strata-status").textContent = ""; document.activeElement?.blur?.()');
    if (seen) { fs.rmSync(`${out}/${name}`, { recursive: true, force: true }); fs.mkdirSync(`${out}/${name}`, { recursive: true }); }
    const { from = 0, to = take.frames } = take;
    for (let f = 0; f < take.frames; f++) {
      if (take.play[f]) await take.play[f](page);
      await page.run(`tick(${1000 / 60})`);
      if (!seen) { if (f % 10 === 0) await page.pause(4); continue; }
      if (f < from || f >= to) continue;
      const file = `${out}/${name}/${String(f - from).padStart(4, '0')}.png`;
      const png = take.grain
        ? (await page.run('document.querySelector("#strata-canvas").toDataURL("image/png")')).split(',')[1]
        : (await page.tell('Page.captureScreenshot', { format: 'png', ...(take.clip ? { clip: { ...take.clip, scale: 1 } } : {}) })).data;
      fs.writeFileSync(file, Buffer.from(png, 'base64'));
    }
  }
  if (take.phone) {
    const wide = await page.run('document.querySelector("#strata-canvas").getBoundingClientRect().width');
    if (Math.abs(wide - PHONE_PICTURE) > 0.01) throw new Error('the phone’s picture is ' + wide + ' across');
  }
  if (page.errors.length) throw new Error(name + ': ' + page.errors.join('\n'));
  const made = spawnSync('ffmpeg', ['-v', 'error', '-y', '-framerate', '60', '-i', `${out}/${name}/%04d.png`,
    '-vf', (take.grain ? 'crop=1440:810:0:90,scale=480:270:flags=neighbor,scale=1920:1080:flags=neighbor,' : '') + 'format=rgb24', '-c:v', 'png', `${out}/${name}.mov`], { stdio: 'inherit' });
  if (made.status) throw new Error('ffmpeg: ' + name);
  console.log(name, take.frames);
}

(async () => {
  const chrome = await launch();
  try {
    await Promise.all(Object.entries(TAKES).filter(([name]) => !only.length || only.includes(name)).map(([name, take]) => film(chrome, name, take)));
  } finally { await chrome.close(); }
})().catch(err => { console.error(err); process.exit(1); });
