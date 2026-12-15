"""End to end through the HTTP API with the real engines and FFmpeg.

A local web server serves a short FFmpeg-made clip. Test mode allows that
local address; production never does (see test_production_rejects_local).
"""

import functools
import http.server
import shutil
import subprocess
import threading
import time

import pytest
from fastapi.testclient import TestClient

from app import config, engines, main

pytestmark = pytest.mark.skipif(not shutil.which("ffmpeg"), reason="needs ffmpeg")


@pytest.fixture(scope="module")
def media_server(tmp_path_factory):
    root = tmp_path_factory.mktemp("media")
    subprocess.run(
        ["ffmpeg", "-loglevel", "error", "-f", "lavfi", "-i", "testsrc=size=320x240:rate=10", "-f", "lavfi",
         "-i", "sine=frequency=440", "-t", "2", "-c:v", "libx264", "-pix_fmt", "yuv420p", "-c:a", "aac",
         "-shortest", str(root / "clip.mp4")],
        check=True,
    )
    handler = functools.partial(http.server.SimpleHTTPRequestHandler, directory=str(root))
    handler.log_message = lambda *a: None
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    yield f"http://127.0.0.1:{server.server_port}"
    server.shutdown()


@pytest.fixture
def client(monkeypatch):
    monkeypatch.setattr(config, "TEST_MODE", True)
    monkeypatch.setattr(config, "PROBES_PER_MINUTE", 100)
    main._probe_times.clear()
    engines.clear_cache()
    with TestClient(main.app) as c:
        yield c


def wait_for(client, job_id, timeout=60):
    end = time.time() + timeout
    while time.time() < end:
        job = client.get(f"/api/downloads/{job_id}").json()
        if job["state"] in ("done", "error"):
            return job
        time.sleep(0.2)
    raise AssertionError("download did not finish")


def test_health(client):
    assert client.get("/health").json() == {"ok": True}


def test_probe_and_download_video_and_audio(client, media_server):
    url = f"{media_server}/clip.mp4"
    r = client.post("/api/probe", json={"url": url})
    assert r.status_code == 200, r.text
    post = r.json()
    kinds = {i["kind"] for i in post["items"]}
    assert {"video", "audio"} <= kinds

    for item, fmt, ext in [("video", None, ".mp4"), ("audio", "mp3", ".mp3")]:
        r = client.post("/api/downloads", json={"url": url, "item": item, "format": fmt})
        assert r.status_code == 200, r.text
        job = wait_for(client, r.json()["id"])
        assert job["state"] == "done", job
        assert job["files"][0]["name"].endswith(ext)
        f = client.get(f"/api/downloads/{job['id']}/file")
        assert f.status_code == 200
        assert "attachment" in f.headers["content-disposition"]
        assert len(f.content) == job["files"][0]["size"] > 1000


def test_one_download_at_a_time_per_visitor(client, media_server, monkeypatch):
    monkeypatch.setattr(config, "MAX_JOBS_PER_IP", 1)
    url = f"{media_server}/clip.mp4"
    first = client.post("/api/downloads", json={"url": url, "item": "audio", "format": "mp3"})
    second = client.post("/api/downloads", json={"url": url, "item": "audio", "format": "mp3"})
    assert first.status_code == 200
    assert second.status_code == 429
    wait_for(client, first.json()["id"])


def test_missing_post_is_explained(client, media_server):
    r = client.post("/api/probe", json={"url": f"{media_server}/missing.mp4"})
    assert r.status_code == 422
    assert r.json()["detail"]["kind"] == "removed"


def test_production_rejects_local(client, media_server, monkeypatch):
    monkeypatch.setattr(config, "TEST_MODE", False)
    r = client.post("/api/probe", json={"url": f"{media_server}/clip.mp4"})
    assert r.status_code == 400
    r = client.post("/api/downloads", json={"url": f"{media_server}/clip.mp4", "item": "video"})
    assert r.status_code == 400


def test_rate_limit(client, monkeypatch):
    monkeypatch.setattr(config, "PROBES_PER_MINUTE", 2)
    codes = [client.post("/api/probe", json={"url": "nope"}).status_code for _ in range(3)]
    assert codes == [400, 400, 429]


def test_fake_forwarded_for_does_not_reset_limit(client, monkeypatch):
    monkeypatch.setattr(config, "PROBES_PER_MINUTE", 2)
    codes = [
        client.post(
            "/api/probe",
            json={"url": "nope"},
            headers={"True-Client-IP": "203.0.113.7", "X-Forwarded-For": f"198.51.100.{i}, 10.0.0.1"},
        ).status_code
        for i in range(3)
    ]
    assert codes == [400, 400, 429]


def test_client_ip_ignores_visitor_part_of_forwarded_for():
    from starlette.requests import Request

    def ip(headers):
        raw = [(k.lower().encode(), v.encode()) for k, v in headers.items()]
        return main.client_ip(Request({"type": "http", "headers": raw, "client": ("10.1.1.1", 5000)}))

    assert ip({"True-Client-IP": "203.0.113.7", "X-Forwarded-For": "1.2.3.4"}) == "203.0.113.7"
    assert ip({"X-Forwarded-For": "1.2.3.4, 203.0.113.7"}) == "203.0.113.7"
    assert ip({}) == "10.1.1.1"


def test_probe_table_forgets_idle_visitors(monkeypatch):
    main._probe_times.clear()
    for i in range(1001):
        main._probe_times[f"old-{i}"].append(0.0)
    main._rate_limit("new")
    assert list(main._probe_times) == ["new"]


def test_expired_file(client):
    assert client.get("/api/downloads/nope/file").status_code == 404


def test_download_reuses_preview(client, media_server, monkeypatch):
    """A download right after a preview doesn't ask the platform again."""
    url = f"{media_server}/clip.mp4"
    assert client.post("/api/probe", json={"url": url}).status_code == 200

    calls = []
    real = engines.yt_dlp.YoutubeDL.extract_info
    monkeypatch.setattr(engines.yt_dlp.YoutubeDL, "extract_info", lambda self, *a, **k: calls.append(a) or real(self, *a, **k))

    # A second preview comes from memory.
    assert client.post("/api/probe", json={"url": url}).status_code == 200
    r = client.post("/api/downloads", json={"url": url, "item": "video"})
    job = wait_for(client, r.json()["id"])
    assert job["state"] == "done", job
    assert calls == []


def test_expired_preview_falls_back(client, media_server):
    """If the links in a remembered preview no longer work, the download asks again."""
    url = f"{media_server}/clip.mp4"
    assert client.post("/api/probe", json={"url": url}).status_code == 200
    _, result, info = engines._cache[url]
    info = dict(info, url=f"{media_server}/gone.mp4", formats=[dict(f, url=f"{media_server}/gone.mp4") for f in info.get("formats") or []])
    engines._cache[url] = (time.time(), result, info)
    r = client.post("/api/downloads", json={"url": url, "item": "video"})
    job = wait_for(client, r.json()["id"])
    assert job["state"] == "done", job
