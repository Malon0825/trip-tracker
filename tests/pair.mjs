// Carries the pairing code from phone A's share sheet to phone B by typing it.
import { device, sleep } from "./emu.mjs"; const a = device("OurDays_A"), b = device("OurDays_B");
await a.tap("Send as text"); await sleep(2500); const t = a.dump().map((n) => n.text).join(" ").match(/ourdays:1:\S+/)?.[0]; a.ok("code reaches the share sheet", t); a.back(); if (!t) process.exit(1);
if (!b.find("Settings")) { await b.tap(/^(Ready|Recording)$/); } await b.tap("Settings"); await sleep(900); await b.tap(/^Pairing/); await sleep(700); await b.tap("I have a code"); await sleep(700);
const e = b.dump().filter((n) => /EditText/.test(n.cls)); await b.type(e[e.length - 1], t); b.back(); await sleep(700); await b.tap("Pair"); await sleep(4000); b.shot("test-out/b.png"); b.ok("paired", b.dump().some((n) => /Paired with Sam/.test(n.text)), b.texts().slice(-25).join("|")); process.exit(b.fails + a.fails ? 1 : 0);
