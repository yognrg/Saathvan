# PRD: All in one media downloader

Dec 14, 2026 · @Yog

## Summary

Build a free desktop app, working title **Saathvan**, that saves anything in a public post (video, photo, thumbnail, audio, subtitles or text) to the user's computer from one pasted link. It has no popups, fake download buttons or redirects.

**Key decision:** downloads run on the user's device, not on our servers. GitHub distributes the app and Vercel hosts only the website. The whole app is open source, built solo by Yog with Claude Code.

**Problem:** people who want a local copy of something online land on sites full of ads and misleading buttons. Each platform and file type often needs a different site.

**Goals for version 1**

1. Paste a link and get a saved file in three clicks or fewer.
2. One app for every major platform and every file type in a post.
3. Stay free and clean, funded by a small number of clearly labelled sponsors.
4. Collect no accounts and no download history on any server.

**Not in version 1:** private or paid content, DRM protected video, cloud storage of videos, and mobile apps.

## Users and platforms

| User | Job to be done |
| --- | --- |
| Creators | Back up their own posts and reuse them |
| Designers and marketers | Keep reference clips for mood boards, with credit |
| Students and teachers | Save permitted lessons for offline viewing |
| Everyday users | Keep a personal copy without risky ad sites |

| Platform | What users can save | Release |
| --- | --- | --- |
| YouTube | Videos, Shorts, audio, thumbnails, subtitles, playlists | v1 |
| Instagram | Reels, photos, videos, full carousels, reel covers, captions | v1 |
| X | Videos, GIFs, photos, post text | v1 |
| Pinterest | Image pins, video pins, boards | v1 |
| Facebook, Reddit | Videos, photos, galleries | v1 |
| Threads | Videos, photos, carousels, post text | v1.1 |
| Instagram stories and highlights | Ones the user can already view, with optional login | v1.1 |
| LinkedIn, Snapchat, Vimeo, Twitch, SoundCloud, Tumblr, TikTok | Public media, where the platform is legally available (TikTok is blocked in India) | v1.2 |
| Any other link | Best effort detection of media on the page | v1.2 |

**Engines:** [yt-dlp](https://github.com/yt-dlp/yt-dlp/releases) handles video, audio, thumbnails and subtitles. [gallery-dl](https://con.github.io/serve/tools/media/gallery-dl) handles photos, carousels and boards. Threads support was still an [open request](https://Github.Com/yt-dlp/yt-dlp/pulls) in yt-dlp, so budget separate work for it.

| Content type | What the user gets |
| --- | --- |
| Video | MP4 in the chosen quality |
| Audio only | MP3 or M4A |
| Thumbnail or cover | Largest available image, downloadable on its own |
| Photos and carousels | One item, selected items or Save all |
| GIFs | MP4 or GIF |
| Subtitles | SRT or VTT, where the post has them |
| Caption and details | Text file with caption, creator and source link |
| Playlists and boards | All or selected items in one folder |

## Features and flow

**Core flow**

1. Paste a link. The app detects the platform.
2. Preview everything found in the link: video, images, thumbnail, audio, subtitles and caption.
3. Tick what you want, or choose Save all, then press Download.
4. Open the file or its folder.

| Feature | Priority | Done when |
| --- | --- | --- |
| Link detection | P0 | Supported links are recognised on paste |
| Quality picker | P0 | Shows only formats that exist, with file size where known |
| Progress, cancel, retry | P0 | A failed download can be retried without pasting again |
| Plain error messages | P0 | Says whether the post is private, removed, region locked or unsupported |
| Engine auto update | P0 | A platform fix reaches users without reinstalling the app |
| Source credit | P0 | Creator and link are saved with each file |
| Batch queue | P1 | Several links download one after another |
| Local history | P1 | Searchable, stored on the device, can be cleared |
| Clipboard suggestion | P2 | Off by default |

**Screens**

- **Home:** one large paste box, the supported platforms and the four slot sponsor strip below.
- **Preview:** a grid of every item found, format and quality choices, Save all and Download.
- **Downloads:** queue, progress and history.
- **Settings:** save folder, default quality, updates and optional login.
- **First run:** a short permission notice: download only what you own or may use.

## Design requirements

The look is quiet and paper-like: a warm off-white background, warm near-black ink, hairline borders and medium weights, set in Satoshi. It follows the minimal style of [ihatepdf.cv](https://ihatepdf.cv): one strong heading per screen, small grey labels for sections, and cards instead of heavy fills. We keep that restraint and use our own brand, icons and components. The tokens live in `app/src/styles/tokens.css`, and the website uses the same values.

**Principles**

- One main action per screen. The primary button is the only dark fill on a screen.
- Flat surfaces: no gradients. Cards are separated by 1 px hairline borders, not shadows. Soft shadows only on menus and dialogs.
- Content thumbnails and sponsor logos sit on neutral surfaces. Only media supplies colour.
- Quiet type: section names are small grey overlines, not bold headings.

| Colour token | Light | Dark | Use |
| --- | --- | --- | --- |
| Background | #F7F5F0 | #0A0A0A | Screens |
| Sidebar | #F9F8F5 | #0E0E0E | App navigation |
| Card | #FCFBF9 | #121212 | Inputs, cards, list groups |
| Hover / active | ink at 5% / 8% | paper at 5% / 8% | Nav items, ghost buttons |
| Pressed / disabled fill | #E5E4DF | #262421 | Disabled primary button |
| Border | ink at 8% | paper at 8% | Hairline dividers and card outlines |
| Strong border | ink at 14% | paper at 16% | Secondary buttons, chips, tags |
| Text | #1C1915 | #F7F5F0 | Headings, titles |
| Secondary text | #52504E | #BDBAB4 | Body copy |
| Muted text | #6F6D6A | #8F8C87 | Hints, details, overlines |
| Primary button | #1C1915 | #F7F5F0 | Label in the background colour |
| Error | #C4121F | #FF6B6B | Errors only, with icon and text |

"Ink" is #1C1915 and "paper" is #F7F5F0. Muted text is #6F6D6A rather than a lighter grey so it keeps 4.5 to 1 contrast on the background.

| Text style (Satoshi) | Size / line height | Weight | Tracking |
| --- | --- | --- | --- |
| Display | 48 px / 1.05 (36 px on the website below 760 px) | 600 | -0.04 em |
| Heading | 24 px / 1.5 | 600 | -0.03 em |
| Title | 14 / 20 px | 500 | |
| Body | 15.5 px / 1.625 | 400 | |
| Label and button | 14 / 20 px | 500 | |
| Small | 13.5 / 20 px | 400 | |
| Caption | 12.5 / 18 px | 400 | |
| Overline (section labels) | 11.5 / 16 px | 500 | |

Satoshi has no 600 weight, so headings render in its 700; the system fallback uses a true 600.

**Layout and shape**

- Spacing steps: 4, 8, 12, 16, 20, 32, 48 and 64 px.
- Corners: 6 px for tags, checkboxes and key hints, 8 px for chips and nav items, 12 px for buttons, inputs and sponsor logos, 16 px for cards and empty sponsor slots, 20 px for dialogs. No pill shapes.
- Controls are at least 44 px high; small buttons are 36 px. Sidebar rows are 40 px, inside a 248 px sidebar. Icons are 18 px line icons with a 1.75 stroke.
- App layout: a left sidebar (brand, Paste a link, Downloads, History, Settings, then Sponsor a slot and Report a problem at the bottom) and a 56 px top bar with a breadcrumb and the light or dark toggle. At 960 px wide or less the sidebar folds to a 64 px icon rail.
- Window: 1080 by 720 px by default, 800 by 600 px minimum.

**Components:** paste field, primary, secondary and ghost buttons, format chips, tags, media tile with checkbox, progress row, list card, segmented control, toast, dialog, settings row and sponsor strip. Filled sponsor slots are bordered cards; open slots have a dashed border, a small plus and "Your logo here", with an "Advertise here" link beside the "Sponsored by" label.

**States:** every component has default, hover, pressed, focus and disabled. Screens also cover empty, loading, error and offline. Empty states use a dashed card with a small icon tile.

**Motion:** 150 to 250 ms with ease out. Respect the reduced motion setting.

**Accessibility:** text contrast of at least 4.5 to 1, a visible 2 px focus ring with a 2 px gap, full keyboard use, and no meaning carried by colour alone.

**Font rule:** get Satoshi from [Fontshare](https://www.fontshare.com/fonts/satoshi). Do not commit the font files to the public repository. Fall back to the system sans serif.

## Architecture and hosting

The app does all downloading locally, which keeps running costs low and keeps user files private.

*Diagram: Videos never pass through our servers (app architecture · website, GitHub, local app)*

| Layer | Choice |
| --- | --- |
| Desktop app | Tauri with a React interface, Windows and macOS first |
| Engine | yt-dlp and gallery-dl, plus FFmpeg for merging and converting |
| Installers and updates | GitHub Releases |
| Website | Next.js on Vercel |
| Website downloads | A FastAPI server with yt-dlp and FFmpeg on Render (`server/`), called by the website |
| Database | None in v1 |

**Website downloader (added after v1 by owner decision).** The owner chose to make the website download real links too, while keeping the desktop app. Vercel still hosts only the static page; the downloading runs on a separate server (`server/`, Docker on Render). The concerns below still apply and are why the desktop app stays:

**Why not a web downloader on Vercel**

- Vercel's [acceptable use policy](https://vercel.com/legal/acceptable-use-policy) bars scraping and proxying, which a server downloader would do.
- YouTube blocks [many cloud server addresses](https://usestring.ai/blog/how-to-scrape-youtube), while home connections usually work.
- The free Hobby plan is for [noncommercial personal use](https://vercel.com/docs/limits/fair-use-guidelines), so a sponsored site needs Pro, about $20 a month.

**GitHub is not video storage.** Regular repositories [block files over 100 MiB](https://docs.github.com/en/repositories/working-with-files/managing-large-files/about-large-files-on-github). Use it only for code and installers.

## Legal, safety and platform risks

This is the biggest risk to the product. Get a lawyer's view before public launch.

| Risk | What could happen | Response |
| --- | --- | --- |
| Platform terms | YouTube [limits downloading](https://multilogin.com/blog/youtube-ip-ban/) without permission; other platforms have their own rules | Show the permission notice and never bypass DRM, paywalls or private accounts |
| Copyright complaint | The repository or site is taken down. GitHub [removed youtube-dl in 2020](https://github.blog/open-source/standing-up-for-developers-youtube-dl-is-back/) and later restored it | No copyrighted examples in code, docs or marketing; keep a mirror of our own code |
| Platform changes | Downloads suddenly fail | Engine auto update and a public status note |
| Account penalty | A logged in user's account is restricted | Login is optional, with a clear warning |
| App store rejection | Stores refuse the app | Distribute from our website and GitHub |
| Fake copies | Others ship malware under our name | Published checksums and one official link; add signed installers when possible |
| Brand | Using Claude or platform names implies endorsement | Own name and icon; no platform logos in the app name |

**Privacy:** login data and history stay on the device. Any analytics are anonymous, optional and never include links.

**Licences:** gallery-dl is GPL licensed, which affects how we bundle and share it. Check this and the FFmpeg and yt-dlp terms before release, and include their notices.

## Sponsors and launch on X

**Money**

- GitHub Sponsors for individual supporters.
- One horizontal strip divided into four parts, one sponsor logo in each, at the bottom of the website and the app's Home screen. A single "Sponsored by" label sits above it.
- No popups, autoplay, tracking pixels or sponsor bundled software.
- Target developer tools, design tools and hosting brands. Some may avoid downloader products, so don't depend on sponsors for costs.

*Diagram: One strip, four sponsor logos (sponsor strip · four slots)*

**Launch plan**

| When | Post |
| --- | --- |
| 2 weeks before | The problem: a short screen recording of a cluttered download flow, with site names hidden |
| 1 week before | Design and build progress, invite beta testers |
| Launch day | 20 second demo, paste to saved file, link in reply |
| Week 1 | Fixes shipped from feedback |
| Week 2 onward | Download milestones and an open sponsor slot |

Demos should use our own videos or openly licensed ones.

**Sample caption:** I got tired of ad filled downloaders, so I'm building a clean one. Want to try the beta?

## Metrics and roadmap

These targets are proposals for the first 90 days after launch.

| Metric | Target |
| --- | --- |
| Installs | 2,000 |
| Successful downloads on supported public links | 90% or more |
| Time from paste to download start | Under 10 seconds |
| Time to fix a broken platform | Under 48 hours |
| Sponsors | 2 |

Success and speed are measured only from users who opt in to anonymous analytics.

| Phase | Length | Output |
| --- | --- | --- |
| 0. Validate | 1 week | Legal view, name check, engine test on each platform |
| 1. Design | 1 week | Flows, screens and error states |
| 2. Build v1 | 6 weeks | Windows and macOS app covering all v1 platforms and file types |
| 3. Beta | 2 weeks | 20 to 50 testers from X |
| 4. Launch | 1 week | Website, installers with checksums, X launch |
| 5. v1.1 | After launch | Threads, Instagram stories and highlights |

## Decisions

| Question | Decision |
| --- | --- |
| Name | **Saathvan**, from the Marathi word for storage. Check the domain and trademark before launch |
| Source | Fully open source in a public GitHub repository, GPL 3.0 licence |
| YouTube in v1 | Yes, with the risk listed above |
| Code signing | v1 ships unsigned with checksums and install steps. Users will see a system warning |
| Takedowns and support | Yog, through GitHub Issues and one contact email |
| Contributions | README, contributing guide, issue templates and a private way to report security bugs |
| Website downloads | Yes: the website downloads through our server on Render, with the desktop app kept as the fallback when platforms block the server. Check Render's terms before launch, and expect takedown requests to reach the server too |
