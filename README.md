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

1. On one phone: **Settings, Pairing, Make a code**.
2. On the other: **I have a code**, and scan it.

After that they sync on any connection. What you share starts at 4 in the morning of the day you pair. Each day in the app runs from 4 to 4.

The phones share through a relay that is built into the app. It is run by the app's maker on Cloudflare's free plan. It holds sealed data only and can't read it. To fit the free plan it has limits:

- It takes 20 pairs. When it is full, a pair that hasn't synced for 90 days makes way.
- It keeps up to 12 MB of records and 30 MB of photos for each pair, about 100 photos. After that the oldest go first. Your phones keep everything, but a new phone set up from a recovery code gets only what the relay still has. Make a backup in **Settings, Backup** too.
- When the day's share is used up, the rest follows the next day.

## Updates

The app looks at this repository's [releases](https://github.com/Malon0825/trip-tracker/releases) a few times a day on Wi-Fi and downloads a newer version. Allow updates from Our Days once. Android 12 and newer can then install it by itself while you aren't using the phone or on a trip. Google Play Protect may first ask to scan a version it hasn't seen: tap **Scan app**, then **Install**. Older phones ask you to tap **Update**. You can turn this off in **Settings, About**.

Android only accepts an update signed with the same key, so a changed file can't get in.

## Run your own relay

You don't need this. It gives you a private relay with no shared limits. In `relay/`:

```sh
npm ci
npx wrangler login
npx wrangler d1 create our-days          # put the id it prints into wrangler.toml
npx wrangler kv namespace create BLOBS   # sealed photos: put this id in too
npx wrangler d1 migrations apply our-days --remote
npx wrangler deploy
npx wrangler secret put JOIN_KEY         # letters and numbers you make up
```

The address is `https://<the address deploy prints>/j/<your JOIN_KEY>`. Keep it to yourselves. In the app, tap **Use my own relay** and paste it before you make the code. `node tests/relay.mjs <address>` checks that it works.

To let others use it too, set `OPEN_SPACES` in `wrangler.toml` to the number of pairs. They need only the plain address, and pairs made with your key keep reserved places. `relay/door` gives the relay a `pages.dev` address.

At home only, on a Windows PC: double-click `relay/start-on-this-pc.cmd`. The address is `http://<the PC's IPv4>:8787`.

## Privacy

- Days are stored on your phones. There is no account.
- Shared data is encrypted on the phone. Only the two paired phones have the key. The relay sees random names, sizes and times.
- Either person can pause, delete a day, or unpair at any time.
- Only record someone who has agreed to it.

## Build it

Tauri 2, Rust, Kotlin and Svelte. You need Node, Rust with the Android targets, and the Android SDK and NDK.

```sh
npm ci
cargo test -p od-core                    # the rules that turn points into days
bash tools/make-key.sh                   # once: your own signing key, never committed
bash tools/build-apk.sh 0.2.12 2012      # writes test-out/app.apk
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
