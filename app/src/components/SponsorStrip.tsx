import { SPONSORS, SPONSOR_CONTACT } from "../sponsors";
import { Icon } from "./Icon";

/** One strip, four equal slots, one "Sponsored by" label. No tracking, no autoplay. */
export function SponsorStrip({ openUrl }: { openUrl: (url: string) => void }) {
  return (
    <aside aria-labelledby="sponsor-label">
      <div className="section-head">
        <p className="t-overline" id="sponsor-label">
          Sponsored by
        </p>
        <button type="button" className="link-quiet" onClick={() => openUrl(SPONSOR_CONTACT)}>
          Advertise here <Icon name="arrowUpRight" />
        </button>
      </div>
      <div className="sponsor-strip">
        {SPONSORS.map((s, i) =>
          s ? (
            <button key={i} type="button" className="sponsor-slot" onClick={() => openUrl(s.url)} title={s.name}>
              <img src={s.logo} alt={s.name} />
            </button>
          ) : (
            <button key={i} type="button" className="sponsor-slot open" onClick={() => openUrl(SPONSOR_CONTACT)}>
              <span className="plus-box" aria-hidden>
                <Icon name="plus" />
              </span>
              Your logo here
            </button>
          ),
        )}
      </div>
    </aside>
  );
}
