import pytest

from app import config, urls
from app.urls import LinkError, parse_link

_real_is_public = urls._is_public


@pytest.fixture(autouse=True)
def public_dns(monkeypatch):
    # Unit tests don't depend on DNS; resolution is tested separately below.
    monkeypatch.setattr(config, "TEST_MODE", False)
    monkeypatch.setattr(urls, "_is_public", lambda host: True)


@pytest.mark.parametrize(
    "text, platform",
    [
        ("https://www.youtube.com/watch?v=abc123", "youtube"),
        ("look at this youtu.be/abc123 !", "youtube"),
        ("https://m.youtube.com/shorts/abc", "youtube"),
        ("https://www.instagram.com/p/abc/", "instagram"),
        ("https://x.com/user/status/1", "x"),
        ("https://twitter.com/user/status/1", "x"),
        ("https://in.pinterest.com/pin/1/", "pinterest"),
        ("https://pin.it/abc", "pinterest"),
        ("https://www.reddit.com/r/a/comments/b/c/", "reddit"),
        ("https://vimeo.com/123", "vimeo"),
    ],
)
def test_supported_platforms(text, platform):
    assert parse_link(text).platform == platform


@pytest.mark.parametrize(
    "text",
    [
        "",
        "not a link",
        "https://example.com/video.mp4",
        "http://169.254.169.254/latest/meta-data/",
        "http://localhost:8000/",
        "https://youtube.com.evil.example/watch",
        "https://notyoutube.com/watch?v=1",
        "https://user:pass@youtube.com/watch?v=1",
        "https://youtube.com:8443/watch?v=1",
    ],
)
def test_rejected(text):
    with pytest.raises(LinkError):
        parse_link(text)


def test_private_address_rejected(monkeypatch):
    monkeypatch.setattr(urls, "_is_public", lambda host: False)
    with pytest.raises(LinkError, match="public website"):
        parse_link("https://www.youtube.com/watch?v=1")


def test_is_public_checks_every_address(monkeypatch):
    fake = lambda host, port: [(2, 1, 6, "", ("142.250.0.1", 0)), (2, 1, 6, "", ("10.0.0.5", 0))]
    monkeypatch.setattr(urls.socket, "getaddrinfo", fake)
    assert _real_is_public("youtube.com") is False
    monkeypatch.setattr(urls.socket, "getaddrinfo", lambda h, p: [(2, 1, 6, "", ("142.250.0.1", 0))])
    assert _real_is_public("youtube.com") is True


def test_test_mode_allows_local_pages(monkeypatch):
    monkeypatch.setattr(config, "TEST_MODE", True)
    assert parse_link("http://127.0.0.1:8000/clip.mp4").platform == "other"
