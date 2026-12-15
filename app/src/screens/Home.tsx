import { useEffect, useRef, useState } from "react";
import type { AppError, LinkInfo } from "../lib/types";
import type { Api } from "../lib/api";
import { Icon } from "../components/Icon";
import { Button, ErrorText } from "../components/ui";
import { SponsorStrip } from "../components/SponsorStrip";

const V1 = ["YouTube", "Instagram", "X", "Pinterest", "Facebook", "Reddit"];
const EARLY = ["Threads", "Vimeo", "Twitch", "SoundCloud", "Tumblr", "LinkedIn", "Any link"];

interface Props {
  api: Api;
  loading: boolean;
  error: AppError | null;
  offline: boolean;
  initialText: string;
  clipboardSuggestion: boolean;
  onSubmit: (text: string) => void;
  onCancel: () => void;
}

export function Home({ api, loading, error, offline, initialText, clipboardSuggestion, onSubmit, onCancel }: Props) {
  const [text, setText] = useState(initialText);
  const [link, setLink] = useState<LinkInfo | null>(null);
  const [suggestion, setSuggestion] = useState<LinkInfo | null>(null);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    inputRef.current?.focus();
  }, []);

  // Recognise the link as the user types or pastes.
  useEffect(() => {
    let live = true;
    if (!text.trim()) {
      setLink(null);
      return;
    }
    api.detectLink(text).then((l) => live && setLink(l));
    return () => {
      live = false;
    };
  }, [api, text]);

  // Optional, off by default: offer a link found on the clipboard when the window gains focus.
  useEffect(() => {
    if (!clipboardSuggestion) return;
    const check = async () => {
      const clip = await api.readClipboard();
      if (!clip) return setSuggestion(null);
      const l = await api.detectLink(clip);
      setSuggestion(l && l.url !== link?.url ? l : null);
    };
    check();
    window.addEventListener("focus", check);
    return () => window.removeEventListener("focus", check);
  }, [api, clipboardSuggestion, link?.url]);

  const submit = (value = text) => {
    if (value.trim() && !loading) onSubmit(value);
  };

  // Pasting anywhere on Home starts a preview, not only inside the field.
  useEffect(() => {
    const onPaste = (e: ClipboardEvent) => {
      const target = e.target as HTMLElement | null;
      if (target?.closest("input, textarea, select")) return;
      const pasted = e.clipboardData?.getData("text");
      if (!pasted) return;
      e.preventDefault();
      setText(pasted);
      if (!loading) onSubmit(pasted);
    };
    document.addEventListener("paste", onPaste);
    return () => document.removeEventListener("paste", onPaste);
  }, [loading, onSubmit]);

  return (
    <div className="home">
      <div className="home-hero">
        <header>
          <h1 className="t-display">Paste a link. Keep the file.</h1>
          <p className="t-body t-secondary">
            Save the video, photos, thumbnail, audio, subtitles or text from a public post.{" "}
            <span className="t-strong">Free, no ads, no sign-up</span> — everything downloads straight to your computer.
          </p>
        </header>

        <form
          onSubmit={(e) => {
            e.preventDefault();
            submit();
          }}
        >
          <label className="field paste" data-invalid={!!error && !loading}>
            <Icon name="link" />
            <input
              ref={inputRef}
              type="text"
              inputMode="url"
              aria-label="Post link"
              autoComplete="off"
              spellCheck={false}
              placeholder="Paste a link to a post, video, board or playlist"
              value={text}
              onChange={(e) => setText(e.target.value)}
              onPaste={(e) => {
                const pasted = e.clipboardData.getData("text");
                if (pasted && !text.trim()) {
                  e.preventDefault();
                  setText(pasted);
                  submit(pasted);
                }
              }}
              aria-describedby="paste-status"
              disabled={loading}
            />
            {!loading && !text.trim() && <kbd aria-hidden>Ctrl V</kbd>}
            {loading ? (
              <Button variant="secondary" onClick={onCancel} icon="close">
                Cancel
              </Button>
            ) : (
              <Button type="submit" variant="primary" disabled={!text.trim()}>
                Preview
              </Button>
            )}
          </label>
        </form>

        <div id="paste-status" aria-live="polite">
          {loading ? (
            <div className="detected t-small t-secondary">
              <span className="spinner" aria-hidden />
              Looking inside the {link?.platformName ?? "link"}…
            </div>
          ) : error ? (
            <ErrorText>
              <p className="t-small">{error.message}</p>
              {error.detail && (
                <details className="details">
                  <summary>Details</summary>
                  <code>{error.detail}</code>
                </details>
              )}
            </ErrorText>
          ) : link ? (
            <div className="detected">
              <span className="tag tag-solid">{link.platformName}</span>
              {link.release !== "v1" && <span className="tag">Early support</span>}
              {link.note && <span className="t-caption t-secondary">{link.note}</span>}
            </div>
          ) : suggestion ? (
            <div className="detected">
              <span className="t-caption t-secondary">Link on your clipboard:</span>
              <Button size="sm" onClick={() => (setText(suggestion.url), submit(suggestion.url))}>
                Use {suggestion.platformName} link
              </Button>
            </div>
          ) : offline ? (
            <div className="detected t-caption t-secondary">
              <Icon name="offline" /> You're offline. Connect to the internet to preview links.
            </div>
          ) : (
            <p className="t-caption t-muted">Tip: press Ctrl or Cmd + V anywhere on this screen.</p>
          )}
        </div>

        <div className="platforms">
          <p className="t-overline">Works with</p>
          <div className="platform-list">
            {V1.map((p) => (
              <span className="tag" key={p}>
                {p}
              </span>
            ))}
            {EARLY.map((p) => (
              <span className="tag" key={p} title="Early support">
                {p} <span className="t-muted">· early</span>
              </span>
            ))}
          </div>
        </div>
      </div>

      <SponsorStrip openUrl={(u) => api.openUrl(u)} />
    </div>
  );
}
