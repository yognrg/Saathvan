"""Settings, read once from environment variables (set them in Render)."""

import os


def _int(name: str, default: int) -> int:
    try:
        return int(os.environ.get(name, default))
    except ValueError:
        return default


# Comma-separated origins allowed to call the API from a browser.
ALLOWED_ORIGINS = [o.strip() for o in os.environ.get("ALLOWED_ORIGINS", "http://localhost:3000").split(",") if o.strip()]

# Largest file the server will fetch, in megabytes.
MAX_FILESIZE_MB = _int("MAX_FILESIZE_MB", 500)

# Downloads running at once across all visitors, and per visitor.
MAX_ACTIVE_JOBS = _int("MAX_ACTIVE_JOBS", 2)
MAX_JOBS_PER_IP = _int("MAX_JOBS_PER_IP", 1)

# Previews each visitor may run per minute.
PROBES_PER_MINUTE = _int("PROBES_PER_MINUTE", 12)

# How long a finished file stays available, in minutes.
FILE_TTL_MINUTES = _int("FILE_TTL_MINUTES", 30)

# Seconds a preview may take before it is abandoned.
PROBE_TIMEOUT = _int("PROBE_TIMEOUT", 45)

# Where yt-dlp keeps YouTube's solved player code between requests. Without
# it every YouTube preview downloads and solves the player again (slow).
CACHE_DIR = os.environ.get("CACHE_DIR") or os.path.join(__import__("tempfile").gettempdir(), "saathvan-cache")

# How long a preview is remembered, in minutes. A download right after a
# preview reuses it instead of asking the platform again.
PREVIEW_CACHE_MINUTES = _int("PREVIEW_CACHE_MINUTES", 10)

# How long, in minutes, a platform that refused the server is not asked again.
REFUSED_MINUTES = _int("REFUSED_MINUTES", 5)

# Optional Netscape cookies file for yt-dlp (a Render secret file). Sign-in
# cookies can get an account blocked; use a spare account if at all.
COOKIES_FILE = os.environ.get("COOKIES_FILE") or None

# Test mode lets the end-to-end tests use a local web server. Never set it in
# production: it allows private network addresses and any web page.
TEST_MODE = os.environ.get("SAATHVAN_TEST_MODE") == "1"
