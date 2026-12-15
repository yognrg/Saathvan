import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { getApi } from "./lib/api";
import "./styles/app.css";

getApi().then((api) => {
  createRoot(document.getElementById("root")!).render(
    <StrictMode>
      <App api={api} />
    </StrictMode>,
  );
});
