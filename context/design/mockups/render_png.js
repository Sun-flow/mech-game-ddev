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
    // a picture an SVG is drawn over (20-base/) is inlined, as the page has no folder of its own
    const svg = fs.readFileSync(path.join(dir, name), 'utf8')
      .replace(/href="([\w-]+\/[\w-]+\.png)"/g, (_, file) => `href="data:image/png;base64,${fs.readFileSync(path.join(dir, file)).toString('base64')}"`);
    await page.setContent(`<html><body style="margin:0;background:#14171C">${svg}</body></html>`);
    await page.screenshot({ path: path.join(dir, name.replace(/\.svg$/, '.png')), clip: { x: 0, y: 0, width: 1920, height: 1080 } });
    console.log('rendered', name);
  }
  await browser.close();
})();
