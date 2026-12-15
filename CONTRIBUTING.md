# Contributing to Saathvan

Thanks for helping. Saathvan is built and maintained by one person, so small, focused changes are the easiest to review.

## Ground rules

- **No copyrighted examples.** Don't put links to other people's posts, or their media, in code, tests, docs, issues or screenshots. Use your own content, openly licensed content, or made-up data like the fixtures in `app/src-tauri/src/parse_*.rs`.
- **Public content only.** Saathvan will not bypass DRM, paywalls or private accounts. Pull requests that do will be closed.
- **No tracking.** No analytics, ads SDKs, remote scripts or tracking pixels.
- **Keep the design quiet.** Warm paper and ink, hairline borders, Satoshi, and the tokens in `app/src/styles/tokens.css` (see the design section of `docs/PRD.md`). Only media and sponsor logos bring colour.

## Set up

See the Develop section of the [README](README.md). In short:

```bash
cd app
npm install
npm run tauri dev
```

## Before you open a pull request

Run the checks CI runs:

```bash
cd app && npm run typecheck && npm test
```

```bash
cd app/src-tauri && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

If you touched downloading, also run the end-to-end test (see README).

## Fixing a broken platform

Most breakages are fixed upstream in yt-dlp or gallery-dl, and reach users through the engine auto-update. Before changing Saathvan:

1. Check the engine's own issue tracker.
2. If the engine works but Saathvan shows the wrong thing, add a fixture to the matching parser test (`parse_ytdlp.rs` or `parse_gallerydl.rs`) using made-up values, then fix the parser.
3. If an error message is unclear, add the engine's error line to `errors.rs` tests and adjust `classify`.

## Commit style

Short imperative subject ("Show reel covers as their own item"), with a body explaining why when it isn't obvious.

## Licence

By contributing you agree your work is released under GPL 3.0.
