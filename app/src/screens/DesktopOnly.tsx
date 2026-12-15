import { Icon } from "../components/Icon";

const RELEASES = "https://github.com/yognrg/Saathvan/releases/latest";

/**
 * Shown when the interface is opened as a plain web page (for example a Vercel
 * deploy of app/). Downloads run yt-dlp and gallery-dl on the user's computer,
 * so a browser can't do them, and we never fake results without saying so.
 */
export function DesktopOnly() {
  return (
    <main className="desktop-only">
      <div className="empty">
        <span className="icon-tile">
          <Icon name="download" />
        </span>
        <h1 className="t-title">Saathvan is a desktop app</h1>
        <p className="t-small t-muted">
          Downloads run on your own computer with yt-dlp and gallery-dl, so they can't run in a web browser. Install Saathvan for Windows or macOS
          to save from real links.
        </p>
        <div className="desktop-only-actions">
          <a className="btn btn-primary" href={RELEASES}>
            <Icon name="download" />
            Download Saathvan
          </a>
          <a className="btn btn-secondary" href="?demo">
            Try the demo
          </a>
        </div>
        <p className="t-caption t-muted">The demo uses sample data and doesn't download anything.</p>
      </div>
    </main>
  );
}
