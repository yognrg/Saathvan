from app.engines import _from_ytdlp, _video_format
from app.urls import Link

LINK = Link("https://www.youtube.com/watch?v=abc", "youtube", "YouTube")


def fmt(height, width, size, vcodec="avc1", acodec="none", ext="mp4"):
    return {"height": height, "width": width, "filesize": size, "vcodec": vcodec, "acodec": acodec, "ext": ext}


def test_youtube_like_post():
    info = {
        "title": "A video",
        "uploader": "Someone",
        "duration": 754,
        "width": 3840,
        "height": 2160,
        "thumbnail": "https://i.ytimg.com/vi/abc/maxresdefault.jpg",
        "subtitles": {"en": [{}], "hi": [{}], "live_chat": [{}]},
        "formats": [
            fmt(None, None, 3_000_000, vcodec="none", acodec="mp4a", ext="m4a"),
            fmt(2160, 3840, 400_000_000),
            fmt(1080, 1920, 90_000_000),
            fmt(1080, 1920, 80_000_000, vcodec="vp9", ext="webm"),
            fmt(720, 1280, 40_000_000),
            fmt(360, 640, 10_000_000),
        ],
    }
    post = _from_ytdlp(info, LINK)
    kinds = [i["kind"] for i in post["items"]]
    assert kinds == ["video", "audio", "thumbnail", "subtitles"]
    video = post["items"][0]
    assert [q["label"] for q in video["qualities"]] == ["4K", "1080p HD", "720p", "360p"]
    assert video["qualities"][1] == {"id": "1080", "label": "1080p HD", "sizeBytes": 93_000_000}
    assert video["detail"] == "12:34 · 3840×2160"
    assert post["items"][3]["languages"] == ["en", "hi"]


def test_vertical_video_named_by_short_side():
    info = {"title": "Short", "formats": [fmt(1920, 1080, 20_000_000, acodec="mp4a"), fmt(1280, 720, 9_000_000, acodec="mp4a")]}
    video = _from_ytdlp(info, LINK)["items"][0]
    assert [(q["id"], q["label"]) for q in video["qualities"]] == [("1920", "1080p HD"), ("1280", "720p")]


def test_audio_only_post():
    info = {"title": "Song", "formats": [fmt(None, None, 4_000_000, vcodec="none", acodec="opus", ext="webm")]}
    assert [i["kind"] for i in _from_ytdlp(info, LINK)["items"]] == ["audio"]


def test_video_format_prefers_mp4_and_caps_height():
    f = _video_format("720")
    assert f.startswith("bv*[height<=720][ext=mp4]+ba[ext=m4a]/")
    assert _video_format(None).startswith("bv*[height<=1080]")


def test_youtube_without_formats_is_reported_as_blocked(monkeypatch):
    """YouTube sometimes gives a server only storyboard images. Say so, and don't try gallery-dl."""
    import pytest

    from app import engines, errors

    engines.clear_cache()
    info = {"title": "A video", "thumbnail": "https://i.ytimg.com/x.jpg",
            "formats": [{"format_id": "sb0", "ext": "mhtml", "vcodec": "none", "acodec": "none", "height": 90, "width": 160}]}

    class FakeYDL:
        def __init__(self, opts):
            assert opts["ignore_no_formats_error"] is True
        def __enter__(self):
            return self
        def __exit__(self, *a):
            pass
        def extract_info(self, url, download=False):
            return info
        sanitize_info = staticmethod(lambda i: i)

    monkeypatch.setattr(engines.yt_dlp, "YoutubeDL", FakeYDL)
    monkeypatch.setattr(engines, "_from_gallery_dl", lambda link: pytest.fail("gallery-dl was tried for YouTube"))
    with pytest.raises(engines.EngineError) as e:
        engines.probe(LINK)
    assert errors.friendly(str(e.value))[0] == "blocked"


def test_requested_format_error_is_blocked():
    from app import errors

    assert errors.friendly("ERROR: [youtube] abc: Requested format is not available")[0] == "blocked"


def test_refusing_platform_answers_at_once(monkeypatch):
    """After YouTube refuses the server, the next YouTube preview fails without asking it again."""
    import pytest

    from app import engines, errors

    engines.clear_cache()
    calls = []

    class RefusingYDL:
        def __init__(self, opts):
            assert opts["extractor_retries"] == 0
            self.log = opts["logger"]
        def __enter__(self):
            return self
        def __exit__(self, *a):
            pass
        def extract_info(self, url, download=False):
            calls.append(url)
            self.log.error("ERROR: [youtube] abc: Failed to extract any player response")
            raise engines.yt_dlp.utils.DownloadError("failed")

    monkeypatch.setattr(engines.yt_dlp, "YoutubeDL", RefusingYDL)
    other = Link("https://www.youtube.com/watch?v=def", "youtube", "YouTube")
    for link in (LINK, other):
        with pytest.raises(engines.EngineError) as e:
            engines.probe(link)
        assert errors.friendly(str(e.value))[0] == "blocked"
    assert calls == [LINK.url]

    # Other platforms are still asked.
    pin = Link("https://www.pinterest.com/pin/1/", "pinterest", "Pinterest")
    monkeypatch.setattr(engines, "_from_gallery_dl", lambda link: {"items": [{"id": "photo-1"}]})
    assert engines.probe(pin)["items"]
    engines.clear_cache()
