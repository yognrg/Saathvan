<p align="center"><img src="app/public/logo.svg" width="72" alt=""></p>

<h1 align="center">Saathvan</h1>

<p align="center">Paste a link. Keep the file.<br>A free website and desktop app that save the video, photos, thumbnail, audio, subtitles or text from a public post. No ads, no popups, no fake buttons.</p>

---

Saathvan (from the Marathi word for storage) comes two ways:

- **The website** downloads in your browser: paste a link, preview, download. Our server fetches the file for you and deletes it within 30 minutes. No account, no list of what anyone downloads.
- **The desktop app** runs every download on your own computer, so nothing passes through our servers. It keeps working when a platform blocks our server, and handles playlists, whole carousels and posts that need your sign-in.

## What it saves

| Platform | What you can save | Status |
| --- | --- | --- |
| YouTube | Videos, Shorts, audio, thumbnails, subtitles, playlists | v1 |
| Instagram | Reels, photos, videos, carousels, reel covers, captions | v1 |
| X | Videos, GIFs, photos, post text | v1 |
| Pinterest | Image pins, video pins, boards | v1 |
| Facebook, Reddit | Videos, photos, galleries | v1 |
| Threads, Vimeo, Twitch, SoundCloud, Tumblr, LinkedIn, other links | Public media | Early support |

| You pick | You get |
| --- | --- |
| Video | MP4 in the quality you choose (only qualities that exist are shown, with sizes) |
| Audio only | MP3 or M4A |
| Thumbnail or cover | The largest image available |
| Photos and carousels | One item, the ones you tick, or Save all |
| GIFs | MP4 or GIF |
| Subtitles | SRT or VTT, in the languages the post has |
| Caption and details | A text file with the caption, creator and source link |

Saathvan saves **public** posts only. It never bypasses DRM, paywalls or private accounts. Please download only what you own or have permission to use.

## Install

Download the installer for Windows or macOS from [Releases](https://github.com/yognrg/Saathvan/releases). This is the only official source.

Version 1 installers are not code signed yet, so your system will warn you the first time:

- **Windows:** on the SmartScreen notice choose **More info**, then **Run anyway**.
- **macOS:** right-click Saathvan in Applications, choose **Open**, then **Open** again.

Each release lists SHA-256 checksums. To check your download:

```bash
shasum -a 256 Saathvan_0.1.0_aarch64.dmg
```

```powershell
Get-FileHash .\Saathvan_0.1.0_x64-setup.exe -Algorithm SHA256
```

### Engines

Saathvan uses [yt-dlp](https://github.com/yt-dlp/yt-dlp) and [gallery-dl](https://github.com/mikf/gallery-dl) to read posts, and [FFmpeg](https://ffmpeg.org) to merge and convert. On first launch it downloads the latest yt-dlp (and gallery-dl on Windows) from their official GitHub releases, verifies the yt-dlp checksum, and keeps them updated, so platform fixes arrive without reinstalling.

On macOS, install gallery-dl and FFmpeg with Homebrew:

```bash
brew install gallery-dl ffmpeg
```

On Windows, install FFmpeg with winget:

```powershell
winget install Gyan.FFmpeg
```

Without FFmpeg, Saathvan still saves videos in single-file formats and audio as M4A; HD video with sound, MP3 and GIF need FFmpeg.

## Run the website downloader

The website (`website/`, on Vercel) is a static page. The downloading happens on a small server (`server/`: FastAPI, yt-dlp, gallery-dl, FFmpeg and Deno in Docker), deployed on Render.

1. **Deploy the server on Render.** In Render choose **New → Blueprint**, pick this repository and apply `render.yaml`. It creates the `saathvan-api` web service. Check that `ALLOWED_ORIGINS` is your website's address (default `https://saathvan.vercel.app`), then wait for the first deploy and open `https://<your-service>.onrender.com/health`.
2. **Point the website at it.** In Vercel, open the `saathvan` project → **Settings → Environment Variables**, add `NEXT_PUBLIC_API_URL` = `https://<your-service>.onrender.com` (no trailing slash), then redeploy.
3. **Keep the engines fresh.** Platforms change often, and only a rebuild picks up the newest yt-dlp. Redeploy the server every week or two (Render → Manual Deploy → Clear build cache & deploy).

Limits, settings and the API are described in [server/README.md](server/README.md). On Render's free plan the server sleeps when idle, so the first preview after a quiet spell takes about a minute.

## Develop

Requirements: [Node.js 20+](https://nodejs.org), [Rust](https://rustup.rs), and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS.

```bash
cd app
npm install
npm run tauri dev
```

`npm run dev` alone opens the interface in a browser with sample data (no engines needed), which is handy for design work. A banner says so: every link shows the same sample post and nothing is downloaded. Real downloads only work in the desktop app (`npm run tauri dev`, or an installer from Releases). A published web build of `app/` shows a "Saathvan is a desktop app" page instead; add `?demo` to its address to open the sample-data demo.

Tests:

```bash
cd app && npm test
```

```bash
cd app/src-tauri && cargo test
```

The end-to-end test runs the real engines against a local test server (no internet, no third-party media). It needs `yt-dlp`, `gallery-dl` and `ffmpeg` on your PATH:

```bash
cd app/src-tauri && SAATHVAN_E2E=1 cargo test --test engines_e2e -- --nocapture
```

Build installers:

```bash
cd app && npm run tauri build
```

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for how it fits together and [docs/PRD.md](docs/PRD.md) for the product plan.

## Project layout

```
app/                 Desktop app (Tauri 2 + React)
  src/               Interface: screens, components, design tokens
  src-tauri/src/     Rust: link detection, engines, queue, history, settings
website/             Website with the downloader (Next.js on Vercel)
server/              Download server for the website (FastAPI + yt-dlp, Docker on Render)
render.yaml          Render Blueprint for server/
docs/                PRD and architecture notes
```

## Privacy

- In the desktop app, downloads go straight from the platform to your computer, and settings, history and optional browser sign-in stay on your device.
- On the website, our server fetches the file, hands it to your browser and deletes it within 30 minutes. It keeps no list of links or downloads and has no accounts.
- Saathvan has no analytics in this version. Any future analytics will be anonymous, opt in, and never include links.

## Sponsors

Saathvan is free and funded by a few clearly labelled sponsors: one strip of four logos on the Home screen and website. No popups, no autoplay, no tracking pixels, no bundled software. See [SPONSORS.md](SPONSORS.md).

## Contributing and support

Bug reports and fixes are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md). Report security problems privately as described in [SECURITY.md](SECURITY.md).

## Licence

GPL 3.0. See [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

Saathvan is not affiliated with or endorsed by any platform it works with. Platform names are used only to describe compatibility.
