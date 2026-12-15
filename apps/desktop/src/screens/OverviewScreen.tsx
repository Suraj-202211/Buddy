import { useBuddy } from "../context/BuddyContext";

export function OverviewScreen() {
  const { appInfo, settings, sessions, tasks, activities, setActiveScreen, newConversation } =
    useBuddy();

  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">Overview</h1>
          <p className="page-subtitle">
            One assistant. Your entire workspace. · M2.3 Control Center
          </p>
        </div>
        <div style={{ display: "flex", gap: 8 }}>
          <button
            className="btn-primary"
            onClick={() => {
              newConversation();
              setActiveScreen("chat");
            }}
          >
            New Chat
          </button>
          <button className="btn-ghost" onClick={() => setActiveScreen("tasks")}>
            View Tasks
          </button>
          <button className="btn-ghost" onClick={() => setActiveScreen("settings")}>
            Settings
          </button>
        </div>
      </div>

      <div className="card-grid">
        <div className="card">
          <div className="card-label">Local AI (Ollama)</div>
          <div className="card-value">Offline (M3 pending)</div>
          <div style={{ fontSize: 11, color: "var(--text-muted)", marginTop: 4 }}>
            Planned model: {settings.localModel}
          </div>
        </div>
        <div className="card">
          <div className="card-label">Cloud Provider</div>
          <div className="card-value">Not configured</div>
          <div style={{ fontSize: 11, color: "var(--text-muted)", marginTop: 4 }}>
            {settings.localOnlyMode ? "Blocked by Local-Only mode" : settings.cloudProvider}
          </div>
        </div>
        <div className="card">
          <div className="card-label">Rust Core</div>
          <div className="card-value">{appInfo ? appInfo.status : "Connecting..."}</div>
          <div style={{ fontSize: 11, color: "var(--text-muted)", marginTop: 4 }}>
            v{appInfo?.version ?? "0.1.0"}
          </div>
        </div>
      </div>

      <div className="card-grid">
        <div className="card">
          <div className="card-label">Recent Sessions ({sessions.length})</div>
          <div style={{ display: "flex", flexDirection: "column", gap: 6, marginTop: 8 }}>
            {sessions.slice(0, 3).map((s) => (
              <div
                key={s.id}
                style={{ display: "flex", justifyContent: "space-between", fontSize: 12 }}
              >
                <span>{s.title}</span>
                <span style={{ color: "var(--text-muted)" }}>{s.updatedAt}</span>
              </div>
            ))}
          </div>
        </div>

        <div className="card">
          <div className="card-label">Recent Activity ({activities.length})</div>
          <div style={{ display: "flex", flexDirection: "column", gap: 6, marginTop: 8 }}>
            {activities.slice(0, 3).map((a) => (
              <div
                key={a.id}
                style={{ display: "flex", justifyContent: "space-between", fontSize: 12 }}
              >
                <span>{a.title}</span>
                <span style={{ color: "var(--text-muted)" }}>{a.time}</span>
              </div>
            ))}
          </div>
        </div>

        <div className="card">
          <div className="card-label">Tasks (Simulated)</div>
          <div style={{ fontSize: 12, marginTop: 8 }}>
            {tasks.filter((t) => t.status === "completed").length} completed ·{" "}
            {tasks.filter((t) => t.status === "pending").length} pending
          </div>
        </div>
      </div>
    </div>
  );
}
