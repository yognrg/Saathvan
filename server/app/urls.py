"""Which links the server will fetch.

Only public pages on supported platforms are accepted. This keeps the server
from being used to reach internal addresses (server-side request forgery) or
to fetch arbitrary files from the web.
"""

from __future__ import annotations

import ipaddress
import re
import socket
from dataclasses import dataclass
from urllib.parse import urlsplit

from . import config

PLATFORMS: list[tuple[str, str, list[str]]] = [
    ("youtube", "YouTube", ["youtube.com", "youtu.be", "youtube-nocookie.com"]),
    ("instagram", "Instagram", ["instagram.com", "instagr.am"]),
    ("x", "X", ["x.com", "twitter.com"]),
    ("pinterest", "Pinterest", ["pin.it"]),
    ("facebook", "Facebook", ["facebook.com", "fb.watch", "fb.com"]),
    ("reddit", "Reddit", ["reddit.com", "redd.it"]),
    ("threads", "Threads", ["threads.net", "threads.com"]),
    ("linkedin", "LinkedIn", ["linkedin.com", "lnkd.in"]),
    ("vimeo", "Vimeo", ["vimeo.com"]),
    ("twitch", "Twitch", ["twitch.tv"]),
    ("soundcloud", "SoundCloud", ["soundcloud.com"]),
    ("tumblr", "Tumblr", ["tumblr.com"]),
    ("tiktok", "TikTok", ["tiktok.com"]),
]

_LINK = re.compile(r"https?://[^\s<>\"']+", re.I)
_BARE = re.compile(r"\b((?:[a-z0-9-]+\.)+[a-z]{2,}(?:/[^\s<>\"']*)?)", re.I)


class LinkError(ValueError):
    """The text is not a link the server will fetch. The message is shown to people."""


@dataclass(frozen=True)
class Link:
    url: str
    platform: str
    platform_name: str


def _host_is(host: str, domain: str) -> bool:
    return host == domain or host.endswith("." + domain)


def platform_for_host(host: str) -> tuple[str, str] | None:
    h = host.lower().rstrip(".")
    if "pinterest" in h.split("."):
        return ("pinterest", "Pinterest")
    for pid, name, domains in PLATFORMS:
        if any(_host_is(h, d) for d in domains):
            return (pid, name)
    return None


def _is_public(host: str) -> bool:
    """True when every address the host resolves to is a public one."""
    try:
        infos = socket.getaddrinfo(host, None)
    except OSError:
        return False
    for info in infos:
        ip = ipaddress.ip_address(info[4][0].split("%")[0])
        if not ip.is_global:
            return False
    return bool(infos)


def parse_link(text: str) -> Link:
    t = (text or "").strip()
    if len(t) > 2048:
        raise LinkError("That link is too long.")
    m = _LINK.search(t) or _BARE.search(t)
    if not m:
        raise LinkError("Paste a link to a public post, like a YouTube or Instagram link.")
    raw = m.group(0).rstrip(".,)]!?")
    if not re.match(r"https?://", raw, re.I):
        raw = "https://" + raw
    parts = urlsplit(raw)
    host = (parts.hostname or "").lower()
    if parts.scheme.lower() not in ("http", "https") or not host:
        raise LinkError("Paste a link that starts with http or https.")
    if parts.username or parts.password:
        raise LinkError("Links with a username or password aren't supported.")

    found = platform_for_host(host)
    if config.TEST_MODE and found is None:
        return Link(raw, "other", "Web page")
    if found is None:
        raise LinkError(
            "This site isn't supported on the website yet. Try YouTube, Instagram, X, Pinterest, Facebook, Reddit, "
            "Vimeo, SoundCloud and others, or use the desktop app."
        )
    if parts.port not in (None, 80, 443):
        raise LinkError("Links with an unusual port aren't supported.")
    if not config.TEST_MODE and not _is_public(host):
        raise LinkError("That link doesn't point to a public website.")
    return Link(raw, found[0], found[1])
