// What else the film is made of, out of the shipped page: the eighty drawings, and the game's own
// voices. Run: node promo/strata-intro/art.cjs OUT_DIR
//
// cast.bin is every drawing in the Bestiary's order, 128 square, a byte to a pixel: 0 ink, 255 paper,
// as they are drawn. turns.mov is the last twenty of the forty-eight cuts of each of TURNS, as the
// strips have them. NAME.wav is a cue of web/strata-score.js on the instrument of web/strata-audio.js.
const fs = require('node:fs');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const { launch } = require('../../tests/chrome.js');

const out = process.argv[2];
const root = path.join(__dirname, '../..');
const TURNS = ['lophius-geode', 'cervus-fulgurite', 'medusa-obsidian', 'nautilus-cairn', 'saturnia-shale', 'persona-mica', 'mola-strata'];
const RATE = 48000;

const cues = {
  wood: { name: 'step', ground: '=' }, 'wood-2': { name: 'step', ground: '=', foot: 1 },
  path: { name: 'step', ground: ',' }, 'path-2': { name: 'step', ground: ',', foot: 1 },
  wild: { name: 'step', ground: '"' }, page: { name: 'page', degree: 2 },
  meet: { name: 'meet', kind: 'Vigilia' }, point: { name: 'move', degree: 1 },
  blow: { name: 'blow', by: 'us', kind: 'Vigilia', force: 'hard' }, answer: { name: 'blow', by: 'them', kind: 'Vigilia', force: 'even' },
  yield: { name: 'yield', kind: 'Vigilia' }, cross: { name: 'leaf' }
};
for (const kind of ['Sonus', 'Somnus', 'Gravitas', 'Silentium', 'Vigilia']) for (let degree = 0; degree < 5; degree++) cues[`${kind.toLowerCase()}-${degree}`] = { name: 'trust', kind, degree };

function wav(samples) {
  const head = Buffer.alloc(44), body = Buffer.alloc(samples.length * 4);
  samples.forEach((x, i) => { const v = Math.round(Math.max(-1, Math.min(1, x)) * 32767); body.writeInt16LE(v, i * 4); body.writeInt16LE(v, i * 4 + 2); });
  head.write('RIFF', 0); head.writeUInt32LE(36 + body.length, 4); head.write('WAVEfmt ', 8);
  head.writeUInt32LE(16, 16); head.writeUInt16LE(1, 20); head.writeUInt16LE(2, 22); head.writeUInt32LE(RATE, 24);
  head.writeUInt32LE(RATE * 4, 28); head.writeUInt16LE(4, 32); head.writeUInt16LE(16, 34); head.write('data', 36); head.writeUInt32LE(body.length, 40);
  return Buffer.concat([head, body]);
}

(async () => {
  fs.mkdirSync(out, { recursive: true });
  const chrome = await launch();
  try {
    const page = await chrome.open('./');
    await page.until('window.StrataGame');
    const cast = await page.run(async () => {
      const canvas = document.createElement('canvas');
      canvas.width = canvas.height = 128;
      const ctx = canvas.getContext('2d', { willReadFrequently: true });
      ctx.imageSmoothingEnabled = false;
      let all = '';
      for (const { art } of RastreusPieces) {
        const img = new Image();
        img.src = art;
        await img.decode();
        ctx.fillStyle = '#fff';
        ctx.fillRect(0, 0, 128, 128);
        ctx.drawImage(img, 0, 0, 128, 128);
        const { data } = ctx.getImageData(0, 0, 128, 128);
        for (let i = 0; i < data.length; i += 4) {
          if (data[i] !== 0 && data[i] !== 255) throw new Error(art + ' is not one bit');
          all += data[i] ? '1' : '0';
        }
      }
      return all;
    });
    if (cast.length !== 80 * 128 * 128) throw new Error('eighty drawings, not ' + cast.length / 16384);
    fs.writeFileSync(`${out}/cast.bin`, Buffer.from(Array.from(cast, c => c === '1' ? 255 : 0)));
    for (const [name, cue] of Object.entries(cues)) {
      const samples = await page.run(async (cue, rate) => {
        const notes = StrataScore.sound(cue, StrataScore.score(Object.assign({}, StrataGame.view(), { mode: 'overworld', chimes: [] })));
        const ac = new OfflineAudioContext(1, Math.ceil(rate * (StrataScore.length(notes) + 0.5)), rate);
        const kit = StrataAudio.instrument(ac);
        kit.master.gain.value = 0.8;
        kit.play(notes, 0);
        return Array.from((await ac.startRendering()).getChannelData(0), x => Math.round(x * 1e5) / 1e5);
      }, cue, RATE);
      fs.writeFileSync(`${out}/${name}.wav`, wav(samples));
    }
  } finally { await chrome.close(); }

  const inputs = TURNS.flatMap(id => ['-i', path.join(root, 'web/views', id + '.png')]);
  const cut = TURNS.map((_, i) => `[${i}]format=gray,untile=1x48,select=gte(n\\,28),setpts=N/60/TB,scale=1024:1024:flags=neighbor[t${i}]`).join(';');
  // Ink and paper are the page's own
  const made = spawnSync('ffmpeg', ['-v', 'error', '-y', ...inputs, '-filter_complex',
    `${cut};${TURNS.map((_, i) => `[t${i}]`).join('')}concat=n=${TURNS.length},fps=60,format=rgb24,lutrgb=r='if(gt(val,127),252,22)':g='if(gt(val,127),252,22)':b='if(gt(val,127),250,19)'[out]`,
    '-map', '[out]', '-r', '60', '-c:v', 'png', `${out}/turns.mov`], { stdio: 'inherit' });
  if (made.status) throw new Error('ffmpeg');
})().catch(err => { console.error(err); process.exit(1); });
