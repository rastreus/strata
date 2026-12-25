#!/usr/bin/env node
/* Playdate launcher art for Strata, generated deterministically as pure 1-bit PNGs.
 *
 * Usage:
 *   node playdate/card.mjs <SourceDir>
 *
 * Adapts the rastreus.com share card (../rastreus.github.io/og-image.mjs) without its
 * domain line: one centred stack — "Strata" large, Mola Strata's medallion (asleep, eye
 * shut) below, and the four chime layers in 4x4 Bayer dither under all, with the four
 * right-edge chime bars in solid ink inside a 1-block paper halo. No other words.
 *
 * Writes into <SourceDir>/launcher/:
 *   card.png         350x155  (Playdate launcher card view)
 *   launchImage.png  400x240  (Playdate full-screen launch image, opaque)
 *   icon.png          32x32   (Playdate launcher list icon)
 *
 * The type path is Cormorant Garamond Medium (SIL Open Font License), copied verbatim
 * from ../rastreus.github.io/og-image.mjs so no font or browser is needed at build time.
 * Mola Strata's pixels are read from avatar.svg at the repo root.
 */
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { deflateSync } from "node:zlib";

const ROOT = resolve(fileURLToPath(new URL("..", import.meta.url)));

const BAYER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
const DENSITY = [2, 5, 8, 13]; // Sky, Grown Country, Stone Country, The Deep

// Cormorant Garamond Medium ("Strata"), SIL OFL.
const TITLE = "M154 -513Q154 -473 174 -444Q194 -415 226 -392Q258 -370 294 -348Q331 -326 366 -301Q400 -276 422 -242Q445 -209 445 -161Q445 -112 420 -73Q394 -34 348 -11Q301 12 236 12Q210 12 184 8Q157 3 133 -5Q109 -13 89 -25Q85 -28 82 -32Q80 -36 80 -44L70 -187Q69 -192 74 -192Q80 -193 81 -189Q90 -158 105 -126Q120 -94 141 -68Q162 -41 192 -24Q221 -7 260 -7Q287 -7 312 -17Q338 -27 354 -50Q370 -74 370 -116Q370 -164 349 -197Q328 -230 295 -254Q262 -278 225 -300Q190 -322 158 -346Q125 -370 105 -402Q85 -433 85 -478Q85 -532 114 -567Q142 -602 186 -619Q231 -636 278 -636Q309 -636 341 -630Q373 -624 399 -613Q408 -609 411 -604Q414 -600 414 -595L419 -470Q419 -467 414 -466Q409 -465 407 -469Q404 -486 394 -512Q384 -537 367 -562Q350 -586 324 -602Q297 -619 259 -619Q224 -619 201 -604Q178 -590 166 -566Q154 -543 154 -513ZM656 12Q632 12 609 4Q586 -3 572 -22Q557 -41 557 -73L557 -304Q557 -327 553 -339Q549 -351 538 -355Q527 -359 505 -359Q502 -359 502 -366Q502 -374 505 -374Q549 -375 576 -396Q604 -416 611 -452Q612 -455 619 -455Q626 -455 626 -452L626 -107Q626 -66 646 -47Q667 -28 703 -28Q728 -28 748 -37Q769 -46 782 -56Q786 -59 790 -54Q793 -50 789 -47Q752 -16 721 -2Q690 12 656 12ZM759 -337Q719 -346 682 -349Q645 -352 604 -352L604 -375Q644 -375 682 -378Q719 -381 762 -385Q765 -385 767 -378Q769 -371 769 -362Q769 -354 766 -345Q763 -336 759 -337ZM926 -271L920 -282Q958 -328 983 -352Q1008 -376 1026 -386Q1044 -395 1060 -395Q1081 -395 1102 -382Q1123 -369 1123 -349Q1123 -334 1113 -324Q1103 -313 1086 -313Q1070 -313 1060 -322Q1051 -331 1042 -340Q1032 -348 1016 -348Q1008 -348 998 -343Q988 -338 972 -322Q955 -305 926 -271ZM820 0Q817 0 817 -6Q817 -12 820 -12Q856 -12 868 -26Q879 -39 879 -81L879 -276Q879 -308 872 -323Q864 -338 846 -338Q836 -338 823 -334Q810 -331 793 -324Q789 -322 787 -328Q785 -333 788 -335L911 -394Q915 -395 917 -395Q926 -395 937 -373Q948 -351 948 -310L948 -81Q948 -53 956 -38Q963 -23 984 -18Q1004 -12 1043 -12Q1046 -12 1046 -6Q1046 0 1043 0Q1017 0 984 -1Q951 -2 914 -2Q887 -2 862 -1Q838 0 820 0ZM1417 6Q1413 8 1408 8Q1393 8 1380 -14Q1366 -37 1366 -79L1366 -262Q1366 -324 1350 -350Q1335 -377 1308 -377Q1283 -377 1268 -364Q1253 -350 1246 -332Q1240 -315 1237 -300Q1235 -281 1226 -268Q1216 -255 1194 -255Q1174 -255 1165 -265Q1156 -275 1156 -287Q1156 -308 1176 -327Q1195 -346 1225 -362Q1255 -378 1288 -387Q1320 -396 1346 -396Q1387 -396 1410 -370Q1434 -343 1434 -292L1434 -108Q1434 -75 1443 -59Q1452 -43 1472 -43Q1489 -43 1516 -54Q1520 -56 1522 -50Q1525 -45 1520 -43L1417 6ZM1233 7Q1193 7 1172 -13Q1152 -33 1152 -63Q1152 -87 1165 -104Q1178 -120 1202 -133Q1227 -146 1262 -159L1376 -201L1379 -188L1288 -151Q1273 -145 1260 -137Q1248 -129 1240 -118Q1232 -106 1232 -90Q1232 -66 1248 -50Q1264 -35 1287 -35Q1296 -35 1306 -38Q1316 -41 1330 -49L1389 -86L1391 -72L1318 -24Q1295 -7 1276 0Q1256 7 1233 7ZM1678 12Q1654 12 1631 4Q1608 -3 1594 -22Q1579 -41 1579 -73L1579 -304Q1579 -327 1575 -339Q1571 -351 1560 -355Q1549 -359 1527 -359Q1524 -359 1524 -366Q1524 -374 1527 -374Q1571 -375 1598 -396Q1626 -416 1633 -452Q1634 -455 1641 -455Q1648 -455 1648 -452L1648 -107Q1648 -66 1668 -47Q1689 -28 1725 -28Q1750 -28 1770 -37Q1791 -46 1804 -56Q1808 -59 1812 -54Q1815 -50 1811 -47Q1774 -16 1743 -2Q1712 12 1678 12ZM1781 -337Q1741 -346 1704 -349Q1667 -352 1626 -352L1626 -375Q1666 -375 1704 -378Q1741 -381 1784 -385Q1787 -385 1789 -378Q1791 -371 1791 -362Q1791 -354 1788 -345Q1785 -336 1781 -337ZM2115 6Q2111 8 2106 8Q2091 8 2078 -14Q2064 -37 2064 -79L2064 -262Q2064 -324 2048 -350Q2033 -377 2006 -377Q1981 -377 1966 -364Q1951 -350 1944 -332Q1938 -315 1935 -300Q1933 -281 1924 -268Q1914 -255 1892 -255Q1872 -255 1863 -265Q1854 -275 1854 -287Q1854 -308 1874 -327Q1893 -346 1923 -362Q1953 -378 1986 -387Q2018 -396 2044 -396Q2085 -396 2108 -370Q2132 -343 2132 -292L2132 -108Q2132 -75 2141 -59Q2150 -43 2170 -43Q2187 -43 2214 -54Q2218 -56 2220 -50Q2223 -45 2218 -43L2115 6ZM1931 7Q1891 7 1870 -13Q1850 -33 1850 -63Q1850 -87 1863 -104Q1876 -120 1900 -133Q1925 -146 1960 -159L2074 -201L2077 -188L1986 -151Q1971 -145 1958 -137Q1946 -129 1938 -118Q1930 -106 1930 -90Q1930 -66 1946 -50Q1962 -35 1985 -35Q1994 -35 2004 -38Q2014 -41 2028 -49L2087 -86L2089 -72L2016 -24Q1993 -7 1974 0Q1954 7 1931 7Z";

const smooth = (a, b, v) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};

/* ---------- Mola Strata (read from avatar.svg, eye shut as in og-image.mjs) ---------- */
function readMola() {
  const grid = Array.from({ length: 64 }, () => Array(64).fill(false));
  const svg = readFileSync(join(ROOT, "avatar.svg"), "utf8");
  for (const [, x, y, w, h] of svg
    .split('fill="#000000"')[1]
    .matchAll(/<rect x="(\d+)" y="(\d+)" width="(\d+)" height="(\d+)"/g)) {
    for (let j = 0; j < +h; j++) {
      for (let i = 0; i < +w; i++) grid[+y + j][+x + i] = true;
    }
  }
  const [x0, y0, x1, y1] = [16, 28, 23, 32];
  const cx = (x0 + x1) / 2;
  const cy = (y0 + y1) / 2;
  const rx = (x1 - x0 + 1) / 2;
  const ry = (y1 - y0 + 1) / 2;
  for (let x = x0; x <= x1; x++) {
    const half = ry * (1 - Math.abs((x - cx) / rx) ** 6) ** (1 / 6);
    const line = Math.round(cy + 0.32 * half);
    for (let y = Math.round(cy - half + 0.5); y <= Math.round(cy + half - 0.5); y++) {
      grid[y][x] = y === line;
    }
  }
  const cells = [];
  let minX = 64, maxX = -1, minY = 64, maxY = -1;
  for (let y = 0; y < 64; y++) {
    for (let x = 0; x < 64; x++) {
      if (grid[y][x]) {
        cells.push([x, y]);
        if (x < minX) minX = x;
        if (x > maxX) maxX = x;
        if (y < minY) minY = y;
        if (y > maxY) maxY = y;
      }
    }
  }
  return { grid, cells, midX: (minX + maxX + 1) / 2, midY: (minY + maxY + 1) / 2, minX, maxX, minY, maxY };
}

/* ---------- Pure-JS SVG path parser & supersampled 1-bit rasterizer ---------- */
function parsePath(d) {
  const tokens = d.match(/[MLQZ]|-?\d+(?:\.\d+)?/g);
  const contours = [];
  let cur = null;
  let i = 0;
  let cmd = "";
  let x = 0, y = 0;
  while (i < tokens.length) {
    const tok = tokens[i];
    if (tok === "M" || tok === "L" || tok === "Q" || tok === "Z") {
      cmd = tok;
      i++;
      if (cmd === "Z") {
        if (cur && cur.length > 0) {
          contours.push(cur);
          cur = null;
        }
        continue;
      }
    }
    if (cmd === "M") {
      x = Number(tokens[i++]);
      y = Number(tokens[i++]);
      if (cur && cur.length > 0) contours.push(cur);
      cur = [[x, y]];
      cmd = "L";
    } else if (cmd === "L") {
      x = Number(tokens[i++]);
      y = Number(tokens[i++]);
      cur.push([x, y]);
    } else if (cmd === "Q") {
      const cx = Number(tokens[i++]);
      const cy = Number(tokens[i++]);
      const nx = Number(tokens[i++]);
      const ny = Number(tokens[i++]);
      const steps = 10;
      for (let s = 1; s <= steps; s++) {
        const t = s / steps;
        const u = 1 - t;
        cur.push([
          u * u * x + 2 * u * t * cx + t * t * nx,
          u * u * y + 2 * u * t * cy + t * t * ny,
        ]);
      }
      x = nx;
      y = ny;
    } else {
      throw new Error(`Unexpected path token: ${tok}`);
    }
  }
  if (cur && cur.length > 0) contours.push(cur);
  return contours;
}

function drawPath1Bit(buf, w, h, d, targetWidth, bottomY, threshold = 0.40) {
  const contours = parsePath(d);
  let left = Infinity, right = -Infinity, top = Infinity, bot = -Infinity;
  for (const c of contours) {
    for (const [px, py] of c) {
      if (px < left) left = px;
      if (px > right) right = px;
      if (py < top) top = py;
      if (py > bot) bot = py;
    }
  }
  const scale = targetWidth / (right - left);
  const ox = w / 2 - ((left + right) / 2) * scale;
  const oy = bottomY - bot * scale;

  const edges = [];
  for (const c of contours) {
    const n = c.length;
    for (let i = 0; i < n; i++) {
      const p0 = c[i];
      const p1 = c[(i + 1) % n];
      const x0 = p0[0] * scale + ox;
      const y0 = p0[1] * scale + oy;
      const x1 = p1[0] * scale + ox;
      const y1 = p1[1] * scale + oy;
      if (y0 === y1) continue;
      if (y0 < y1) edges.push([x0, y0, x1, y1, 1]);
      else edges.push([x1, y1, x0, y0, -1]);
    }
  }

  const S = 8; // 8x8 subpixels
  const yStart = Math.max(0, Math.floor(top * scale + oy) - 1);
  const yEnd = Math.min(h - 1, Math.ceil(bot * scale + oy) + 1);
  const xStart = Math.max(0, Math.floor(left * scale + ox) - 1);
  const xEnd = Math.min(w - 1, Math.ceil(right * scale + ox) + 1);

  const counts = new Uint8Array((xEnd - xStart + 1) * (yEnd - yStart + 1));
  const rowW = xEnd - xStart + 1;

  for (let py = yStart; py <= yEnd; py++) {
    for (let sy = 0; sy < S; sy++) {
      const scanY = py + (sy + 0.5) / S;
      const hits = [];
      for (let i = 0; i < edges.length; i++) {
        const e = edges[i];
        if (scanY >= e[1] && scanY < e[3]) {
          const ix = e[0] + ((scanY - e[1]) / (e[3] - e[1])) * (e[2] - e[0]);
          hits.push([ix, e[4]]);
        }
      }
      if (hits.length === 0) continue;
      hits.sort((a, b) => a[0] - b[0]);
      let wind = 0;
      let prevX = 0;
      for (let i = 0; i < hits.length; i++) {
        const hx = hits[i][0];
        if (wind !== 0 && hx > prevX) {
          const c0 = Math.max(xStart, Math.floor(prevX));
          const c1 = Math.min(xEnd, Math.floor(hx));
          for (let px = c0; px <= c1; px++) {
            const sx0 = Math.max(prevX, px);
            const sx1 = Math.min(hx, px + 1);
            const lo = Math.max(0, Math.min(S, Math.round((sx0 - px) * S)));
            const hi = Math.max(0, Math.min(S, Math.round((sx1 - px) * S)));
            if (hi > lo) {
              counts[(py - yStart) * rowW + (px - xStart)] += hi - lo;
            }
          }
        }
        wind += hits[i][1];
        prevX = hx;
      }
    }
  }

  const minCov = threshold * S * S;
  for (let py = yStart; py <= yEnd; py++) {
    for (let px = xStart; px <= xEnd; px++) {
      if (counts[(py - yStart) * rowW + (px - xStart)] >= minCov) {
        buf[py * w + px] = 0;
      }
    }
  }
}

/* ---------- Pure 1-bit grayscale PNG writer (0 or 255 only, no alpha) ---------- */
function crc32(data) {
  let c = 0xffffffff;
  for (let i = 0; i < data.length; i++) {
    c ^= data[i];
    for (let b = 0; b < 8; b++) c = (c >>> 1) ^ (c & 1 ? 0xedb88320 : 0);
  }
  return (c ^ 0xffffffff) >>> 0;
}

function pngChunk(tag, data) {
  const head = Buffer.alloc(8);
  head.writeUInt32BE(data.length, 0);
  head.write(tag, 4, "ascii");
  const body = Buffer.concat([head.subarray(4), data]);
  const tail = Buffer.alloc(4);
  tail.writeUInt32BE(crc32(body), 0);
  return Buffer.concat([head, data, tail]);
}

function writeGrayPng(filePath, w, h, buf) {
  assert.equal(buf.length, w * h);
  for (let i = 0; i < buf.length; i++) {
    assert.ok(buf[i] === 0 || buf[i] === 255, `Non-1-bit pixel value ${buf[i]} at ${i}`);
  }
  const raw = Buffer.alloc((w + 1) * h);
  for (let y = 0; y < h; y++) {
    raw[y * (w + 1)] = 0;
    buf.copy(raw, y * (w + 1) + 1, y * w, (y + 1) * w);
  }
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(w, 0);
  ihdr.writeUInt32BE(h, 4);
  ihdr[8] = 8; // 8-bit grayscale with strictly 0 or 255 values
  ihdr[9] = 0; // grayscale, no alpha
  ihdr[10] = 0;
  ihdr[11] = 0;
  ihdr[12] = 0;
  const png = Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    pngChunk("IHDR", ihdr),
    pngChunk("IDAT", deflateSync(raw, { level: 9 })),
    pngChunk("IEND", Buffer.alloc(0)),
  ]);
  writeFileSync(filePath, png);
  return png.length;
}

/* ---------- Card layout renderer ---------- */
function renderCard({ w, h, block, edges, chimes, layerOf, mola, molaLayout, titleW, titleBottom, threshold }) {
  assert.equal(w % block, 0);
  assert.equal(h % block, 0);
  const cols = w / block;
  const rows = h / block;
  const buf = Buffer.alloc(w * h, 255);

  const onChime = (c, r, grow) =>
    chimes.some(([x, y, n]) => r >= y - grow && r <= y + grow && c >= x - grow && c < x + n + grow);

  const fillBlock = (c, r) => {
    for (let dy = 0; dy < block; dy++) {
      const row = (r * block + dy) * w + c * block;
      buf.fill(0, row, row + block);
    }
  };

  for (let r = 0; r < rows; r++) {
    for (let c = 0; c < cols; c++) {
      if (onChime(c, r, 0)) {
        fillBlock(c, r);
        continue;
      }
      if (onChime(c, r, 1)) continue;
      const x = (c + 0.5) * block;
      const y = (r + 0.5) * block;
      const near = Math.hypot(
        Math.max(0, Math.abs(x - molaLayout.cx) - block / 2),
        Math.max(0, Math.abs(y - molaLayout.cy) - block / 2)
      );
      if (near < molaLayout.r + molaLayout.halo) continue;
      const layer = layerOf(r, rows);
      const level = DENSITY[layer] * smooth(edges[layer][0], edges[layer][1], Math.abs(x - w / 2));
      if (BAYER[(r % 4) * 4 + (c % 4)] + 0.5 < level) fillBlock(c, r);
    }
  }

  // Mola Strata medallion: white disc, 1px black ring, Mola asleep centred inside.
  const { cx, cy, r: mr, px } = molaLayout;
  for (let y = Math.max(0, Math.floor(cy - mr - 1)); y <= Math.min(h - 1, Math.ceil(cy + mr + 1)); y++) {
    for (let x = Math.max(0, Math.floor(cx - mr - 1)); x <= Math.min(w - 1, Math.ceil(cx + mr + 1)); x++) {
      const dist = Math.hypot(x + 0.5 - cx, y + 0.5 - cy);
      if (dist <= mr) buf[y * w + x] = 255;
      if (dist > mr - 1.0 && dist <= mr + 0.1) buf[y * w + x] = 0;
    }
  }
  const mx0 = Math.round(cx - mola.midX * px);
  const my0 = Math.round(cy - mola.midY * px);
  for (const [gx, gy] of mola.cells) {
    for (let dy = 0; dy < px; dy++) {
      const py = my0 + gy * px + dy;
      if (py < 0 || py >= h) continue;
      for (let dx = 0; dx < px; dx++) {
        const pxx = mx0 + gx * px + dx;
        if (pxx < 0 || pxx >= w) continue;
        buf[py * w + pxx] = 0;
      }
    }
  }

  // Centred title.
  drawPath1Bit(buf, w, h, TITLE, titleW, titleBottom, threshold);

  return buf;
}

function renderIcon(mola) {
  const w = 32;
  const h = 32;
  const buf = Buffer.alloc(w * h, 255);
  const cx = 16;
  const cy = 16;
  const r = 15;
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const dist = Math.hypot(x + 0.5 - cx, y + 0.5 - cy);
      if (dist > r - 1.0 && dist <= r + 0.1) buf[y * w + x] = 0;
    }
  }
  // 2x2 ink-majority downsample of Mola's 64x64 shut-eye grid into 32x32, centred on drawn bbox.
  const shiftX = Math.round(16 - mola.midX / 2);
  const shiftY = Math.round(16 - mola.midY / 2);
  for (let y = 0; y < 32; y++) {
    for (let x = 0; x < 32; x++) {
      let ink = 0;
      for (let dy = 0; dy < 2; dy++) {
        for (let dx = 0; dx < 2; dx++) {
          if (mola.grid[y * 2 + dy][x * 2 + dx]) ink++;
        }
      }
      if (ink >= 2) {
        const dx = x + shiftX;
        const dy = y + shiftY;
        if (dx >= 0 && dx < w && dy >= 0 && dy < h && Math.hypot(dx + 0.5 - cx, dy + 0.5 - cy) <= r - 1.0) {
          buf[dy * w + dx] = 0;
        }
      }
    }
  }
  return buf;
}

export function generateLauncher(sourceDir) {
  const outDir = join(sourceDir, "launcher");
  mkdirSync(outDir, { recursive: true });
  const mola = readMola();

  // 350x155 launcher card (Playdate "cards" view)
  const card = renderCard({
    w: 350,
    h: 155,
    block: 5,
    edges: [[88, 175], [82, 160], [36, 130], [-1, 0]],
    chimes: [[67, 3, 3], [64, 11, 6], [61, 19, 9], [53, 26, 17]],
    layerOf: (r, rows) => Math.min(3, Math.floor((r * 4) / rows)),
    mola,
    molaLayout: { cx: 175, cy: 106, r: 34, px: 1, halo: 4 },
    titleW: 148,
    titleBottom: 62,
    threshold: 0.36,
  });

  // 400x240 launchImage (opaque full-screen shown while loading)
  const launch = renderCard({
    w: 400,
    h: 240,
    block: 5,
    edges: [[100, 206], [93, 187], [30, 160], [-1, 0]],
    chimes: [[77, 5, 3], [74, 17, 6], [70, 29, 10], [57, 41, 23]],
    layerOf: (r, rows) => Math.min(3, Math.floor((r * 4) / rows)),
    mola,
    molaLayout: { cx: 200, cy: 156, r: 56, px: 2, halo: 5 },
    titleW: 176,
    titleBottom: 84,
    threshold: 0.38,
  });

  // 32x32 list-view icon (Mola asleep in circular medallion, no text)
  const icon = renderIcon(mola);

  const sizes = {
    card: writeGrayPng(join(outDir, "card.png"), 350, 155, card),
    launchImage: writeGrayPng(join(outDir, "launchImage.png"), 400, 240, launch),
    icon: writeGrayPng(join(outDir, "icon.png"), 32, 32, icon),
  };
  return { outDir, sizes };
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const target = process.argv[2];
  if (!target) {
    console.error("usage: node playdate/card.mjs <SourceDir>");
    process.exit(2);
  }
  const { outDir, sizes } = generateLauncher(resolve(target));
  console.log(
    `wrote ${outDir}: card.png (${sizes.card} B), launchImage.png (${sizes.launchImage} B), icon.png (${sizes.icon} B)`
  );
}
