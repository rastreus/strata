// What the play shell draws with, and the country's tables have not: its font and the portraits.
//
//   node blood/play/art.mjs OUT_DIR SDK_DIR|--faces-only
//
// The font is the SDK's Roobert 10 Bold, with the glyphs the game's text needs and it does not
// have drawn into the free cells at the end of its table. The SDK's own files stay out of the
// repository, so this is done at each build.
//
// faces.bin is "FACE", how many there are, the FNV-1a of each slug, and then for each the ink and
// the outline at 128 square and both again at 64: the first view of web/views, one bit to a pixel.
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { deflateSync, inflateSync } from "node:zlib";

const [out, sdk] = process.argv.slice(2);
assert.ok(out && sdk, "usage: node blood/play/art.mjs OUT_DIR SDK_DIR|--faces-only");
const root = new URL("../../", import.meta.url).pathname;
mkdirSync(out, { recursive: true });

// ---------- PNG ----------

function decode(file) {
  const png = readFileSync(file);
  const data = [];
  let head;
  for (let at = 8; at < png.length;) {
    const long = png.readUInt32BE(at), kind = png.toString("latin1", at + 4, at + 8);
    const body = png.subarray(at + 8, at + 8 + long);
    if (kind === "IHDR") head = { wide: body.readUInt32BE(0), high: body.readUInt32BE(4), depth: body[8], colour: body[9] };
    if (kind === "IDAT") data.push(body);
    at += 12 + long;
  }
  const { wide, high, depth, colour } = head;
  assert.ok((depth === 1 && colour === 0) || (depth === 8 && colour === 6), `${file}: ${depth} bits of colour ${colour}`);
  const raw = inflateSync(Buffer.concat(data)), row = depth === 1 ? Math.ceil(wide / 8) : wide * 4, back = depth === 1 ? 1 : 4;
  const bits = Buffer.alloc(row * high);
  for (let y = 0; y < high; y++) for (let x = 0; x < row; x++) {
    const a = x >= back ? bits[y * row + x - back] : 0, b = y ? bits[(y - 1) * row + x] : 0;
    const c = x >= back && y ? bits[(y - 1) * row + x - back] : 0, p = a + b - c;
    const near = [a, b, c].reduce((m, v) => Math.abs(p - v) < Math.abs(p - m) ? v : m, a);
    bits[y * row + x] = raw[y * (row + 1) + 1 + x] + [0, a, b, (a + b) >> 1, near][raw[y * (row + 1)]];
  }
  return { wide, high, bits };
}

const crcs = Uint32Array.from({ length: 256 }, (_, n) => { for (let k = 0; k < 8; k++) n = n & 1 ? 0xedb88320 ^ (n >>> 1) : n >>> 1; return n; });
function encode({ wide, high, bits }) {
  const chunk = (kind, body) => {
    const all = Buffer.concat([Buffer.alloc(4), Buffer.from(kind, "latin1"), body, Buffer.alloc(4)]);
    all.writeUInt32BE(body.length, 0);
    let c = 0xffffffff;
    for (const b of all.subarray(4, -4)) c = crcs[(c ^ b) & 255] ^ (c >>> 8);
    all.writeUInt32BE((c ^ 0xffffffff) >>> 0, all.length - 4);
    return all;
  };
  const head = Buffer.alloc(13);
  head.writeUInt32BE(wide, 0);
  head.writeUInt32BE(high, 4);
  head.set([8, 6], 8);
  const raw = Buffer.alloc(high * (wide * 4 + 1));
  for (let y = 0; y < high; y++) bits.copy(raw, y * (wide * 4 + 1) + 1, y * wide * 4, (y + 1) * wide * 4);
  return Buffer.concat([Buffer.from("\x89PNG\r\n\x1a\n", "latin1"), chunk("IHDR", head), chunk("IDAT", deflateSync(raw)), chunk("IEND", Buffer.alloc(0))]);
}

// ---------- The font ----------

const DRAWN = {
  "×": [7, "", "", "", "", "", "##...##", ".##.##.", "..###..", ".##.##.", "##...##"],
  "·": [3, "", "", "", "", "", "", "##.", "##."],
  "→": [12, "", "", "", "", "......#.....", "......##....", "##########..", "##########..", "......##....", "......#....."],
  "▲": [9, "", "", "", "", "....#....", "...###...", "..#####..", ".#######.", "#########"],
  "▼": [9, "", "", "", "", "#########", ".#######.", "..#####..", "...###...", "....#...."],
};
if (sdk !== "--faces-only") {
  const [CW, CH] = [12, 14], from = join(sdk, "Resources/Fonts/Roobert");
  const lines = readFileSync(join(from, "Roobert-10-Bold.fnt"), "utf8").split("\n");
  const table = decode(join(from, "Roobert-10-Bold-table-12-14.png"));
  // `name=value` lines, then a line to a glyph, then the pairs that sit closer.
  const glyph = /^(space|\S+)\s+\d+\s*$/u;
  const cells = lines.filter(l => glyph.test(l) && ([...l.split(/\s+/)[0]].length === 1 || /^space|\ufe0f/u.test(l)));
  const last = lines.lastIndexOf(cells.at(-1));
  const across = table.wide / CW;
  let at = cells.length;
  assert.ok(at + Object.keys(DRAWN).length <= across * table.high / CH, "the font's table is full");
  const added = [];
  for (const [char, [wide, ...rows]] of Object.entries(DRAWN)) {
    assert.ok(!cells.some(l => l.startsWith(char + "\t")), `the font has ${char} already`);
    const x0 = at % across * CW, y0 = Math.floor(at / across) * CH;
    for (let y = 0; y < CH; y++) for (let x = 0; x < CW; x++) {
      const i = ((y0 + y) * table.wide + x0 + x) * 4;
      assert.equal(table.bits[i + 3], 0, `cell ${at} of the font is not free`);
      if ((rows[y] || "")[x] === "#") table.bits.set([0, 0, 0, 255], i);
    }
    added.push(`${char}\t\t${wide}`);
    at++;
  }
  lines.splice(last + 1, 0, ...added);
  writeFileSync(join(out, "Strata-10.fnt"), lines.join("\n"));
  writeFileSync(join(out, "Strata-10-table-12-14.png"), encode(table));
  console.log(JSON.stringify({ font: "Strata-10", glyphs: at, drawn: Object.keys(DRAWN).join("") }));
}

// ---------- The portraits ----------

function run(file, need) {
  const module = { exports: {} };
  new Function("module", "require", readFileSync(join(root, file), "utf8"))(module, () => need);
  return module.exports;
}
const Country = run("web/strata-country.js", run("web/strata-lens.js"));
const fnv = s => [...Buffer.from(s)].reduce((h, b) => Math.imul(h ^ b, 16777619) >>> 0, 2166136261);

/// Cells of 0 for nothing, 1 for paper and 2 for ink, at another size.
function sized(cells, n, to) {
  if (n === to) return cells;
  const k = n / to;
  return Uint8Array.from({ length: to * to }, (_, i) => {
    const x = i % to, y = (i / to) | 0;
    if (k < 1) return cells[Math.floor(y * k) * n + Math.floor(x * k)];
    const seen = [0, 0, 0];
    for (let v = 0; v < k; v++) for (let u = 0; u < k; u++) seen[cells[(y * k + v) * n + x * k + u]]++;
    // Ink holds a line together where it is as much as the paper.
    return seen[0] * 2 > k * k ? 0 : seen[2] >= seen[1] ? 2 : 1;
  });
}
function bitmap(cells, on) {
  const bits = Buffer.alloc(cells.length / 8);
  cells.forEach((c, i) => { if (on(c)) bits[i >> 3] |= 128 >> (i & 7); });
  return bits;
}
const slugs = readdirSync(join(root, "web/views")).filter(f => f.endsWith(".png")).map(f => f.slice(0, -4)).sort();
assert.equal(slugs.length, 80);
const head = Buffer.alloc(8 + slugs.length * 4);
head.write("FACE", 0, "latin1");
head.writeUInt32LE(slugs.length, 4);
slugs.forEach((s, i) => head.writeUInt32LE(fnv(s), 8 + i * 4));
assert.equal(new Set(slugs.map(fnv)).size, slugs.length);
const faces = slugs.map(slug => {
  const { wide: n, bits } = decode(join(root, "web/views", slug + ".png"));
  const rgba = new Uint8Array(n * n * 4);
  for (let i = 0; i < n * n; i++) rgba[i * 4] = bits[i >> 3] >> (7 - (i & 7)) & 1 ? 255 : 0;
  const { cells } = Country.cutOut(rgba, n);
  return Buffer.concat([128, 64].flatMap(to => {
    const c = sized(cells, n, to);
    return [bitmap(c, v => v !== 2), bitmap(c, v => v !== 0)];
  }));
});
const all = Buffer.concat([head, ...faces]);
assert.equal(all.length, head.length + 80 * 5120);
writeFileSync(join(out, "faces.bin"), all);
console.log(JSON.stringify({ faces: slugs.length, bytes: all.length }));
