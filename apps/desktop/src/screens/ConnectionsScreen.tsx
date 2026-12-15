const CONNECTIONS = [
  { name: "Ollama Local API", endpoint: "http://localhost:11434", status: "Not connected (M3)" },
  { name: "Windows Desktop Bridge", endpoint: "Tauri 2 IPC", status: "Connected" },
  { name: "Browser Automation (CDP)", endpoint: "Localhost", status: "Not connected (M6)" },
];

export function ConnectionsScreen() {
  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">Connections</h1>
          <p className="page-subtitle">External runtimes, local services, and integrations</p>
        </div>
      </div>

      <div className="card-grid">
        {CONNECTIONS.map((c) => (
          <div key={c.name} className="card">
            <div className="card-label">{c.endpoint}</div>
            <div className="card-value" style={{ fontSize: 15 }}>{c.name}</div>
            <div style={{ marginTop: 8 }}>
              <span className="titlebar-badge">{c.status}</span>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
