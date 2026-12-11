import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import App from "./App";
// Global stylesheet, imported for its side effects.
// oxlint-disable-next-line import/no-unassigned-import
import "./styles.css";

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
