# Saathvan download server

The website's downloader. A visitor pastes a link; the server previews it with
yt-dlp (or gallery-dl for photo posts), downloads the chosen item with FFmpeg
into a temporary folder, and hands the file to the browser. Files are deleted
after `FILE_TTL_MINUTES`.

## API

| Method and path | What it does |
| --- | --- |
| `GET /health` | Health check |
| `GET /api/info` | Engine versions and limits |
| `POST /api/probe` `{url}` | What the post offers: video qualities, audio, thumbnail, subtitles, photos |
| `POST /api/downloads` `{url, item, format?, quality?, language?}` | Start a download; returns a job |
| `GET /api/downloads/{id}` | Job state and progress |
| `GET /api/downloads/{id}/file?n=0` | The finished file |

## Safety limits

- Only links to supported platforms are fetched, never private network addresses, and yt-dlp's generic "any page" extractor is off. This stops the server being used to reach internal services.
- One download at a time per visitor, a few at a time overall, a limited number of previews per minute, and a file size cap.
- No accounts, no logs of what people download.

## Settings

| Variable | Default | Meaning |
| --- | --- | --- |
| `ALLOWED_ORIGINS` | `http://localhost:3000` | Website addresses allowed to call the API, comma-separated |
| `MAX_FILESIZE_MB` | `500` | Largest file the server will fetch |
| `MAX_ACTIVE_JOBS` | `2` | Downloads at once, all visitors |
| `MAX_JOBS_PER_IP` | `1` | Downloads at once, per visitor |
| `PROBES_PER_MINUTE` | `12` | Previews per visitor per minute |
| `FILE_TTL_MINUTES` | `30` | How long a finished file stays available |
| `PREVIEW_CACHE_MINUTES` | 10 | How long a preview is remembered. A download soon after a preview reuses it instead of asking the platform again |
| `REFUSED_MINUTES` | 5 | After a platform refuses the server (YouTube and Instagram often do), how long further previews for it fail at once instead of asking again |
| `CACHE_DIR` | temp folder | Where yt-dlp keeps YouTube's solved player code between requests |
| `COOKIES_FILE` | none | Optional cookies file for yt-dlp and gallery-dl (a Render secret file). Use a spare account: platforms can block accounts used this way |

## Known limits

YouTube and Instagram often block downloads from cloud servers ("confirm you're not a bot", or a sign-in wall). The website then explains this and points to the desktop app, which downloads from the visitor's own connection. Engines change often to keep up: redeploy the server regularly so it picks up the latest yt-dlp.

## Run locally

```bash
pip install -r requirements.txt
uvicorn app.main:app --reload
```

Tests (need FFmpeg):

```bash
pip install pytest httpx
pytest
```
