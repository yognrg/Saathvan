# Third-party notices

Saathvan is licensed under GPL 3.0. It runs the programs below as separate processes. None of their source code is copied into Saathvan.

> **Before the first public release:** have these terms reviewed (PRD, "Licences"). In particular, decide whether any engine is shipped inside the installer, which changes what must be included.

| Component | Licence | How Saathvan uses it |
| --- | --- | --- |
| [yt-dlp](https://github.com/yt-dlp/yt-dlp) | Unlicense (public domain). Its standalone builds bundle Python and other libraries under their own licences, listed in the yt-dlp repository. | Downloaded by the app from the official GitHub release at runtime, checksum verified. Not bundled in the installer. |
| [gallery-dl](https://github.com/mikf/gallery-dl) | GPL 2.0 | Downloaded by the app from the official GitHub release at runtime (Windows, Linux), or installed by the user (macOS). Not bundled in the installer. |
| [FFmpeg](https://ffmpeg.org) | LGPL 2.1 or later; GPL 2.0 or later depending on the build | Installed by the user; Saathvan finds it on the system. Not bundled in the installer. |
| [Tauri](https://tauri.app) and its plugins | MIT or Apache 2.0 | Compiled into the app. |
| [React](https://react.dev) | MIT | Compiled into the interface. |
| Rust crates (tokio, reqwest, serde, regex, url, sha2, uuid and their dependencies) | MIT or Apache 2.0, and similar permissive licences | Compiled into the app. Run `cargo tree` in `app/src-tauri` for the full list. |
| [Satoshi](https://www.fontshare.com/fonts/satoshi) | ITF Free Font Licence | Loaded from Fontshare at runtime. Font files are not included in this repository. |

If Saathvan later bundles gallery-dl or FFmpeg inside its installers, the installer must also include their licence texts and a way to get their corresponding source code.
