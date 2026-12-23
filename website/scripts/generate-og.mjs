import { mkdir } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import sharp from "sharp";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const publicDir = path.join(root, "public");
await mkdir(publicDir, { recursive: true });

const svg = `
<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="630" viewBox="0 0 1200 630">
  <defs>
    <linearGradient id="brand" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#f97316"/>
      <stop offset="1" stop-color="#db2777"/>
    </linearGradient>
    <linearGradient id="headline" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0" stop-color="#f97316"/>
      <stop offset="0.45" stop-color="#fbbf24"/>
      <stop offset="1" stop-color="#db2777"/>
    </linearGradient>
    <radialGradient id="glowA" cx="0.15" cy="0.05" r="0.7">
      <stop offset="0" stop-color="#f97316" stop-opacity="0.22"/>
      <stop offset="1" stop-color="#f97316" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="glowB" cx="0.95" cy="0.1" r="0.65">
      <stop offset="0" stop-color="#db2777" stop-opacity="0.20"/>
      <stop offset="1" stop-color="#db2777" stop-opacity="0"/>
    </radialGradient>
    <pattern id="grid" width="60" height="60" patternUnits="userSpaceOnUse">
      <path d="M 60 0 L 0 0 0 60" fill="none" stroke="#ffffff" stroke-opacity="0.045" stroke-width="1"/>
    </pattern>
  </defs>

  <rect width="1200" height="630" fill="#0a090d"/>
  <rect width="1200" height="630" fill="url(#grid)"/>
  <rect width="1200" height="630" fill="url(#glowA)"/>
  <rect width="1200" height="630" fill="url(#glowB)"/>

  <g transform="translate(72 64) scale(1.125)">
    <rect width="64" height="64" rx="16" fill="url(#brand)"/>
    <path d="M22 13h20a9 9 0 0 1 9 9v11a9 9 0 0 1-9 9H33l-9 8v-8h-2a9 9 0 0 1-9-9V22a9 9 0 0 1 9-9Z" fill="#ffffff"/>
    <path d="M27 21l7 5-7 5" fill="none" stroke="url(#brand)" stroke-width="3.8" stroke-linecap="round" stroke-linejoin="round"/>
  </g>
  <text x="164" y="112" font-family="Segoe UI, Arial, sans-serif" font-size="30" font-weight="650" fill="#f5f3f0">Claudepop</text>

  <text x="72" y="286" font-family="Segoe UI, Arial, sans-serif" font-size="66" font-weight="600" letter-spacing="-2" fill="#f5f3f0">Be there when</text>
  <text x="72" y="360" font-family="Segoe UI, Arial, sans-serif" font-size="66" font-weight="600" letter-spacing="-2" fill="url(#headline)">Claude needs you.</text>
  <text x="72" y="420" font-family="Segoe UI, Arial, sans-serif" font-size="24" fill="#a8a7b2">Desktop notifications for Claude Code.</text>
  <text x="72" y="560" font-family="Consolas, monospace" font-size="18" fill="#6f6e7a">v0.5.0 · Windows · macOS · MIT</text>

  <g transform="translate(688 248)">
    <rect width="440" height="168" rx="18" fill="#1c1b1f" stroke="#ffffff" stroke-opacity="0.14"/>
    <rect x="0" y="0" width="4" height="168" rx="2" fill="#f97316"/>
    <circle cx="28" cy="34" r="5" fill="#f97316"/>
    <text x="44" y="39" font-family="Segoe UI, Arial, sans-serif" font-size="16" font-weight="600" fill="#f5f3f0">Refactor complete</text>
    <text x="28" y="76" font-family="Segoe UI, Arial, sans-serif" font-size="15" fill="#e6e4ea">3 files updated · 55 tests passed</text>
    <text x="28" y="114" font-family="Segoe UI, Arial, sans-serif" font-size="13" fill="#a8a7b2">claudepop · just now</text>
    <rect x="28" y="132" width="92" height="22" rx="6" fill="#fb7185"/>
    <text x="52" y="147" font-family="Segoe UI, Arial, sans-serif" font-size="11" font-weight="600" fill="#ffffff">Focus</text>
    <rect x="130" y="132" width="92" height="22" rx="6" fill="#ffffff" fill-opacity="0.08"/>
    <text x="151" y="147" font-family="Segoe UI, Arial, sans-serif" font-size="11" font-weight="600" fill="#f5f3f0">Dismiss</text>
  </g>
</svg>
`;

await sharp(Buffer.from(svg)).png().toFile(path.join(publicDir, "og.png"));

const iconSource = path.resolve(root, "..", "src-tauri", "icons", "icon.png");
await sharp(iconSource)
  .resize(180, 180)
  .png()
  .toFile(path.join(publicDir, "apple-icon.png"));

console.log("Generated public/og.png and public/apple-icon.png");
