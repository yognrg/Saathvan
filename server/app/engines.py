"""yt-dlp and gallery-dl, wrapped for the website.

A preview lists what a post offers (video in each quality, audio, thumbnail,
subtitles, photos). A download fetches one of those into a temporary folder.
"""

from __future__ import annotations

import copy
import json
import os
import shutil
import subprocess
import sys
import threading
import time
from collections import OrderedDict
from dataclasses import dataclass, field
from typing import Any, Callable

import yt_dlp

from . import config
from .urls import Link

QUALITY_STEPS = [2160, 1440, 1080, 720, 480, 360, 240, 144]
QUALITY_NAMES = {2160: "4K", 1440: "1440p", 1080: "1080p HD", 720: "720p", 480: "480p", 360: "360p", 240: "240p", 144: "144p"}
AUDIO_FORMATS = ["mp3", "m4a"]
SUBTITLE_FORMATS = ["srt", "vtt"]
MAX_PHOTOS = 40


class EngineError(Exception):
    """An engine failed. str(self) is the engine's own message."""


def _base_options() -> dict[str, Any]:
    opts: dict[str, Any] = {
        "quiet": True,
        "no_warnings": True,
        "noprogress": True,
        "noplaylist": True,
        "socket_timeout": 20,
        "retries": 3,
        "cachedir": config.CACHE_DIR,
        # Never fall back to treating an arbitrary page as a video source.
        "allowed_extractors": ["default"] if config.TEST_MODE else ["default", "-generic"],
    }
    if config.COOKIES_FILE:
        opts["cookiefile"] = config.COOKIES_FILE
    return opts


class _Logger:
    """Collects error text so it can be explained to people."""

    def __init__(self) -> None:
        self.lines: list[str] = []

    def debug(self, msg: str) -> None:
        pass

    def info(self, msg: str) -> None:
        pass

    def warning(self, msg: str) -> None:
        pass

    def error(self, msg: str) -> None:
        self.lines.append(msg)


def warm_up() -> None:
    """Load the extractors people use most, so the first preview doesn't pay for it."""
    from yt_dlp.extractor import get_info_extractor

    for name in ("Youtube", "Instagram", "Twitter", "Facebook", "Reddit", "Vimeo", "TikTok"):
        try:
            get_info_extractor(name)
        except Exception:
            pass
    with yt_dlp.YoutubeDL(_base_options()):
        pass


# ---------- Preview cache ----------

_MAX_CACHED = 64
_cache: "OrderedDict[str, tuple[float, dict[str, Any], dict[str, Any] | None]]" = OrderedDict()
_cache_lock = threading.Lock()


def _remember(url: str, result: dict[str, Any], info: dict[str, Any] | None) -> None:
    with _cache_lock:
        _cache[url] = (time.time(), result, info)
        _cache.move_to_end(url)
        while len(_cache) > _MAX_CACHED:
            _cache.popitem(last=False)


def _recall(url: str) -> tuple[dict[str, Any], dict[str, Any] | None] | None:
    with _cache_lock:
        entry = _cache.get(url)
        if not entry:
            return None
        at, result, info = entry
        if time.time() - at > config.PREVIEW_CACHE_MINUTES * 60:
            del _cache[url]
            return None
        return result, info


def clear_cache() -> None:
    with _cache_lock:
        _cache.clear()
        _refused.clear()


# ---------- Platforms refusing the server ----------

# When a platform refuses the server's address (YouTube and Instagram do this
# to datacenters), asking again a minute later fails the same way, only
# slowly. Remember the refusal for a few minutes and answer at once.
_refused: dict[str, tuple[float, str]] = {}


def _refusal(platform: str) -> str | None:
    with _cache_lock:
        entry = _refused.get(platform)
        if not entry:
            return None
        at, message = entry
        if time.time() - at > config.REFUSED_MINUTES * 60:
            del _refused[platform]
            return None
        return message


def _note_refusal(platform: str, message: str) -> None:
    from .errors import friendly

    if friendly(message)[0] == "blocked":
        with _cache_lock:
            _refused[platform] = (time.time(), message)


# ---------- Preview ----------


def _size(f: dict[str, Any]) -> int | None:
    v = f.get("filesize") or f.get("filesize_approx")
    return int(v) if v else None


def _quality_label(short_side: int) -> str:
    for step in QUALITY_STEPS:
        if short_side >= step * 0.9:
            return QUALITY_NAMES[step]
    return f"{short_side}p"


def _video_options(info: dict[str, Any]) -> list[dict[str, Any]]:
    """One choice per resolution, named by the short side (so a vertical 1080x1920 video is 1080p)."""
    formats = info.get("formats") or [info]
    videos = [f for f in formats if _has(f, "vcodec") and f.get("height")]
    audios = [f for f in formats if not _has(f, "vcodec") and _has(f, "acodec")]
    best_audio = max((_size(a) or 0 for a in audios), default=0)
    qualities: list[dict[str, Any]] = []
    for f in sorted(videos, key=lambda f: int(f["height"]), reverse=True):
        height = int(f["height"])
        width = int(f["width"]) if f.get("width") else None
        label = _quality_label(min(width, height) if width else height)
        if any(q["label"] == label for q in qualities):
            continue
        same = [_size(g) for g in videos if int(g["height"]) == height]
        size = max((s for s in same if s), default=None)
        # The id is the real height, which is what yt-dlp's format filter uses.
        qualities.append({"id": str(height), "label": label, "sizeBytes": (size + best_audio) if size else None})
    return qualities


def _from_ytdlp(info: dict[str, Any], link: Link) -> dict[str, Any]:
    items: list[dict[str, Any]] = []
    formats = info.get("formats") or [info]
    has_video = any(_has(f, "vcodec") for f in formats)
    has_audio = any(_has(f, "acodec") for f in formats)

    if has_video:
        qualities = _video_options(info)
        dims = f"{info.get('width')}×{info.get('height')}" if info.get("width") and info.get("height") else None
        items.append({
            "id": "video",
            "kind": "video",
            "label": "Video",
            "detail": " · ".join(x for x in [_duration(info.get("duration")), dims] if x),
            "formats": ["mp4"],
            "qualities": qualities,
        })
    if has_audio:
        items.append({
            "id": "audio",
            "kind": "audio",
            "label": "Audio only",
            "detail": _duration(info.get("duration")) or "",
            "formats": AUDIO_FORMATS,
            "qualities": [],
        })
    if info.get("thumbnail") or info.get("thumbnails"):
        items.append({"id": "thumbnail", "kind": "thumbnail", "label": "Thumbnail", "detail": "JPG", "formats": ["jpg"], "qualities": []})
    langs = sorted((info.get("subtitles") or {}).keys() - {"live_chat"})
    if langs:
        items.append({
            "id": "subtitles",
            "kind": "subtitles",
            "label": "Subtitles",
            "detail": f"{len(langs)} language{'s' if len(langs) != 1 else ''}",
            "formats": SUBTITLE_FORMATS,
            "qualities": [],
            "languages": langs,
        })
    return {
        "url": link.url,
        "platform": link.platform,
        "platformName": link.platform_name,
        "title": info.get("title") or "Untitled",
        "creator": info.get("uploader") or info.get("channel") or info.get("creator"),
        "thumbnail": info.get("thumbnail"),
        "duration": info.get("duration"),
        "engine": "yt-dlp",
        "items": items,
    }


VIDEO_CONTAINERS = {"mp4", "m4v", "webm", "mov", "mkv"}
AUDIO_CONTAINERS = {"mp3", "m4a", "aac", "opus", "ogg", "wav", "flac"}


def _has(f: dict[str, Any], key: str) -> bool:
    """Whether a format has video (vcodec) or audio (acodec).

    Direct files often report no codecs; then guess from the container, as the
    desktop app does: video containers usually carry sound too.
    """
    codec = f.get(key)
    if codec not in (None, "none"):
        return True
    if codec == "none":
        return False
    ext = (f.get("ext") or "").lower()
    return ext in VIDEO_CONTAINERS if key == "vcodec" else ext in VIDEO_CONTAINERS | AUDIO_CONTAINERS


def _duration(seconds: Any) -> str | None:
    if not seconds:
        return None
    s = int(seconds)
    h, m, sec = s // 3600, (s % 3600) // 60, s % 60
    return f"{h}:{m:02d}:{sec:02d}" if h else f"{m}:{sec:02d}"


def _gallery_dl() -> list[str]:
    exe = shutil.which("gallery-dl")
    return [exe] if exe else [sys.executable, "-m", "gallery_dl"]


def _gallery_args() -> list[str]:
    args = ["--no-mtime"]
    if config.COOKIES_FILE:
        args += ["--cookies", config.COOKIES_FILE]
    return args


def _from_gallery_dl(link: Link) -> dict[str, Any]:
    proc = subprocess.run(
        [*_gallery_dl(), *_gallery_args(), "--dump-json", "--range", f"1-{MAX_PHOTOS}", link.url],
        capture_output=True, text=True, timeout=config.PROBE_TIMEOUT,
    )
    try:
        messages = json.loads(proc.stdout or "[]")
    except json.JSONDecodeError:
        messages = []
    urls = [m for m in messages if isinstance(m, list) and len(m) >= 3 and m[0] == 3]
    if not urls:
        raise EngineError(proc.stderr or "No media found")
    first = urls[0][2] if isinstance(urls[0][2], dict) else {}
    items = []
    for i, m in enumerate(urls, start=1):
        meta = m[2] if isinstance(m[2], dict) else {}
        ext = (meta.get("extension") or "jpg").lower()
        kind = "video" if ext in ("mp4", "webm", "mov") else "gif" if ext == "gif" else "image"
        dims = f"{meta.get('width')}×{meta.get('height')}" if meta.get("width") and meta.get("height") else ""
        items.append({
            "id": f"photo-{i}",
            "kind": kind,
            "label": f"{'Video' if kind == 'video' else 'Photo'} {i}" if len(urls) > 1 else ("Video" if kind == "video" else "Photo"),
            "detail": " · ".join(x for x in [ext.upper(), dims] if x),
            "formats": [ext],
            "qualities": [],
            "preview": m[1] if kind == "image" else None,
            "index": i,
        })
    title = first.get("description") or first.get("content") or first.get("title") or "Post"
    return {
        "url": link.url,
        "platform": link.platform,
        "platformName": link.platform_name,
        "title": " ".join(str(title).split())[:140] or "Post",
        "creator": _gallery_creator(first),
        "thumbnail": next((it["preview"] for it in items if it.get("preview")), None),
        "duration": None,
        "engine": "gallery-dl",
        "items": items,
    }


def _gallery_creator(meta: dict[str, Any]) -> str | None:
    for key in ("username", "author", "user", "uploader"):
        v = meta.get(key)
        if isinstance(v, dict):
            v = v.get("name") or v.get("username") or v.get("nick")
        if isinstance(v, str) and v:
            return v
    return None


# Sites gallery-dl can't read, so only yt-dlp is tried.
VIDEO_ONLY = {"youtube", "vimeo", "twitch", "soundcloud"}
GALLERY_FIRST = {"instagram", "pinterest", "threads", "tumblr", "x", "reddit"}


def probe(link: Link) -> dict[str, Any]:
    """Everything the post offers. Raises EngineError with the engine's message."""
    cached = _recall(link.url)
    if cached:
        return copy.deepcopy(cached[0])
    refused = _refusal(link.platform)
    if refused:
        raise EngineError(refused)
    errors: list[str] = []
    order: list[Callable[[], dict[str, Any]]] = []

    def via_ytdlp() -> dict[str, Any]:
        log = _Logger()
        try:
            # A preview lists formats; it must not fail just because none of
            # them suits the default download choice.
            opts = {**_base_options(), "skip_download": True, "logger": log, "ignore_no_formats_error": True}
            if link.platform in VIDEO_ONLY:
                # A refusal doesn't change on retry; retrying only made people
                # wait about 25 seconds for the error.
                opts["extractor_retries"] = 0
            with yt_dlp.YoutubeDL(opts) as ydl:
                info = ydl.extract_info(link.url, download=False)
        except yt_dlp.utils.DownloadError as e:
            raise EngineError("\n".join(log.lines) or str(e)) from None
        if not info:
            raise EngineError("No media found")
        result = _from_ytdlp(info, link)
        if link.platform in VIDEO_ONLY and not any(i["kind"] in ("video", "audio") for i in result["items"]):
            # YouTube does this to servers it suspects: the page loads, but
            # with no video or sound to download.
            raise EngineError("ERROR: the platform returned no playable formats to the server")
        if not result["items"]:
            raise EngineError("No media found")
        _remember(link.url, result, ydl.sanitize_info(info))
        return result

    def via_gallery() -> dict[str, Any]:
        result = _from_gallery_dl(link)
        _remember(link.url, result, None)
        return result

    if link.platform in VIDEO_ONLY:
        order = [via_ytdlp]  # gallery-dl doesn't handle these sites.
    elif link.platform in GALLERY_FIRST:
        order = [via_gallery, via_ytdlp]
    else:
        order = [via_ytdlp, via_gallery]
    for attempt in order:
        try:
            return copy.deepcopy(attempt())
        except EngineError as e:
            errors.append(str(e))
            # A removed or private post won't appear with the other engine.
            low = str(e).lower()
            if any(k in low for k in ("private", "404", "removed", "does not exist", "unavailable", "not a bot")):
                break
        except subprocess.TimeoutExpired:
            errors.append("Timed out")
    message = "\n".join(errors)
    _note_refusal(link.platform, message)
    raise EngineError(message)


# ---------- Download ----------


@dataclass
class Choice:
    item: str  # video, audio, thumbnail, subtitles or photo-N
    format: str | None = None
    quality: str | None = None
    language: str | None = None


@dataclass
class Progress:
    fraction: float | None = None
    note: str = ""
    files: list[str] = field(default_factory=list)


def _video_format(quality: str | None) -> str:
    h = int(quality) if quality and quality.isdigit() else 1080
    return (
        f"bv*[height<={h}][ext=mp4]+ba[ext=m4a]/"
        f"bv*[height<={h}]+ba/"
        f"b[height<={h}]/b"
    )


def download(link: Link, choice: Choice, folder: str, on_progress: Callable[[Progress], None]) -> list[str]:
    """Download one item into folder and return the saved file paths."""
    if choice.item.startswith("photo-"):
        return _download_photo(link, choice, folder)

    log = _Logger()
    progress = Progress()

    def hook(d: dict[str, Any]) -> None:
        if d.get("status") == "downloading":
            total = d.get("total_bytes") or d.get("total_bytes_estimate")
            done = d.get("downloaded_bytes") or 0
            progress.fraction = min(done / total, 1.0) if total else None
            progress.note = "Downloading"
            on_progress(progress)
        elif d.get("status") == "finished":
            progress.fraction = 1.0
            progress.note = "Processing"
            on_progress(progress)

    opts: dict[str, Any] = {
        **_base_options(),
        "logger": log,
        "outtmpl": os.path.join(folder, "%(title).120B [%(id)s].%(ext)s"),
        "restrictfilenames": False,
        "windowsfilenames": True,
        "progress_hooks": [hook],
        "max_filesize": config.MAX_FILESIZE_MB * 1024 * 1024,
        "overwrites": True,
    }
    if choice.item == "video":
        opts.update({"format": _video_format(choice.quality), "merge_output_format": "mp4"})
    elif choice.item == "audio":
        fmt = choice.format if choice.format in AUDIO_FORMATS else "mp3"
        opts.update({
            "format": "ba[ext=m4a]/ba/b" if fmt == "m4a" else "ba/b",
            "postprocessors": [{"key": "FFmpegExtractAudio", "preferredcodec": fmt, "preferredquality": "0" if fmt == "m4a" else "192"}],
        })
    elif choice.item == "thumbnail":
        opts.update({
            "skip_download": True,
            "writethumbnail": True,
            "postprocessors": [{"key": "FFmpegThumbnailsConvertor", "format": "jpg", "when": "before_dl"}],
        })
    elif choice.item == "subtitles":
        fmt = choice.format if choice.format in SUBTITLE_FORMATS else "srt"
        opts.update({
            "skip_download": True,
            "writesubtitles": True,
            "subtitleslangs": [choice.language or "en"],
            "postprocessors": [{"key": "FFmpegSubtitlesConvertor", "format": fmt, "when": "before_dl"}],
        })
    else:
        raise EngineError("Unknown item")

    cached = _recall(link.url)
    info = cached[1] if cached else None
    try:
        if info is not None:
            # Reuse the preview: no second round trip to the platform.
            try:
                with yt_dlp.YoutubeDL(opts) as ydl:
                    ydl.process_ie_result(copy.deepcopy(info), download=True)
            except yt_dlp.utils.DownloadError:
                # The links in the preview may have expired; ask again.
                log.lines.clear()
                _clear_folder(folder)
                info = None
        if info is None:
            with yt_dlp.YoutubeDL(opts) as ydl:
                ydl.extract_info(link.url, download=True)
    except yt_dlp.utils.DownloadError as e:
        raise EngineError("\n".join(log.lines) or str(e)) from None

    files = _files_in(folder)
    if not files:
        # yt-dlp skips files over max_filesize without failing.
        raise EngineError("\n".join(log.lines) or "File is larger than max-filesize, or nothing was saved")
    return files


def _clear_folder(folder: str) -> None:
    for name in os.listdir(folder):
        path = os.path.join(folder, name)
        if os.path.isfile(path):
            os.remove(path)


def _download_photo(link: Link, choice: Choice, folder: str) -> list[str]:
    try:
        index = int(choice.item.split("-", 1)[1])
    except ValueError:
        raise EngineError("Unknown item") from None
    proc = subprocess.run(
        [*_gallery_dl(), *_gallery_args(), "--range", str(index), "-D", folder,
         "--filesize-max", f"{config.MAX_FILESIZE_MB}M", link.url],
        capture_output=True, text=True, timeout=300,
    )
    files = _files_in(folder)
    if proc.returncode != 0 and not files:
        raise EngineError(proc.stderr or "No media found")
    if not files:
        raise EngineError("No media found")
    return files


def _files_in(folder: str) -> list[str]:
    out = []
    for name in sorted(os.listdir(folder)):
        path = os.path.join(folder, name)
        if os.path.isfile(path) and not name.endswith((".part", ".ytdl", ".temp")):
            out.append(path)
    return out
