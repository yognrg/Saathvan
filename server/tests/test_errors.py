import pytest

from app.errors import detail, friendly


@pytest.mark.parametrize(
    "raw, kind",
    [
        ("ERROR: [youtube] abc: Sign in to confirm you're not a bot", "blocked"),
        ("ERROR: [youtube] abc: Private video. Sign in if you've been granted access", "private"),
        ("ERROR: [youtube] abc: Video unavailable", "removed"),
        ("ERROR: [youtube] abc: Sign in to confirm your age", "login"),
        ("ERROR: HTTP Error 429: Too Many Requests", "blocked"),
        ("ERROR: Unsupported URL: https://x", "unsupported"),
        ("ERROR: This video is DRM protected", "drm"),
        ("ERROR: [youtube] abc: Failed to extract any player response; please report this issue", "blocked"),
        ("ERROR: [Instagram] abc: The webpage request was redirected to the login page. "
         "You have exceeded the rate-limit for accessing posts anonymously.", "blocked"),
        ("weird failure", "unknown"),
    ],
)
def test_friendly(raw, kind):
    assert friendly(raw)[0] == kind


def test_warnings_do_not_decide():
    raw = "WARNING: video is private in some regions\nERROR: [youtube] x: Video unavailable"
    assert friendly(raw)[0] == "removed"


def test_detail_hides_paths():
    assert "/tmp/saathvan-jobs" not in detail("ERROR: unable to open /tmp/saathvan-jobs/abc/file.mp4")
