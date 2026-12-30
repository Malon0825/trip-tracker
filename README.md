# Our Days

**A private diary for two that writes itself.** Both phones notice where you go, join your routes when you meet, and have the day ready when you open it.

**[See the website](https://malon0825.github.io/trip-tracker/)** · **[Download for Android](https://github.com/Malon0825/trip-tracker/releases/latest)**

| Red | Pink |
|---|---|
| <img src="docs/img/red/day.webp" width="260" alt="A day in the red theme"> | <img src="docs/img/pink/stop.webp" width="260" alt="A stop in the pink theme"> |

> Early version. It has been tested on Android 11 and Android 16 emulators, so expect some rough edges on real phones.

## What it does

- **Records by itself.** It starts when you drive off and turns GPS off when you stop.
- **Finds your shared trips.** Two phones moving together become one trip, including who picked up whom.
- **Remembers each stop.** Time stayed, visits, photos from your normal camera, and what each of you spent.
- **Writes the day.** A title and short summary, with no AI needed. You can add your own Claude API key if you want.
- **Looks back.** A photo calendar, spending by month, and your usual routes with the best time to leave.

## Install

1. Download the APK from [Releases](https://github.com/Malon0825/trip-tracker/releases/latest) on each phone. Android 10 or newer.
2. Open it and allow the install.
3. Pick red or pink, then follow the permission steps. **Allow all the time** for location is what lets it notice trips while closed.

## Pair two phones

Each phone works alone. To share days, run the small relay in `relay/`. It passes sealed messages between the two phones and can't read them.

**On a Windows PC (home Wi-Fi only).** Install [Node.js](https://nodejs.org), then double-click `relay/start-on-this-pc.cmd`. The address is `http://<the PC's IPv4>:8787`.

**On Cloudflare (works anywhere).** In `relay/`:

```sh
npm ci
npx wrangler login
npx wrangler d1 create our-days          # put the id it prints into wrangler.toml
npx wrangler kv namespace create BLOBS   # sealed photos: put this id in too
npx wrangler d1 migrations apply our-days --remote
npx wrangler deploy
npx wrangler secret put JOIN_KEY         # letters and numbers you make up
```

The free plan is enough and needs no card. Your address is `https://<the address deploy prints>/j/<your JOIN_KEY>`. Keep it to yourselves: the key stops strangers from using your relay. `node tests/relay.mjs <address>` checks that it works.

Then on one phone: **Settings, Pairing, Make a code**, and paste the address. On the other: **I have a code**, and scan it. Only days from the moment you pair are shared, so pair before you set off.

## Privacy

- Days are stored on your phones. There is no account.
- Shared data is encrypted on the phone. Only the two paired phones have the key.
- Either person can pause, delete a day, or unpair at any time.
- Only record someone who has agreed to it.

## Build it

Tauri 2, Rust, Kotlin and Svelte. You need Node, Rust with the Android targets, and the Android SDK and NDK.

```sh
npm ci
cargo test -p od-core                    # the rules that turn points into days
bash tools/make-key.sh                   # once: your own signing key, never committed
bash tools/build-apk.sh 0.2.10 2010      # writes test-out/app.apk
```

| Folder | What is in it |
|---|---|
| `app/` | Screens (Svelte) |
| `crates/core` | Rules: stops, trips, pickups, habits |
| `crates/store` | Storage, sync, AI, backup |
| `src-tauri/` | Android app and the Kotlin recorder |
| `relay/` | The relay (Cloudflare Worker) |
| `docs/` | The website |

Maps: © OpenStreetMap contributors, OpenFreeMap.
