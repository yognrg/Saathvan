"""Turn engine errors into short messages people can act on."""

from __future__ import annotations

import re

_RULES: list[tuple[str, list[str], str]] = [
    ("drm", ["drm protected", "drm-protected", "is drm", "widevine"],
     "This video is protected (DRM), so it can't be saved."),
    ("blocked", ["not a bot", "http error 429", "too many requests", "rate-limit", "rate limit",
                 "no playable formats", "requested format is not available", "po token",
                 "failed to extract any player response", "unable to download api page",
                 "redirected to the login page"],
     "The platform is limiting downloads from our server right now. Try again later, or use the desktop app, which downloads from your own connection."),
    ("region", ["not available in your country", "geo restrict", "geo-restrict", "blocked it in your country",
                "not available from your location", "available in your country"],
     "This post isn't available in the server's region."),
    ("private", ["private video", "this video is private", "account is private", "is private"],
     "This post is private. Saathvan only saves public posts."),
    ("login", ["sign in to confirm your age", "login required", "requires authentication", "login_required",
               "use --cookies", "authorization required", "members-only", "join this channel", "log in"],
     "This post needs a signed-in account, so the website can't save it. The desktop app can use your own browser sign-in."),
    ("removed", ["video unavailable", "has been removed", "no longer available", "does not exist", "http error 404",
                 "404 not found", "page not found", "post is unavailable", "content isn't available"],
     "This post was removed or the link is wrong."),
    ("too_large", ["file is larger than max-filesize", "larger than max-filesize", "max-filesize"],
     "This file is too large for the website. Pick a lower quality, or use the desktop app."),
    ("unsupported", ["unsupported url", "no video formats found", "no media found", "is not a valid url"],
     "Saathvan couldn't find anything to save in this post."),
    ("live", ["is live", "live event will begin", "premieres in"],
     "Live streams and premieres can't be saved until they've finished."),
]


def friendly(raw: str) -> tuple[str, str]:
    """(kind, message) for an engine error string."""
    text = raw or ""
    errors = [l for l in text.splitlines() if "ERROR" in l or "[error]" in l]
    lower = ("\n".join(errors) if errors else text).lower()
    for kind, needles, message in _RULES:
        if any(n in lower for n in needles):
            return kind, message
    return "unknown", "Something went wrong while fetching this post. Try again in a moment."


def detail(raw: str) -> str:
    """A short technical detail, with local paths removed."""
    line = next((l for l in (raw or "").splitlines() if "ERROR" in l), (raw or "").strip().splitlines()[-1:] or [""])
    line = line if isinstance(line, str) else line[0]
    return re.sub(r"(/[\w.\-]+){2,}", "…", line)[:300]
