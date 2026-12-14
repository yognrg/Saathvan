import { SPONSORS, SPONSOR_CONTACT } from "./sponsors";

const REPO = "https://github.com/yognrg/Saathvan";
const RELEASES = `${REPO}/releases/latest`;

const PLATFORMS = ["YouTube", "Instagram", "X", "Pinterest", "Facebook", "Reddit"];
const EARLY = ["Threads", "Vimeo", "Twitch", "SoundCloud", "Tumblr", "LinkedIn"];

const TYPES = [
  ["Video", "MP4 in the quality you pick"],
  ["Audio", "MP3 or M4A"],
  ["Thumbnail", "The largest image available"],
  ["Photos", "One, a few, or the whole carousel"],
  ["GIFs", "MP4 or GIF"],
  ["Subtitles", "SRT or VTT"],
  ["Caption", "Text with creator and source link"],
  ["Playlists", "Every item, in one folder"],
];

export default function Home() {
  return (
    <>
      <header className="top">
        <a className="brand" href="/">
          <img src="/logo.svg" alt="" width={32} height={32} />
          <span>Saathvan</span>
        </a>
        <nav>
          <a href={REPO}>GitHub</a>
          <a className="btn btn-primary btn-sm" href={RELEASES}>
            Download
          </a>
        </nav>
      </header>

      <main>
        <section className="hero">
          <h1>Paste a link. Keep the file.</h1>
          <p className="lead">
            A free desktop app that saves the video, photos, thumbnail, audio, subtitles or text from a public post. No ads, no popups, no fake download buttons.
          </p>
          <div className="actions">
            <a className="btn btn-primary" href={RELEASES}>
              Download for Windows
            </a>
            <a className="btn btn-secondary" href={RELEASES}>
              Download for macOS
            </a>
          </div>
          <p className="caption">Free and open source · Windows and macOS · Version 0.1</p>
        </section>

        <section className="steps" aria-label="How it works">
          {[
            ["1", "Paste a link", "Saathvan recognises the platform as you paste."],
            ["2", "Preview everything", "Video, images, thumbnail, audio, subtitles and caption, all in one grid."],
            ["3", "Tick and download", "Pick what you want, or Save all."],
            ["4", "Open the file", "Saved straight to your computer, with a credit to the creator."],
          ].map(([n, title, body]) => (
            <div className="step" key={n}>
              <span className="num">0{n}</span>
              <h3>{title}</h3>
              <p>{body}</p>
            </div>
          ))}
        </section>

        <section className="split">
          <div>
            <p className="overline">Works with</p>
            <ul className="tags">
              {PLATFORMS.map((p) => (
                <li key={p}>{p}</li>
              ))}
              {EARLY.map((p) => (
                <li key={p}>
                  {p} <span className="muted">· early</span>
                </li>
              ))}
            </ul>
          </div>
          <div>
            <p className="overline">Saves</p>
            <dl className="types">
              {TYPES.map(([k, v]) => (
                <div key={k}>
                  <dt>{k}</dt>
                  <dd>{v}</dd>
                </div>
              ))}
            </dl>
          </div>
        </section>

        <section className="split">
          <div>
            <h2>Private by design</h2>
            <p>
              Downloads run on your own computer. Nothing passes through our servers, there's no account, and your history stays on your device.
            </p>
          </div>
          <div>
            <h2>Use it fairly</h2>
            <p>
              Download only what you own or have permission to use. Saathvan saves public posts and never bypasses DRM, paywalls or private accounts.
            </p>
          </div>
        </section>

        <section className="install" id="install">
          <h2>Installing</h2>
          <p>
            Version 1 installers aren't code signed yet, so your system will warn you once. On Windows choose <b>More info</b> then <b>Run anyway</b>. On macOS right-click Saathvan in Applications and choose <b>Open</b>.
          </p>
          <p>
            Every release lists SHA-256 checksums. <a href={RELEASES}>GitHub Releases</a> is the only official source; copies elsewhere aren't ours.
          </p>
        </section>
      </main>

      <footer>
        <div className="sponsors">
          <div className="sponsors-head">
            <p className="overline">Sponsored by</p>
            <a href={SPONSOR_CONTACT}>Advertise here ↗</a>
          </div>
          <div className="strip">
            {SPONSORS.map((s, i) =>
              s ? (
                <a key={i} className="slot" href={s.url} rel="noopener sponsored">
                  <img src={s.logo} alt={s.name} />
                </a>
              ) : (
                <a key={i} className="slot open" href={SPONSOR_CONTACT}>
                  Your logo here
                </a>
              ),
            )}
          </div>
        </div>
        <div className="foot">
          <span>Saathvan is free software under GPL 3.0.</span>
          <span>
            <a href={REPO}>Source</a> · <a href={`${REPO}/issues`}>Support</a> · <a href={`${REPO}/security/advisories/new`}>Report a security issue</a>
          </span>
        </div>
        <p className="caption">Not affiliated with or endorsed by any platform listed. Names are used only to describe compatibility.</p>
      </footer>
    </>
  );
}
