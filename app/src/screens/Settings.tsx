import { useState } from "react";
import type { Api } from "../lib/api";
import { toAppError } from "../lib/api";
import type { EngineStatus, Settings as SettingsT } from "../lib/types";
import { Button, Chip, Dialog, ErrorText, SettingRow, Switch } from "../components/ui";

const QUALITIES = [
  ["best", "Best available"],
  ["2160", "Up to 4K (2160p)"],
  ["1440", "Up to 1440p"],
  ["1080", "Up to 1080p"],
  ["720", "Up to 720p"],
  ["480", "Up to 480p"],
] as const;

const BROWSERS = [
  ["chrome", "Chrome"],
  ["firefox", "Firefox"],
  ["edge", "Edge"],
  ["safari", "Safari"],
  ["brave", "Brave"],
  ["chromium", "Chromium"],
  ["opera", "Opera"],
  ["vivaldi", "Vivaldi"],
] as const;

const REPO = "https://github.com/yognrg/Saathvan";

interface Props {
  api: Api;
  settings: SettingsT;
  engines: EngineStatus[] | null;
  onChange: (s: SettingsT) => void;
  onEngines: (e: EngineStatus[]) => void;
  toast: (t: string) => void;
}

export function Settings({ api, settings, engines, onChange, onEngines, toast }: Props) {
  const [updating, setUpdating] = useState(false);
  const [updateError, setUpdateError] = useState<string | null>(null);
  const [loginBrowser, setLoginBrowser] = useState<string | null>(null);
  const [confirmClear, setConfirmClear] = useState(false);
  const set = (patch: Partial<SettingsT>) => onChange({ ...settings, ...patch });

  const updateEngines = async () => {
    setUpdating(true);
    setUpdateError(null);
    try {
      onEngines(await api.updateEngines());
      toast("Engines are up to date");
    } catch (e) {
      setUpdateError(toAppError(e).message);
      api.engineStatus().then(onEngines);
    } finally {
      setUpdating(false);
    }
  };

  return (
    <div className="screen settings">
      <h1 className="t-heading" style={{ marginBottom: 20 }}>
        Settings
      </h1>

      <section aria-labelledby="s-saving">
        <h2 className="t-overline" id="s-saving">
          Saving
        </h2>
        <div className="list">
        <SettingRow title="Save folder" description={<span className="path" title={settings.saveFolder}>{settings.saveFolder}</span>}>
          <div className="row-actions">
            <Button size="sm" onClick={() => api.openSaveFolder()}>
              Open
            </Button>
            <Button
              size="sm"
              onClick={async () => {
                const folder = await api.pickFolder(settings.saveFolder);
                if (folder) set({ saveFolder: folder });
              }}
            >
              Change
            </Button>
          </div>
        </SettingRow>
        <SettingRow title="Default video quality" description="Saathvan picks this quality, or the best one below it.">
          <select className="select-chip" aria-label="Default video quality" value={settings.defaultQuality} onChange={(e) => set({ defaultQuality: e.target.value })}>
            {QUALITIES.map(([v, l]) => (
              <option key={v} value={v}>
                {l}
              </option>
            ))}
          </select>
        </SettingRow>
        <SettingRow title="Audio format" description="MP3 plays everywhere. M4A keeps the original quality.">
          <div className="chips" role="group" aria-label="Audio format">
            {(["mp3", "m4a"] as const).map((f) => (
              <Chip key={f} pressed={settings.audioFormat === f} onClick={() => set({ audioFormat: f })}>
                {f}
              </Chip>
            ))}
          </div>
        </SettingRow>
        <SettingRow title="Subtitle format">
          <div className="chips" role="group" aria-label="Subtitle format">
            {(["srt", "vtt"] as const).map((f) => (
              <Chip key={f} pressed={settings.subtitleFormat === f} onClick={() => set({ subtitleFormat: f })}>
                {f}
              </Chip>
            ))}
          </div>
        </SettingRow>
        <SettingRow title="Save source credit" description="Writes a small text file with the creator and link next to each download.">
          <Switch label="Save source credit" checked={settings.saveCredit} onChange={(v) => set({ saveCredit: v })} />
        </SettingRow>
        </div>
      </section>

      <section aria-labelledby="s-look">
        <h2 className="t-overline" id="s-look">
          Appearance
        </h2>
        <div className="list">
        <SettingRow title="Theme">
          <div className="chips" role="group" aria-label="Theme">
            {(["system", "light", "dark"] as const).map((t) => (
              <Chip key={t} pressed={settings.theme === t} onClick={() => set({ theme: t })}>
                {t}
              </Chip>
            ))}
          </div>
        </SettingRow>
        </div>
      </section>

      <section aria-labelledby="s-engines">
        <h2 className="t-overline" id="s-engines">
          Updates
        </h2>
        <div className="list">
        <SettingRow title="Update engines automatically" description="Platform fixes arrive without reinstalling Saathvan. Checked each time the app opens.">
          <Switch label="Update engines automatically" checked={settings.autoUpdateEngines} onChange={(v) => set({ autoUpdateEngines: v })} />
        </SettingRow>
        {(engines ?? []).map((e) => (
          <SettingRow
            key={e.name}
            title={e.label}
            description={
              e.source === "missing" ? (
                <span>Not installed. {e.hint}</span>
              ) : (
                <span>
                  {e.version ?? "Unknown version"} · {e.source === "managed" ? "kept up to date by Saathvan" : e.source === "bundled" ? "included with Saathvan" : "from your system"}
                </span>
              )
            }
          >
            <span className={`tag ${e.source === "missing" ? "" : "tag-solid"}`}>{e.source === "missing" ? "Missing" : "Ready"}</span>
          </SettingRow>
        ))}
        <div style={{ display: "flex", gap: 12, alignItems: "center", padding: "16px 0", borderTop: "1px solid var(--color-border)" }}>
          <Button variant="primary" icon="retry" busy={updating} disabled={updating} onClick={updateEngines}>
            {updating ? "Updating engines…" : "Update engines"}
          </Button>
        </div>
        {updateError && (
          <div style={{ paddingBottom: 16 }}>
            <ErrorText>{updateError}</ErrorText>
          </div>
        )}
        </div>
      </section>

      <section aria-labelledby="s-privacy">
        <h2 className="t-overline" id="s-privacy">
          Privacy
        </h2>
        <div className="list">
        <SettingRow title="Keep download history" description="Stored only on this computer. Never uploaded.">
          <Switch label="Keep download history" checked={settings.historyEnabled} onChange={(v) => set({ historyEnabled: v })} />
        </SettingRow>
        <SettingRow title="Clear history" description="Removes the list of past downloads. Your files stay.">
          <Button size="sm" icon="trash" onClick={() => setConfirmClear(true)}>
            Clear
          </Button>
        </SettingRow>
        <SettingRow title="Suggest links from the clipboard" description="When Saathvan opens, offer a link you copied. Off by default.">
          <Switch label="Suggest links from the clipboard" checked={settings.clipboardSuggestion} onChange={(v) => set({ clipboardSuggestion: v })} />
        </SettingRow>
        </div>
      </section>

      <section aria-labelledby="s-login">
        <h2 className="t-overline" id="s-login">
          Optional login
        </h2>
        <div className="list">
        <SettingRow
          title="Use my browser's sign-in"
          description="Only for posts you can already see, such as stories. Saathvan reads the sign-in from your browser on this computer and never sends it anywhere else."
        >
          {settings.cookiesBrowser ? (
            <div className="row-actions">
              <span className="tag tag-solid">{BROWSERS.find(([v]) => v === settings.cookiesBrowser)?.[1]}</span>
              <Button size="sm" onClick={() => set({ cookiesBrowser: null })}>
                Turn off
              </Button>
            </div>
          ) : (
            <select className="select-chip" aria-label="Browser to use for sign-in" value="" onChange={(e) => e.target.value && setLoginBrowser(e.target.value)}>
              <option value="">Off</option>
              {BROWSERS.map(([v, l]) => (
                <option key={v} value={v}>
                  {l}
                </option>
              ))}
            </select>
          )}
        </SettingRow>
        </div>
      </section>

      <section aria-labelledby="s-about">
        <h2 className="t-overline" id="s-about">
          About
        </h2>
        <div className="list">
        <SettingRow title="Saathvan 0.1.0" description="Free and open source under GPL 3.0. Downloads run on your computer; nothing passes through our servers.">
          <Button size="sm" icon="external" onClick={() => api.openUrl(REPO)}>
            Source code
          </Button>
        </SettingRow>
        <SettingRow title="Report a problem" description="Broken platform, wrong error, or a bug. Please don't include private links.">
          <Button size="sm" icon="external" onClick={() => api.openUrl(`${REPO}/issues/new/choose`)}>
            Open GitHub Issues
          </Button>
        </SettingRow>
        <SettingRow title="Permission notice" description="Download only what you own or have permission to use. Saathvan never bypasses DRM, paywalls or private accounts.">
          <span />
        </SettingRow>
        </div>
      </section>

      {loginBrowser && (
        <Dialog
          title="Turn on optional login?"
          onClose={() => setLoginBrowser(null)}
          actions={
            <>
              <Button onClick={() => setLoginBrowser(null)}>Not now</Button>
              <Button
                variant="primary"
                onClick={() => {
                  set({ cookiesBrowser: loginBrowser });
                  setLoginBrowser(null);
                }}
              >
                Use {BROWSERS.find(([v]) => v === loginBrowser)?.[1]}
              </Button>
            </>
          }
        >
          <ul className="t-small t-secondary">
            <li>Saathvan will use the account you're signed in to in that browser.</li>
            <li>Platforms may limit or restrict accounts that download a lot. Use this sparingly.</li>
            <li>Only save posts you're allowed to keep. Private and paid content stays off limits.</li>
          </ul>
        </Dialog>
      )}

      {confirmClear && (
        <Dialog
          title="Clear history?"
          onClose={() => setConfirmClear(false)}
          actions={
            <>
              <Button onClick={() => setConfirmClear(false)}>Keep history</Button>
              <Button
                variant="primary"
                onClick={() =>
                  api.clearHistory().then(() => {
                    setConfirmClear(false);
                    toast("History cleared");
                  })
                }
              >
                Clear history
              </Button>
            </>
          }
        >
          <p className="t-small t-secondary">Your saved files stay where they are.</p>
        </Dialog>
      )}
    </div>
  );
}
