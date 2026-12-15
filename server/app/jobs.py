"""Download jobs: queued, run a few at a time, kept briefly, then deleted."""

from __future__ import annotations

import asyncio
import os
import shutil
import tempfile
import threading
import time
import uuid
from dataclasses import dataclass, field

from . import config, engines, errors
from .urls import Link

ROOT = os.path.join(tempfile.gettempdir(), "saathvan-jobs")


@dataclass
class Job:
    id: str
    ip: str
    link: Link
    choice: engines.Choice
    folder: str
    state: str = "queued"  # queued, running, done, error
    fraction: float | None = None
    note: str = "Waiting for a free slot"
    files: list[str] = field(default_factory=list)
    error: str | None = None
    error_kind: str | None = None
    created: float = field(default_factory=time.time)
    finished: float | None = None

    def public(self) -> dict:
        return {
            "id": self.id,
            "state": self.state,
            "progress": self.fraction,
            "note": self.note,
            "files": [{"name": os.path.basename(f), "size": os.path.getsize(f)} for f in self.files if os.path.exists(f)],
            "error": self.error,
            "errorKind": self.error_kind,
        }


class Busy(Exception):
    """The visitor already has a download running."""


class Jobs:
    def __init__(self) -> None:
        self._jobs: dict[str, Job] = {}
        self._lock = threading.Lock()
        self._slots: asyncio.Semaphore | None = None
        os.makedirs(ROOT, exist_ok=True)

    def _semaphore(self) -> asyncio.Semaphore:
        if self._slots is None:
            self._slots = asyncio.Semaphore(config.MAX_ACTIVE_JOBS)
        return self._slots

    def get(self, job_id: str) -> Job | None:
        return self._jobs.get(job_id)

    def start(self, ip: str, link: Link, choice: engines.Choice) -> Job:
        with self._lock:
            active = [j for j in self._jobs.values() if j.ip == ip and j.state in ("queued", "running")]
            if len(active) >= config.MAX_JOBS_PER_IP:
                raise Busy()
            job_id = uuid.uuid4().hex
            job = Job(job_id, ip, link, choice, os.path.join(ROOT, job_id))
            os.makedirs(job.folder, exist_ok=True)
            self._jobs[job_id] = job
        asyncio.get_running_loop().create_task(self._run(job))
        return job

    async def _run(self, job: Job) -> None:
        async with self._semaphore():
            job.state, job.note = "running", "Starting"

            def update(p: engines.Progress) -> None:
                job.fraction, job.note = p.fraction, p.note

            try:
                job.files = await asyncio.to_thread(engines.download, job.link, job.choice, job.folder, update)
                job.state, job.note, job.fraction = "done", "Ready", 1.0
            except engines.EngineError as e:
                job.error_kind, job.error = errors.friendly(str(e))
                job.state, job.note = "error", ""
            except Exception:  # noqa: BLE001 - report, never crash the worker
                job.error_kind, job.error = "unknown", "Something went wrong while saving this. Try again in a moment."
                job.state, job.note = "error", ""
            finally:
                job.finished = time.time()

    def sweep(self) -> None:
        """Delete finished jobs and their files after the time limit."""
        cutoff = time.time() - config.FILE_TTL_MINUTES * 60
        with self._lock:
            old = [j for j in self._jobs.values() if j.finished and j.finished < cutoff]
            for j in old:
                del self._jobs[j.id]
        for j in old:
            shutil.rmtree(j.folder, ignore_errors=True)

    async def sweeper(self) -> None:
        while True:
            await asyncio.sleep(60)
            self.sweep()


jobs = Jobs()
