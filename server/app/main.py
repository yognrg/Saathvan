"""Saathvan download server: preview a public post, then download one item."""

from __future__ import annotations

import asyncio
import os
import shutil
import time
from collections import defaultdict, deque
from contextlib import asynccontextmanager
from urllib.parse import quote

from fastapi import FastAPI, HTTPException, Request
from fastapi.middleware.cors import CORSMiddleware
from fastapi.responses import FileResponse, JSONResponse
from pydantic import BaseModel, Field

from . import config, engines, errors
from .jobs import ROOT, Busy, jobs
from .urls import LinkError, parse_link


@asynccontextmanager
async def lifespan(app: FastAPI):
    # Files from a previous run are never served again.
    shutil.rmtree(ROOT, ignore_errors=True)
    os.makedirs(ROOT, exist_ok=True)
    os.makedirs(config.CACHE_DIR, exist_ok=True)
    await asyncio.to_thread(engines.warm_up)
    task = asyncio.create_task(jobs.sweeper())
    yield
    task.cancel()


app = FastAPI(title="Saathvan API", docs_url=None, redoc_url=None, lifespan=lifespan)
app.add_middleware(
    CORSMiddleware,
    allow_origins=config.ALLOWED_ORIGINS,
    allow_methods=["GET", "POST"],
    allow_headers=["Content-Type"],
    expose_headers=["Content-Disposition"],
    max_age=600,
)


def client_ip(request: Request) -> str:
    # Cloudflare, in front of Render, sets True-Client-IP and replaces any copy the visitor sends.
    ip = request.headers.get("true-client-ip", "").strip()
    if ip:
        return ip
    # Render appends to an X-Forwarded-For the visitor sent, so only the last entry was added by a proxy.
    # It may be a proxy's own address, which makes visitors share a limit rather than escape it.
    forwarded = request.headers.get("x-forwarded-for", "")
    return forwarded.split(",")[-1].strip() or (request.client.host if request.client else "unknown")


_probe_times: dict[str, deque] = defaultdict(deque)


def _rate_limit(ip: str) -> None:
    now = time.time()
    if len(_probe_times) > 1000:
        # Forget visitors with no preview in the last minute, so the table can't grow forever.
        for key in [k for k, q in _probe_times.items() if not q or q[-1] < now - 60]:
            del _probe_times[key]
    q = _probe_times[ip]
    while q and q[0] < now - 60:
        q.popleft()
    if len(q) >= config.PROBES_PER_MINUTE:
        raise HTTPException(429, detail={"kind": "busy", "message": "Too many previews in a minute. Wait a moment and try again."})
    q.append(now)


class ProbeIn(BaseModel):
    url: str = Field(max_length=2048)


class DownloadIn(BaseModel):
    url: str = Field(max_length=2048)
    item: str = Field(max_length=32)
    format: str | None = Field(default=None, max_length=8)
    quality: str | None = Field(default=None, max_length=8)
    language: str | None = Field(default=None, max_length=24)


def _link_or_400(text: str):
    try:
        return parse_link(text)
    except LinkError as e:
        raise HTTPException(400, detail={"kind": "link", "message": str(e)}) from None


@app.get("/health")
def health() -> dict:
    return {"ok": True}


@app.get("/api/info")
def info() -> dict:
    import yt_dlp

    return {
        "maxFilesizeMb": config.MAX_FILESIZE_MB,
        "ytDlp": yt_dlp.version.__version__,
        "ffmpeg": bool(shutil.which("ffmpeg")),
        "deno": bool(shutil.which("deno")),
    }


@app.post("/api/probe")
async def probe(body: ProbeIn, request: Request) -> dict:
    _rate_limit(client_ip(request))
    link = _link_or_400(body.url)
    try:
        return await asyncio.wait_for(asyncio.to_thread(engines.probe, link), timeout=config.PROBE_TIMEOUT + 5)
    except asyncio.TimeoutError:
        raise HTTPException(504, detail={"kind": "timeout", "message": "The platform took too long to answer. Try again."}) from None
    except engines.EngineError as e:
        kind, message = errors.friendly(str(e))
        raise HTTPException(422, detail={"kind": kind, "message": message, "detail": errors.detail(str(e))}) from None


@app.post("/api/downloads")
async def start_download(body: DownloadIn, request: Request) -> dict:
    link = _link_or_400(body.url)
    choice = engines.Choice(item=body.item, format=body.format, quality=body.quality, language=body.language)
    if not (choice.item in ("video", "audio", "thumbnail", "subtitles") or choice.item.startswith("photo-")):
        raise HTTPException(400, detail={"kind": "item", "message": "Unknown item."})
    try:
        job = jobs.start(client_ip(request), link, choice)
    except Busy:
        raise HTTPException(429, detail={"kind": "busy", "message": "You already have a download running. Wait for it to finish."}) from None
    return job.public()


@app.get("/api/downloads/{job_id}")
def job_status(job_id: str) -> dict:
    job = jobs.get(job_id)
    if not job:
        raise HTTPException(404, detail={"kind": "gone", "message": "This download has expired. Start it again."})
    return job.public()


@app.get("/api/downloads/{job_id}/file")
def job_file(job_id: str, n: int = 0):
    job = jobs.get(job_id)
    if not job or job.state != "done" or not (0 <= n < len(job.files)) or not os.path.exists(job.files[n]):
        return JSONResponse({"detail": {"kind": "gone", "message": "This file has expired. Start the download again."}}, status_code=404)
    path = job.files[n]
    name = os.path.basename(path)
    ascii_name = name.encode("ascii", "ignore").decode() or "download"
    return FileResponse(
        path,
        headers={"Content-Disposition": f"attachment; filename=\"{ascii_name.replace(chr(34), '')}\"; filename*=UTF-8''{quote(name)}"},
    )
