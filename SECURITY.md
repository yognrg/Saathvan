# Security policy

## Reporting a problem

Please **don't open a public issue** for security problems.

Use GitHub's private reporting instead: go to the repository's **Security** tab and choose **Report a vulnerability**. You'll get a reply within 7 days.

Useful details: what you found, how to reproduce it, which version and OS, and what an attacker could do with it.

## In scope

- The Saathvan desktop app and its Rust backend (`app/`)
- The engine updater: anything that could make Saathvan run a binary that isn't the official yt-dlp or gallery-dl release
- Opening or revealing files outside what Saathvan saved
- The website (`website/`)
- Fake copies of Saathvan being distributed: tell us where

## Out of scope

- Bugs in yt-dlp, gallery-dl or FFmpeg themselves: report those upstream
- Whether a platform allows downloading a given post

## Official downloads

The only official installers are on this repository's Releases page, with SHA-256 checksums listed in each release. Anything else using the Saathvan name is not ours.
