<p align="center"><img src="app/public/logo.svg" width="72" alt=""></p>

<h1 align="center">Saathvan</h1>

<p align="center">Paste a link. Keep the file.<br>A free desktop app that saves the video, photos, thumbnail, audio, subtitles or text from a public post. No ads, no popups, no fake buttons.</p>

---

Saathvan (from the Marathi word for storage) runs every download on **your own computer**. Nothing passes through our servers, there is no account, and your history never leaves your device.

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
website/             Download page (Next.js on Vercel)
docs/                PRD and architecture notes
```

## Privacy

- Downloads go straight from the platform to your computer.
- Settings, history and optional browser sign-in stay on your device.
- Saathvan has no analytics in this version. Any future analytics will be anonymous, opt in, and never include links.

## Sponsors

Saathvan is free and funded by a few clearly labelled sponsors: one strip of four logos on the Home screen and website. No popups, no autoplay, no tracking pixels, no bundled software. See [SPONSORS.md](SPONSORS.md).

## Contributing and support

Bug reports and fixes are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md). Report security problems privately as described in [SECURITY.md](SECURITY.md).

## Licence

GPL 3.0. See [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

Saathvan is not affiliated with or endorsed by any platform it works with. Platform names are used only to describe compatibility.
