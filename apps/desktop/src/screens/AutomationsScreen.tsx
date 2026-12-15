import { useState } from "react";

const INITIAL_AUTOMATIONS = [
  { id: "auto-1", name: "Daily Workspace Health Check", schedule: "09:00 AM", enabled: false, nextRun: "Scheduler pending M9" },
  { id: "auto-2", name: "Memory Index Cleanup", schedule: "Weekly", enabled: false, nextRun: "Scheduler pending M9" },
];

export function AutomationsScreen() {
  const [items, setItems] = useState(INITIAL_AUTOMATIONS);

  const toggle = (id: string) => {
    setItems((prev) => prev.map((a) => (a.id === id ? { ...a, enabled: !a.enabled } : a)));
  };

  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">Automations</h1>
          <p className="page-subtitle">
            Scheduled tasks & event triggers (Background scheduler scheduled for M9)
          </p>
        </div>
      </div>

      <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
        {items.map((a) => (
          <div key={a.id} className="card" style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
            <div>
              <strong>{a.name}</strong>
              <div style={{ fontSize: 11, color: "var(--text-muted)", marginTop: 4 }}>
                Schedule: {a.schedule} · {a.nextRun}
              </div>
            </div>
            <button className={a.enabled ? "btn-primary" : "btn-ghost"} onClick={() => toggle(a.id)}>
              {a.enabled ? "Enabled (Demo)" : "Disabled"}
            </button>
          </div>
        ))}
      </div>
    </div>
  );
}
