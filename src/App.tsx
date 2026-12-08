/** Ybud desktop shell with the approved staged statement-import dashboard. */
import { ImportDashboard } from "./import/ImportDashboard";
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

function App() {
  return (
    <div className="app-shell">
      <aside className="sidebar" aria-label="Primary navigation">
        <a className="brand" href="#main-content" aria-label="Ybud dashboard">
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
        <div className="sidebar-note">
          <span aria-hidden="true" />
          <div>
            <strong>Offline workspace</strong>
            <small>Local session only</small>
          </div>
        </div>
      </aside>

      <main id="main-content" className="main-content">
        <ImportDashboard />
      </main>
    </div>
  );
}

export default App;
