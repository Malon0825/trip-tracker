// Draws the app icons from the design's heart.
import { chromium } from "playwright"; import fs from "node:fs";
const H = "M12 21C5 15.5 2 12 2 8.2 2 5.2 4.3 3 7.2 3 9.2 3 11 4 12 5.7 13 4 14.8 3 16.8 3 19.7 3 22 5.2 22 8.2 22 12 19 15.500 12 21z";
const b = await chromium.launch({ executablePath: process.env.CHROME_EXE }); const p = await b.newPage({ viewport: { width: 512, height: 512 } });
await p.setContent(`<body style="margin:0;background:none"><div style="width:512px;height:512px;border-radius:112px;display:grid;place-items:center;background:linear-gradient(145deg,rgba(255,255,255,.38),transparent 55%),#d3122f"><svg width="290" height="290" viewBox="0 0 24 24"><path d="${H}" fill="#fff"/></svg></div>`);
fs.writeFileSync("src-tauri/icons/icon.png", await p.screenshot({ omitBackground: true })); await b.close();
