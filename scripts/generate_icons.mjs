#!/usr/bin/env node
import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';

const ROOT = path.resolve(path.dirname(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1')), '..');
const BRAND = path.join(ROOT, 'assets', 'branding');
const OUT = path.join(BRAND, 'generated');

function clamp01(v) {
  return v < 0 ? 0 : v > 1 ? 1 : v;
}

function lerp(a, b, t) {
  return a + (b - a) * t;
}

function smoothstep(edge0, edge1, x) {
  const t = clamp01((x - edge0) / (edge1 - edge0));
  return t * t * (3 - 2 * t);
}

function sdRoundRect(px, py, cx, cy, hw, hh, r) {
  const qx = Math.abs(px - cx) - (hw - r);
  const qy = Math.abs(py - cy) - (hh - r);
  return Math.hypot(Math.max(qx, 0), Math.max(qy, 0)) + Math.min(Math.max(qx, qy), 0) - r;
}

function blendOver(dst, sr, sg, sb, sa) {
  const a = clamp01(sa);
  const da = dst[3];
  const outA = a + da * (1 - a);
  if (outA <= 0) return;
  dst[0] = (sr * a + dst[0] * da * (1 - a)) / outA;
  dst[1] = (sg * a + dst[1] * da * (1 - a)) / outA;
  dst[2] = (sb * a + dst[2] * da * (1 - a)) / outA;
  dst[3] = outA;
}

function shadeOrielSample(gx, gy, size, aa) {
  const px = [0, 0, 0, 0];
  const dx = gx - 512;
  const dy = gy - 512;
  const dist = Math.hypot(dx, dy);
  const angle = Math.atan2(dy, dx);

  const frameD = sdRoundRect(gx, gy, 512, 512, 448, 448, 216);
  const frameA = 1 - smoothstep(-aa, aa, frameD);
  if (frameA <= 0) return px;

  const topLight = clamp01(1 - Math.hypot((gx - 512) / 680, (gy - 190) / 860));
  const microBrush = size >= 64 ? (Math.sin(dist * 1.15) * 0.5 + 0.5) * 2.2 : 0;
  let br = lerp(7, 36, Math.pow(topLight, 1.35)) + microBrush;
  let bg = lerp(9, 41, Math.pow(topLight, 1.35)) + microBrush;
  let bb = lerp(12, 52, Math.pow(topLight, 1.35)) + microBrush;

  const edgeVignette = smoothstep(-70, 0, frameD);
  br = lerp(br, br * 0.62, edgeVignette);
  bg = lerp(bg, bg * 0.62, edgeVignette);
  bb = lerp(bb, bb * 0.65, edgeVignette);
  blendOver(px, br, bg, bb, frameA);

  const rimBand = 1 - smoothstep(0, 2.2 + aa * 0.65, Math.abs(frameD + 1.8));
  const rimLight = lerp(0.05, 0.34, clamp01(1 - (gy - 64) / 640));
  blendOver(px, 245, 248, 255, rimBand * rimLight * frameA);

  if (size >= 64) {
    const outerGroove = 1 - smoothstep(0, 1.6 + aa * 0.4, Math.abs(dist - 392));
    const grooveSpec = 0.045 + 0.11 * Math.pow(clamp01(Math.cos(angle + Math.PI * 0.65)), 2);
    blendOver(px, 232, 238, 248, outerGroove * grooveSpec * frameA);

    const innerGroove = 1 - smoothstep(0, 2.0 + aa * 0.5, Math.abs(dist - 356));
    blendOver(px, 240, 244, 252, innerGroove * (grooveSpec * 1.15) * frameA);

    const bezelRecess = 1 - smoothstep(0, 6 + aa * 0.5, Math.abs(dist - 324));
    blendOver(px, 0, 0, 0, bezelRecess * 0.52 * frameA);
  }

  const cavityA = 1 - smoothstep(-aa, aa, dist - 208);
  if (cavityA > 0) {
    const glassLight = clamp01(1 - Math.hypot((gx - 432) / 280, (gy - 420) / 280));
    const gr = lerp(5, 30, Math.pow(glassLight, 1.6));
    const gg = lerp(7, 46, Math.pow(glassLight, 1.5));
    const gb = lerp(11, 78, Math.pow(glassLight, 1.4));
    blendOver(px, gr, gg, gb, cavityA * frameA);

    if (size >= 48) {
      const arcAngle = angle >= -2.55 && angle <= -1.18;
      const arcDist = Math.abs(dist - 174);
      if (arcAngle && arcDist < 4.5 + aa) {
        const taper = 1 - Math.abs((angle + 1.865) / 0.685);
        const arcA = (1 - smoothstep(1.2, 4.0 + aa, arcDist)) * clamp01(taper * 2.2) * 0.34;
        blendOver(px, 124, 180, 255, arcA * cavityA * frameA);
      }
    }

    const innerGlow = (1 - smoothstep(0, 22, Math.abs(dist - 196))) * 0.24;
    blendOver(px, 59, 130, 246, innerGlow * cavityA * frameA);
  }

  const slitD = sdRoundRect(gx, gy, 770, 512, 144, 58, 0);
  const ringBaseD = Math.abs(dist - 246) - 54;
  const ringD = Math.max(ringBaseD, -slitD);

  const shadowDist = Math.hypot(dx, dy - 12);
  const shadowRingD = Math.max(Math.abs(shadowDist - 246) - 57, -sdRoundRect(gx, gy - 12, 770, 512, 144, 60, 0));
  const shadowA = (1 - smoothstep(-10, 28, shadowRingD)) * 0.50;
  blendOver(px, 0, 0, 0, shadowA * frameA);

  const ringA = 1 - smoothstep(-aa, aa, ringD);
  if (ringA > 0) {
    const radialT = clamp01((dist - 192) / 108);
    const bevel = Math.sin(radialT * Math.PI);
    const dirY = clamp01(1 - (gy - 210) / 600);
    const dirX = clamp01(1 - (gx - 240) / 620);
    const spec = Math.pow(clamp01(dirY * 0.78 + dirX * 0.22), 1.05);
    const lum = lerp(164, 255, spec) + bevel * 10 - (1 - bevel) * 14;
    const rr = clamp01((lum - 2) / 255) * 255;
    const rg = clamp01((lum + 1) / 255) * 255;
    const rb = clamp01((lum + 10) / 255) * 255;
    blendOver(px, rr, rg, rb, ringA * frameA);

    if (size >= 48) {
      const outerHighlight = (1 - smoothstep(0, 2.6 + aa, Math.abs(dist - 298))) * clamp01(1 - (gy - 210) / 560);
      blendOver(px, 255, 255, 255, outerHighlight * 0.52 * ringA * frameA);
      const innerShadow = (1 - smoothstep(0, 2.8 + aa, Math.abs(dist - 194))) * 0.34;
      blendOver(px, 12, 18, 28, innerShadow * ringA * frameA);
    }
  }

  const barD = sdRoundRect(gx, gy, 733, 512, 83, 26, 26);
  const barGlowA = (1 - smoothstep(0, 26, barD)) * 0.24 * smoothstep(-aa, aa, ringD);
  if (barGlowA > 0) {
    blendOver(px, 59, 130, 246, barGlowA * frameA);
  }
  const barA = 1 - smoothstep(-aa, aa, barD);
  if (barA > 0) {
    const bt = clamp01((gy - 486) / 52);
    const cr = lerp(124, 29, bt);
    const cg = lerp(180, 78, bt);
    const cb = lerp(255, 216, bt);
    blendOver(px, cr, cg, cb, barA * frameA);

    const barSpecD = sdRoundRect(gx, gy, 733, 495, 76, 6.5, 6.5);
    const barSpecA = (1 - smoothstep(-aa, aa, barSpecD)) * 0.36;
    blendOver(px, 255, 255, 255, barSpecA * barA * frameA);
  }

  if (size >= 96) {
    const dotD = Math.hypot(gx - 512, gy - 142) - 5.5;
    const dotA = (1 - smoothstep(-aa, aa, dotD)) * 0.28;
    blendOver(px, 240, 244, 252, dotA * frameA);
  }

  return px;
}

function renderOriel(size) {
  const rgba = Buffer.alloc(size * size * 4);
  const samples = size <= 64 ? 4 : size <= 256 ? 3 : 2;
  const aa = (1024 / size) * 0.55;
  const inv = 1 / (samples * samples);

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      let r = 0, g = 0, b = 0, a = 0;
      for (let sy = 0; sy < samples; sy++) {
        for (let sx = 0; sx < samples; sx++) {
          const gx = ((x + (sx + 0.5) / samples) / size) * 1024;
          const gy = ((y + (sy + 0.5) / samples) / size) * 1024;
          const p = shadeOrielSample(gx, gy, size, aa);
          r += p[0] * p[3];
          g += p[1] * p[3];
          b += p[2] * p[3];
          a += p[3];
        }
      }
      const idx = (y * size + x) * 4;
      if (a > 0) {
        rgba[idx] = Math.round(clamp01(r / a / 255) * 255);
        rgba[idx + 1] = Math.round(clamp01(g / a / 255) * 255);
        rgba[idx + 2] = Math.round(clamp01(b / a / 255) * 255);
        rgba[idx + 3] = Math.round(clamp01(a * inv) * 255);
      }
    }
  }
  return rgba;
}

function crc32(buf) {
  let crc = 0xffffffff;
  for (let i = 0; i < buf.length; i++) {
    crc ^= buf[i];
    for (let j = 0; j < 8; j++) {
      crc = (crc >>> 1) ^ (crc & 1 ? 0xedb88320 : 0);
    }
  }
  return (crc ^ 0xffffffff) >>> 0;
}

function pngChunk(type, data) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length, 0);
  const t = Buffer.from(type, 'ascii');
  const crcBuf = Buffer.alloc(4);
  crcBuf.writeUInt32BE(crc32(Buffer.concat([t, data])), 0);
  return Buffer.concat([len, t, data, crcBuf]);
}

function encodePng(width, height, rgba) {
  const raw = Buffer.alloc((width * 4 + 1) * height);
  for (let y = 0; y < height; y++) {
    raw[y * (width * 4 + 1)] = 0;
    rgba.copy(raw, y * (width * 4 + 1) + 1, y * width * 4, (y + 1) * width * 4);
  }
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(width, 0);
  ihdr.writeUInt32BE(height, 4);
  ihdr[8] = 8;
  ihdr[9] = 6;
  ihdr[10] = 0;
  ihdr[11] = 0;
  ihdr[12] = 0;
  const sig = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]);
  return Buffer.concat([sig, pngChunk('IHDR', ihdr), pngChunk('IDAT', zlib.deflateSync(raw, { level: 9 })), pngChunk('IEND', Buffer.alloc(0))]);
}

function encodeIco(entries) {
  const header = Buffer.alloc(6);
  header.writeUInt16LE(0, 0);
  header.writeUInt16LE(1, 2);
  header.writeUInt16LE(entries.length, 4);
  let offset = 6 + entries.length * 16;
  const dir = [];
  const bodies = [];
  for (const { size, png } of entries) {
    const e = Buffer.alloc(16);
    e[0] = size >= 256 ? 0 : size;
    e[1] = size >= 256 ? 0 : size;
    e.writeUInt16LE(1, 4);
    e.writeUInt16LE(32, 6);
    e.writeUInt32LE(png.length, 8);
    e.writeUInt32LE(offset, 12);
    dir.push(e);
    bodies.push(png);
    offset += png.length;
  }
  return Buffer.concat([header, ...dir, ...bodies]);
}

function encodeIcns(entries) {
  const chunks = [];
  for (const { osType, png } of entries) {
    const hdr = Buffer.alloc(8);
    hdr.write(osType, 0, 4, 'ascii');
    hdr.writeUInt32BE(8 + png.length, 4);
    chunks.push(hdr, png);
  }
  const body = Buffer.concat(chunks);
  const top = Buffer.alloc(8);
  top.write('icns', 0, 4, 'ascii');
  top.writeUInt32BE(8 + body.length, 4);
  return Buffer.concat([top, body]);
}

function mkdirp(dir) {
  fs.mkdirSync(dir, { recursive: true });
}

const winSizes = [16, 24, 32, 48, 64, 128, 256];
const linuxSizes = [16, 24, 32, 48, 64, 128, 256, 512];
const allSizes = [...new Set([...winSizes, ...linuxSizes, 1024])].sort((a, b) => a - b);

const pngBySize = new Map();
mkdirp(path.join(OUT, 'png'));
for (const size of allSizes) {
  const png = encodePng(size, size, renderOriel(size));
  pngBySize.set(size, png);
  fs.writeFileSync(path.join(OUT, 'png', `oriel-${size}.png`), png);
}

mkdirp(path.join(OUT, 'windows'));
fs.writeFileSync(
  path.join(OUT, 'windows', 'oriel.ico'),
  encodeIco(winSizes.map((size) => ({ size, png: pngBySize.get(size) })))
);

mkdirp(path.join(OUT, 'macos'));
fs.writeFileSync(
  path.join(OUT, 'macos', 'Oriel.icns'),
  encodeIcns([
    { osType: 'icp4', png: pngBySize.get(16) },
    { osType: 'icp5', png: pngBySize.get(32) },
    { osType: 'icp6', png: pngBySize.get(64) },
    { osType: 'ic07', png: pngBySize.get(128) },
    { osType: 'ic08', png: pngBySize.get(256) },
    { osType: 'ic09', png: pngBySize.get(512) },
    { osType: 'ic10', png: pngBySize.get(1024) },
  ])
);

const macIconset = path.join(OUT, 'macos', 'Oriel.iconset');
mkdirp(macIconset);
for (const [name, size] of [
  ['icon_16x16.png', 16],
  ['icon_16x16@2x.png', 32],
  ['icon_32x32.png', 32],
  ['icon_32x32@2x.png', 64],
  ['icon_128x128.png', 128],
  ['icon_128x128@2x.png', 256],
  ['icon_256x256.png', 256],
  ['icon_256x256@2x.png', 512],
  ['icon_512x512.png', 512],
  ['icon_512x512@2x.png', 1024],
]) {
  fs.writeFileSync(path.join(macIconset, name), pngBySize.get(size));
}

const hicolor = path.join(OUT, 'linux', 'hicolor');
for (const size of linuxSizes) {
  const dir = path.join(hicolor, `${size}x${size}`, 'apps');
  mkdirp(dir);
  fs.writeFileSync(path.join(dir, 'dev.praneethreddy.oriel.png'), pngBySize.get(size));
}
const scalable = path.join(hicolor, 'scalable', 'apps');
mkdirp(scalable);
fs.copyFileSync(path.join(BRAND, 'oriel-logo.svg'), path.join(scalable, 'dev.praneethreddy.oriel.svg'));
fs.writeFileSync(
  path.join(OUT, 'linux', 'dev.praneethreddy.oriel.desktop'),
  [
    '[Desktop Entry]',
    'Version=1.0',
    'Name=Oriel',
    'GenericName=Web Browser',
    'Comment=Fast, designer-grade Chromium browser by Praneeth Reddy',
    'Exec=oriel %U',
    'Terminal=false',
    'Type=Application',
    'Icon=dev.praneethreddy.oriel',
    'Categories=Network;WebBrowser;',
    'MimeType=text/html;text/xml;application/xhtml+xml;x-scheme-handler/http;x-scheme-handler/https;',
    'StartupWMClass=Oriel',
    '',
  ].join('\n')
);

console.log(`Generated studio-grade Oriel icons in ${OUT}`);
