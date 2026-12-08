/** M2 desktop shell. It exposes navigation only after its feature card is approved. */
import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

const sections = [
  "Dashboard",
  "Transactions",
  "Accounts",
  "Categories",
  "Recurring Payments",
  "Budgets & Projections",
  "Reports",
  "Settings",
];

/** Renders the offline shell and validates the Rust IPC and SQLite boundary. */
function App() {
  const [status, setStatus] = useState("Checking local foundation...");

  useEffect(() => {
    void invoke<string>("health_check")
      .then(setStatus)
      .catch((error: unknown) => {
        const message = error instanceof Error ? error.message : String(error);
        setStatus(`Local foundation unavailable: ${message}`);
      });
  }, []);

  return (
    <div className="app-shell">
      <aside className="sidebar" aria-label="Primary navigation">
        <a className="brand" href="#main-content" aria-label="Ybud home">
          <span className="brand-mark" aria-hidden="true">Y</span>
          <span>Ybud</span>
        </a>
        <nav>
          <ul>
            {sections.map((section, index) => (
              <li key={section}>
                <button type="button" aria-current={index === 0 ? "page" : undefined} disabled={index !== 0}>
                  {section}
                </button>
              </li>
            ))}
          </ul>
        </nav>
        <p className="mode-label">Offline · Local only</p>
      </aside>

      <main id="main-content" className="main-content">
        <header>
          <p className="eyebrow">Phase M2</p>
          <h1>Foundation ready</h1>
          <p className="intro">
            The local desktop shell is running. Financial features remain
            disabled until their approved implementation cards are complete.
          </p>
        </header>

        <section className="status-card" aria-labelledby="status-heading">
          <h2 id="status-heading">Local connection</h2>
          <p role="status">{status}</p>
        </section>

        <section className="next-card" aria-labelledby="next-heading">
          <h2 id="next-heading">Next foundation work</h2>
          <ul>
            <li>Validate Windows and macOS build targets.</li>
            <li>Add synthetic account fixtures and migrations.</li>
            <li>Verify keyboard navigation in light and dark themes.</li>
          </ul>
        </section>
      </main>
    </div>
  );
}

export default App;
