# Saathvan download server: FastAPI + yt-dlp + gallery-dl + FFmpeg + Deno.
# Deno is the JavaScript runtime yt-dlp needs for YouTube.
FROM denoland/deno:bin AS deno

FROM python:3.13-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ffmpeg ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY --from=deno /deno /usr/local/bin/deno

WORKDIR /srv
COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt
COPY app ./app

# Run without root privileges.
RUN useradd --create-home --uid 10001 saathvan
USER saathvan

# No --proxy-headers: uvicorn would take the client address from the visitor's own X-Forwarded-For.
# app.main.client_ip picks the trusted address instead.
ENV PORT=10000 PYTHONUNBUFFERED=1
EXPOSE 10000
CMD ["sh", "-c", "exec uvicorn app.main:app --host 0.0.0.0 --port ${PORT}"]
