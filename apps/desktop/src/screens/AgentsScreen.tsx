const DEMO_AGENTS = [
  {
    id: "buddy-core",
    name: "Buddy Core",
    role: "General personal assistant & orchestrator",
    model: "qwen3.5:2b",
    scope: "workspace:read",
    status: "Ready (Simulated)",
  },
  {
    id: "code-inspector",
    name: "Code Inspector",
    role: "Rust & TypeScript workspace diagnostics",
    model: "qwen3.5:2b",
    scope: "fs:read, cargo:check",
    status: "Idle (Simulated)",
  },
];

export function AgentsScreen() {
  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">Agents</h1>
          <p className="page-subtitle">
            Agent identities, model assignments, and permission scopes (Demo until M5)
          </p>
        </div>
      </div>

      <div className="card-grid">
        {DEMO_AGENTS.map((a) => (
          <div key={a.id} className="card">
            <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
              <strong>{a.name}</strong>
              <span className="titlebar-badge">{a.status}</span>
            </div>
            <p style={{ fontSize: 12, color: "var(--text-secondary)", margin: "6px 0" }}>
              {a.role}
            </p>
            <div style={{ fontSize: 11, color: "var(--text-muted)" }}>
              Model: <code>{a.model}</code> · Scope: <code>{a.scope}</code>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
