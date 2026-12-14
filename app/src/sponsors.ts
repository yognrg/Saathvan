// The four sponsor slots shown on Home and on the website.
// Logos are plain images bundled with the app: no remote scripts, no tracking pixels.
// Leave a slot as null to show an open "Your logo here" slot.

export interface Sponsor {
  name: string;
  /** Path under /public, e.g. "/sponsors/acme.svg". */
  logo: string;
  url: string;
}

export const SPONSORS: [Sponsor | null, Sponsor | null, Sponsor | null, Sponsor | null] = [null, null, null, null];

/** Where "Your logo here" leads: how to sponsor a slot. */
export const SPONSOR_CONTACT = "https://github.com/yognrg/Saathvan/blob/main/SPONSORS.md";
