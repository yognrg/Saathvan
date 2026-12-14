import { useMemo, useState } from "react";
import type { MediaItem, ProbeResult, Selection, Settings } from "../lib/types";
import { buildSelections, defaultSelected, formatBytes, formatDuration, KIND_LABEL, pickFormat, pickQuality } from "../lib/format";
import { Icon, type IconName } from "../components/Icon";
import { Button, Chip } from "../components/ui";

const KIND_ICON: Record<MediaItem["kind"], IconName> = {
  video: "video",
  audio: "audio",
  image: "image",
  gif: "gif",
  thumbnail: "image",
  subtitles: "subtitles",
  caption: "text",
};

interface Props {
  probe: ProbeResult;
  settings: Settings;
  hasFfmpeg: boolean;
  onBack: () => void;
  onDownload: (selections: Selection[]) => void;
}

export function Preview({ probe, settings, hasFfmpeg, onBack, onDownload }: Props) {
  const [selected, setSelected] = useState<Set<string>>(() => defaultSelected(probe));
  const [choices, setChoices] = useState<Record<string, Partial<Selection>>>({});

  const toggle = (id: string) =>
    setSelected((prev) => {
      const next = new Set(prev);
      next.has(id) ? next.delete(id) : next.add(id);
      return next;
    });
  const choose = (id: string, patch: Partial<Selection>) => setChoices((c) => ({ ...c, [id]: { ...c[id], ...patch } }));

  const allSelected = selected.size === probe.items.length;
  const selections = useMemo(() => buildSelections(probe, selected, choices, settings), [probe, selected, choices, settings]);
  const totalBytes = useMemo(() => {
    let sum = 0;
    let known = false;
    for (const s of selections) {
      const item = probe.items.find((i) => i.id === s.itemId)!;
      const q = item.qualities.find((x) => x.id === s.quality);
      const size = q?.sizeBytes ?? (item.kind !== "audio" ? item.sizeBytes : null);
      if (size) {
        sum += size;
        known = true;
      }
    }
    return known ? sum : null;
  }, [selections, probe.items]);

  const meta = [probe.creator, probe.link.platformName, `${probe.items.length} item${probe.items.length === 1 ? "" : "s"} found`].filter(Boolean);

  return (
    <div className="screen">
      <div className="preview-head">
        <Button variant="secondary" icon="back" iconOnly onClick={onBack} aria-keyshortcuts="Escape">
          Back to paste
        </Button>
        <div className="preview-meta">
          <h1 className="t-heading">{probe.title}</h1>
          <p className="t-caption t-secondary">{meta.join(" · ")}</p>
        </div>
      </div>

      <div className="toolbar">
        <p className="t-label">Choose what to save</p>
        <Button variant="ghost" size="sm" onClick={() => setSelected(allSelected ? new Set() : new Set(probe.items.map((i) => i.id)))}>
          {allSelected ? "Clear selection" : "Select all"}
        </Button>
      </div>

      <div className="grid" role="list">
        {probe.items.map((item) => (
          <Tile
            key={item.id}
            item={item}
            selected={selected.has(item.id)}
            choice={choices[item.id] ?? {}}
            settings={settings}
            hasFfmpeg={hasFfmpeg}
            onToggle={() => toggle(item.id)}
            onChoose={(patch) => {
              choose(item.id, patch);
              if (!selected.has(item.id)) toggle(item.id);
            }}
          />
        ))}
      </div>

      <div className="actionbar">
        <p className="t-label" aria-live="polite">
          {selected.size} selected
          {totalBytes ? <span className="t-secondary"> · about {formatBytes(totalBytes)}</span> : null}
        </p>
        <div className="actions">
          <Button variant="secondary" onClick={() => onDownload(buildSelections(probe, new Set(probe.items.map((i) => i.id)), choices, settings))}>
            Save all
          </Button>
          <Button variant="primary" icon="download" disabled={selected.size === 0} onClick={() => onDownload(selections)}>
            Download
          </Button>
        </div>
      </div>
    </div>
  );
}

interface TileProps {
  item: MediaItem;
  selected: boolean;
  choice: Partial<Selection>;
  settings: Settings;
  hasFfmpeg: boolean;
  onToggle: () => void;
  onChoose: (patch: Partial<Selection>) => void;
}

/** Formats that need FFmpeg to produce. */
const NEEDS_FFMPEG = new Set(["mp3", "gif"]);

function Tile({ item, selected, choice, settings, hasFfmpeg, onToggle, onChoose }: TileProps) {
  const [broken, setBroken] = useState(false);
  const format = choice.format ?? pickFormat(item, settings);
  const quality = choice.quality ?? pickQuality(item, settings.defaultQuality);
  const language = choice.language ?? item.languages[0] ?? null;
  const isAudioFormat = format === "mp3" || format === "m4a";
  const checkboxId = `pick-${item.id}`;

  const details = [
    formatDuration(item.duration),
    item.width && item.height ? `${item.width}×${item.height}` : null,
    item.qualities.length === 0 ? formatBytes(item.sizeBytes) : null,
  ].filter(Boolean);

  return (
    <div className="tile" data-selected={selected} role="listitem">
      <div className="tile-media" onClick={onToggle}>
        {item.previewUrl && !broken ? (
          <img src={item.previewUrl} alt="" loading="lazy" referrerPolicy="no-referrer" onError={() => setBroken(true)} />
        ) : (
          <div className="placeholder">
            <Icon name={KIND_ICON[item.kind]} />
          </div>
        )}
        <label className="tile-check" htmlFor={checkboxId} onClick={(e) => e.stopPropagation()}>
          <input id={checkboxId} type="checkbox" checked={selected} onChange={onToggle} aria-label={`Save ${item.title}`} />
          <span className="box" aria-hidden>
            <Icon name="check" />
          </span>
        </label>
        <div className="tile-kind">
          <span className="tag">
            <Icon name={KIND_ICON[item.kind]} className="tag-icon" />
            {item.index ? `${KIND_LABEL[item.kind]} ${item.index}` : KIND_LABEL[item.kind]}
          </span>
        </div>
      </div>
      <div className="tile-body">
        <div>
          <p className="t-label tile-title" title={item.title}>
            {item.title}
          </p>
          {details.length > 0 && <p className="t-caption t-secondary">{details.join(" · ")}</p>}
        </div>

        {item.formats.length > 1 && (
          <div className="chips" role="group" aria-label="Format">
            {item.formats.map((f) => {
              const unavailable = !hasFfmpeg && NEEDS_FFMPEG.has(f);
              return (
                <Chip key={f} pressed={format === f} disabled={unavailable} onClick={() => onChoose({ format: f })} label={unavailable ? `${f} needs FFmpeg` : f}>
                  {f}
                </Chip>
              );
            })}
          </div>
        )}

        {item.qualities.length > 1 && !isAudioFormat && (
          <select className="select-chip" aria-label="Quality" value={quality ?? ""} onChange={(e) => onChoose({ quality: e.target.value })}>
            {item.qualities.map((q) => (
              <option key={q.id} value={q.id}>
                {q.label}
                {q.sizeBytes ? ` · ${formatBytes(q.sizeBytes)}` : ""}
              </option>
            ))}
          </select>
        )}

        {item.languages.length > 1 && (
          <select className="select-chip" aria-label="Subtitle language" value={language ?? ""} onChange={(e) => onChoose({ language: e.target.value })}>
            {item.languages.map((l) => (
              <option key={l} value={l}>
                {languageName(l)}
              </option>
            ))}
          </select>
        )}
      </div>
    </div>
  );
}

function languageName(code: string): string {
  try {
    const name = new Intl.DisplayNames(undefined, { type: "language" }).of(code);
    return name && name !== code ? `${name} (${code})` : code;
  } catch {
    return code;
  }
}
