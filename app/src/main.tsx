import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { getApi, isTauri } from "./lib/api";
import { DesktopOnly } from "./screens/DesktopOnly";
import "./styles/app.css";

const root = createRoot(document.getElementById("root")!);

// In the desktop app the real Rust backend is used. In a browser there are no
// engines: the dev server and `?demo` run on sample data, with a banner saying
// so; a published web build explains that Saathvan is a desktop app instead.
const demoRequested = new URLSearchParams(window.location.search).has("demo");

if (!isTauri && !import.meta.env.DEV && !demoRequested) {
  root.render(
    <StrictMode>
      <DesktopOnly />
    </StrictMode>,
  );
} else {
  getApi().then((api) => {
    root.render(
      <StrictMode>
        <App api={api} demo={!isTauri} />
      </StrictMode>,
    );
  });
}
