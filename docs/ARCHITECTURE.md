# Architecture

Videos never pass through our servers. GitHub distributes the app, Vercel hosts only the website, and every download runs on the user's computer.

```
 Website (Vercel)          GitHub                       User's computer
 ┌──────────────┐   link   ┌───────────────────┐ installer ┌───────────────────────────────┐
 │ Download page├─────────►│ Releases           ├─────────►│ Saathvan (Tauri)              │
 └──────────────┘          │  · installers      │          │  React UI ─ IPC ─ Rust core   │
                           │  · SHA256SUMS.txt  │          │                │              │
                           └───────────────────┘          │   yt-dlp · gallery-dl · FFmpeg│
                           ┌───────────────────┐  engines  │                │              │
                           │ yt-dlp, gallery-dl ├─────────►│                ▼              │
                           │ official releases  │          │  Platform ───► Save folder    │
                           └───────────────────┘          └───────────────────────────────┘
```

## Desktop app (`app/`)

**Interface** (`app/src`, React + TypeScript, no UI library)

| File | Role |
| --- | --- |
| `styles/tokens.css` | Every colour, type style, spacing step, radius and motion value from the PRD |
| `lib/api.ts` | The only bridge to Rust. Outside Tauri it loads `lib/mock.ts`, so the UI runs in a plain browser with sample data and a demo banner. A production web build shows `screens/DesktopOnly.tsx` unless the address has `?demo` |
| `lib/format.ts` | Preselection rules: default quality, audio and subtitle formats, Save all |
| `screens/` | Home, Preview, Downloads (queue and history), Settings, First run |
| `components/` | Buttons, chips, switch, dialog, toast, sponsor strip, icons |

**Core** (`app/src-tauri/src`, Rust)

| Module | Role |
| --- | --- |
| `detect.rs` | Finds the link in pasted text and names the platform |
| `probe.rs` | Asks the right engine what a link contains. Photo-led platforms try gallery-dl first, the rest yt-dlp; it falls back to the other engine unless the answer is final (private, removed, region locked, DRM, offline) |
| `parse_ytdlp.rs`, `parse_gallerydl.rs` | Turn engine JSON into one list of items: video, audio, image, GIF, thumbnail or cover, subtitles, caption |
| `download.rs` | The queue. Jobs run one at a time; each job plans engine runs (`Unit`s), streams progress, can be cancelled, and can be retried without pasting again |
| `errors.rs` | Maps engine output to plain messages: private, needs login, removed, region locked, unsupported, DRM, rate limited, offline |
| `engines.rs` | Finds engines (managed copy, then bundled, then system), reports versions, and updates yt-dlp and gallery-dl from their GitHub releases. yt-dlp downloads are checked against its published SHA-256 sums |
| `files.rs` | Safe file names, the source credit text file, finding the files a run saved |
| `history.rs`, `settings.rs` | JSON files in the app's data and config folders |
| `process.rs` | Runs engines with no console window, streams output, and stops the whole process tree on cancel |

### How a download flows

1. **Paste.** `detect_link` names the platform as the user types.
2. **Preview.** `probe_link` runs `yt-dlp -J --flat-playlist` or `gallery-dl -j` and returns every item found. Only qualities that really exist are listed, with sizes where known.
3. **Download.** `start_download` queues a job with the user's selections. The job folder is the save folder, or a sub-folder named after the post for playlists, boards and carousels.
4. **Save.** Each selection becomes an engine run:
   - yt-dlp: video (`-S res:<height>`, merged to MP4), audio (`-x` to MP3 or M4A, saved as `… (audio).ext` so it never replaces a video from the same job), thumbnail, subtitles
   - gallery-dl: all ticked photos and videos in one `--range` run; GIFs converted with FFmpeg; covers fetched directly
   - The caption and source credit are written by Saathvan as `<title> - details.txt`
5. **Done.** `job://update` events drive the progress rows; finished jobs go to history if it's on.

### Security choices

- The window may not open arbitrary paths. `open_path` and `reveal_path` only accept files Saathvan saved, or the save folder.
- Engines are always given `--` before the link, so a link can't be read as an option.
- Optional login uses `--cookies-from-browser`; cookies are read locally by the engine and never stored by Saathvan.
- The content security policy allows images from https (for previews) and Fontshare for Satoshi, nothing else remote.

## Website (`website/`)

A static Next.js page on Vercel: what Saathvan does, download links to GitHub Releases, checksum instructions, the permission notice and the sponsor strip. It has no downloader, no database and no tracking. (A server downloader would breach Vercel's acceptable use policy and be blocked by platforms; see the PRD.)

## Not in version 1

- Code signing (installers ship with checksums)
- Bundling FFmpeg and gallery-dl inside the installer (needs the licence review in `THIRD_PARTY_NOTICES.md`)
- Analytics of any kind
