import { useBuddy } from "../context/BuddyContext";

export function HomeScreen() {
  const { appInfo, settings, tasks, sessionApprovals, setActiveScreen } = useBuddy();

  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">BUDDY Workstation</h1>
          <p className="page-subtitle">
            M2.1 Agent-Ready Desktop Shell · Autonomous Personal AI
          </p>
        </div>
        <button className="btn-primary" onClick={() => setActiveScreen("chat")}>
          Open Chat
        </button>
      </div>

      <div className="card-grid">
        <div className="card">
          <div className="card-label">Rust Core</div>
          <div className="card-value">{appInfo ? appInfo.status : "Connecting..."}</div>
          <div style={{ fontSize: 11, color: "var(--text-muted)", marginTop: 4 }}>
            v{appInfo?.version ?? "0.1.0"}
          </div>
        </div>
        <div className="card">
          <div className="card-label">Active AI Provider</div>
          <div className="card-value">
            {settings.provider === "local" ? settings.localModel : settings.cloudProvider}
          </div>
          <div style={{ fontSize: 11, color: "var(--text-muted)", marginTop: 4 }}>
            {settings.localOnlyMode ? "Local-Only Privacy Active" : "Hybrid Mode"}
          </div>
        </div>
        <div className="card">
          <div className="card-label">Tasks (Simulated)</div>
          <div className="card-value">{tasks.length} tracked</div>
          <div style={{ fontSize: 11, color: "var(--text-muted)", marginTop: 4 }}>
            {sessionApprovals.length} session permission(s)
          </div>
        </div>
      </div>

      <div className="card">
        <div className="card-label">Keyboard Shortcuts</div>
        <div style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit, minmax(180px, 1fr))", gap: 8, marginTop: 8, fontSize: 12 }}>
          <div><code>Ctrl+K</code> — Command Palette</div>
          <div><code>Ctrl+1..7</code> — Switch Screens</div>
          <div><code>Enter</code> — Send Message</div>
          <div><code>Shift+Enter</code> — Newline</div>
        </div>
      </div>
    </div>
  );
}
