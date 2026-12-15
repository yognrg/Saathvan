import { Downloader } from "./Downloader";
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
          <a className="btn btn-secondary btn-sm" href="#desktop">
            Desktop app
          </a>
        </nav>
      </header>

      <main>
        <section className="hero">
          <h1>Paste a link. Keep the file.</h1>
          <p className="lead">
            Save the video, audio, thumbnail, subtitles or photos from a public post. Free, no ads, no popups, no sign-up.
          </p>
          <Downloader />
          <p className="caption">Only public posts. Files are deleted from our server within 30 minutes.</p>
        </section>

        <section className="steps" aria-label="How it works">
          {[
            ["1", "Paste a link", "From YouTube, Instagram, X, Pinterest, Facebook, Reddit and more."],
            ["2", "Preview", "See the video qualities, audio, thumbnail, subtitles or photos the post offers."],
            ["3", "Pick and download", "Choose the quality or format and press Download."],
            ["4", "Keep the file", "It lands in your browser's downloads, named after the post."],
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
              No account and no tracking. Our server fetches the file for you, hands it to your browser and deletes it within 30 minutes. We don't keep a list of what anyone downloads.
            </p>
          </div>
          <div>
            <h2>Use it fairly</h2>
            <p>
              Download only what you own or have permission to use. Saathvan saves public posts and never bypasses DRM, paywalls or private accounts.
            </p>
          </div>
        </section>

        <section className="install" id="desktop">
          <h2>Prefer an app?</h2>
          <p>
            The Saathvan desktop app downloads from your own internet connection, so it keeps working when a platform blocks our server, handles whole playlists and carousels at once, and can use your browser sign-in for posts that need it.
          </p>
          <div className="actions">
            <a className="btn btn-primary" href={RELEASES}>
              Download for Windows
            </a>
            <a className="btn btn-secondary" href={RELEASES}>
              Download for macOS
            </a>
          </div>
          <p>
            Installers aren't code signed yet, so your system will warn you once. On Windows choose <b>More info</b> then <b>Run anyway</b>. On macOS right-click Saathvan in Applications and choose <b>Open</b>. Every release lists SHA-256 checksums, and <a href={RELEASES}>GitHub Releases</a> is the only official source.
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
