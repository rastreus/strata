// Puts the cartridge's pictures into the photograph of the console.
// Run: node promo/strata-intro/playdate.cjs PHOTO WALK.pbm OUT_DIR
//
// The photograph is straight on, so its screen is a rectangle, and a pixel of the game covers two
// by two of the film's. What is on the photograph's screen is measured where it is bare, and its
// falloff, gloss and grain are laid over the game. console.png is the console with an empty screen,
// and screen.mov is what goes on it, 800x480.
const fs = require('node:fs');
const { execFileSync } = require('node:child_process');

const [photo, walk, out] = process.argv.slice(2);
const SIZE = 4096;
const SCREEN = { x: 1115, y: 1080, wide: 1653, high: 992 };
const PAPER = [252, 252, 250];
const STEP = SCREEN.wide / 800; // of the photograph to one of the film
const max = 256 * 1024 * 1024;
const seenThrough = execFileSync('ffmpeg', ['-v', 'error', '-i', photo, '-f', 'rawvideo', '-pix_fmt', 'rgba', '-'], { maxBuffer: max });
if (seenThrough.length !== SIZE * SIZE * 4) throw new Error('the photograph is not 4096 square');
// It is cut out: what is round the console is clear, and goes on white
const raw = Buffer.alloc(SIZE * SIZE * 3);
for (let i = 0; i < SIZE * SIZE; i++) {
  const a = seenThrough[i * 4 + 3] / 255;
  for (let c = 0; c < 3; c++) raw[i * 3 + c] = Math.round(seenThrough[i * 4 + c] * a + 255 * (1 - a));
}

// The mean of what a pixel of the film covers
function area(x0, y0, wide, high, clean) {
  const to = Buffer.alloc(wide * high * 3);
  for (let y = 0; y < high; y++) for (let x = 0; x < wide; x++) {
    const sum = [0, 0, 0];
    let all = 0;
    for (let v = Math.floor(y0 + y * STEP); v < y0 + (y + 1) * STEP; v++) for (let u = Math.floor(x0 + x * STEP); u < x0 + (x + 1) * STEP; u++) {
      const w = (Math.min(u + 1, x0 + (x + 1) * STEP) - Math.max(u, x0 + x * STEP)) * (Math.min(v + 1, y0 + (y + 1) * STEP) - Math.max(v, y0 + y * STEP));
      const inside = u >= 0 && v >= 0 && u < SIZE && v < SIZE;
      for (let c = 0; c < 3; c++) sum[c] += w * (inside ? (clean || raw)[(v * SIZE + u) * 3 + c] : 255);
      all += w;
    }
    for (let c = 0; c < 3; c++) to[(y * wide + x) * 3 + c] = Math.round(sum[c] / all);
  }
  return to;
}

// The bare screen as a surface, a + bx + cy + dxy + exx + fyy to a channel, away from the wordmark on it
const mark = { x0: 1540, x1: 2350, y0: 1310, y1: 1840 };
const terms = (u, v) => [1, u, v, u * v, u * u, v * v];
const at = (x, y) => terms((x - SCREEN.x) / SCREEN.wide, (y - SCREEN.y) / SCREEN.high);
const surface = [0, 1, 2].map(c => {
  const m = Array.from({ length: 6 }, () => Array(7).fill(0));
  for (let y = SCREEN.y + 12; y < SCREEN.y + SCREEN.high - 12; y += 7) for (let x = SCREEN.x + 12; x < SCREEN.x + SCREEN.wide - 12; x += 7) {
    if (x > mark.x0 && x < mark.x1 && y > mark.y0 && y < mark.y1) continue;
    const t = at(x, y), z = raw[(y * SIZE + x) * 3 + c];
    for (let i = 0; i < 6; i++) { for (let j = 0; j < 6; j++) m[i][j] += t[i] * t[j]; m[i][6] += t[i] * z; }
  }
  for (let i = 0; i < 6; i++) for (let k = 0; k < 6; k++) {
    if (k === i) continue;
    const by = m[k][i] / m[i][i];
    for (let j = i; j < 7; j++) m[k][j] -= by * m[i][j];
  }
  return m.map((row, i) => row[6] / row[i]);
});
const fit = (x, y, c) => at(x, y).reduce((sum, t, i) => sum + t * surface[c][i], 0);

// Under the wordmark, the surface, with the grain from beside it
const clean = Buffer.from(raw);
for (let y = mark.y0; y < mark.y1; y++) for (let x = mark.x0; x < mark.x1; x++) {
  const from = SCREEN.x + 30 + (x - mark.x0) % 390;
  for (let c = 0; c < 3; c++) clean[(y * SIZE + x) * 3 + c] = Math.max(0, Math.min(255, Math.round(fit(x, y, c) + raw[(y * SIZE + from) * 3 + c] - fit(from, y, c))));
}
const shade = area(SCREEN.x, SCREEN.y, 800, 480, clean);

// The console, on the film's paper: 1300 across, from left of the case to past the crank
const from = { x: SCREEN.x - 80 * STEP, y: SCREEN.y - 78 * STEP };
const body = area(from.x, from.y, 1300, 1080, clean);
for (let i = 0; i < body.length; i++) body[i] = Math.round(body[i] * PAPER[i % 3] / 255);
const png = (file, wide, high, data) => execFileSync('ffmpeg', ['-v', 'error', '-y', '-f', 'rawvideo', '-pix_fmt', 'rgb24', '-s', `${wide}x${high}`, '-i', '-', file], { input: data });
png(`${out}/console.png`, 1300, 1080, body);

const film = fs.readFileSync(walk), head = Buffer.from('P4\n400 240\n'), long = head.length + 12000;
const seen = [];
for (let n = 0; n * long < film.length; n++) {
  if (film.compare(head, 0, head.length, n * long, n * long + head.length)) throw new Error('not a picture: ' + n);
  const to = Buffer.alloc(800 * 480 * 3);
  for (let y = 0; y < 480; y++) for (let x = 0; x < 800; x++) {
    const ink = film[n * long + head.length + (y >> 1) * 50 + (x >> 4)] & 128 >> ((x >> 1) & 7);
    const i = (y * 800 + x) * 3;
    for (let c = 0; c < 3; c++) to[i + c] = ink ? 12 + Math.round(shade[i + c] * 0.09) : shade[i + c];
  }
  seen.push(to);
}
execFileSync('ffmpeg', ['-v', 'error', '-y', '-f', 'rawvideo', '-pix_fmt', 'rgb24', '-s', '800x480', '-r', '30', '-i', '-', '-c:v', 'png', `${out}/screen.mov`], { input: Buffer.concat(seen) });
console.log(seen.length, 'pictures on the console');
