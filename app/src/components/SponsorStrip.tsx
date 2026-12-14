import { SPONSORS, SPONSOR_CONTACT } from "../sponsors";

/** One strip, four equal slots, one "Sponsored by" label. No tracking, no autoplay. */
export function SponsorStrip({ openUrl }: { openUrl: (url: string) => void }) {
  return (
    <aside className="sponsors" aria-labelledby="sponsor-label">
      <p className="t-caption t-secondary" id="sponsor-label">
        Sponsored by
      </p>
      <div className="sponsor-strip">
        {SPONSORS.map((s, i) =>
          s ? (
            <button key={i} type="button" className="sponsor-slot" onClick={() => openUrl(s.url)} title={s.name}>
              <img src={s.logo} alt={s.name} />
            </button>
          ) : (
            <button key={i} type="button" className="sponsor-slot" onClick={() => openUrl(SPONSOR_CONTACT)}>
              Your logo here
            </button>
          ),
        )}
      </div>
    </aside>
  );
}
