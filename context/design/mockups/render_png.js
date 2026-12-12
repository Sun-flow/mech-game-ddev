// Renders every *.svg in this folder to a 1,920 x 1,080 PNG beside it.
// Needs Node with Playwright and its Chromium:  node context/design/mockups/render_png.js
// An optional argument renders only the SVGs whose names start with it:  node render_png.js 16-
const fs = require('fs');
const path = require('path');
const { chromium } = require('playwright');

(async () => {
  const dir = __dirname;
  const prefix = process.argv[2] || '';
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1920, height: 1080 }, deviceScaleFactor: 1 });
  for (const name of fs.readdirSync(dir).filter((n) => n.endsWith('.svg') && n.startsWith(prefix)).sort()) {
    const svg = fs.readFileSync(path.join(dir, name), 'utf8');
    await page.setContent(`<html><body style="margin:0;background:#14171C">${svg}</body></html>`);
    await page.screenshot({ path: path.join(dir, name.replace(/\.svg$/, '.png')), clip: { x: 0, y: 0, width: 1920, height: 1080 } });
    console.log('rendered', name);
  }
  await browser.close();
})();
