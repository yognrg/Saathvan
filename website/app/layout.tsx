import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "Saathvan — paste a link, keep the file",
  description:
    "A free desktop app that saves the video, photos, thumbnail, audio, subtitles or text from a public post. No ads, no popups. Downloads run on your computer.",
  icons: { icon: "/logo.svg" },
  openGraph: {
    title: "Saathvan",
    description: "Paste a link, keep the file. Free, open source, no ads.",
  },
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en">
      <head>
        {/* Satoshi from Fontshare; font files are never committed. */}
        <link rel="stylesheet" href="https://api.fontshare.com/v2/css?f[]=satoshi@400,500,700,900&display=swap" />
      </head>
      <body>{children}</body>
    </html>
  );
}
