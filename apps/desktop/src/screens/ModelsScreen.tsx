import { useBuddy } from "../context/BuddyContext";

export function ModelsScreen() {
  const { settings, updateSettings } = useBuddy();

  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">Models</h1>
          <p className="page-subtitle">
            Local Ollama & Cloud AI provider configuration (Connection scheduled for M3)
          </p>
        </div>
      </div>

      <div className="card-grid">
        <div className="card">
          <div className="card-label">Local Runtime — Ollama</div>
          <div className="card-value">Not connected</div>
          <p style={{ fontSize: 12, color: "var(--text-secondary)", margin: "6px 0" }}>
            Planned primary model: <code>qwen3.5:2b</code> (CPU-first, 16 GB RAM).
          </p>
          <button
            className={settings.provider === "local" ? "btn-primary" : "btn-ghost"}
            onClick={() => updateSettings({ provider: "local" })}
          >
            {settings.provider === "local" ? "Selected" : "Select Local"}
          </button>
        </div>

        <div className="card">
          <div className="card-label">Cloud — Gemini (Free Tier)</div>
          <div className="card-value">Not configured</div>
          <p style={{ fontSize: 12, color: "var(--text-secondary)", margin: "6px 0" }}>
            {settings.localOnlyMode
              ? "Disabled while Local-Only Privacy Mode is active."
              : "Requires API key configuration in M3."}
          </p>
          <button
            className={settings.provider === "cloud" ? "btn-primary" : "btn-ghost"}
            disabled={settings.localOnlyMode}
            onClick={() => updateSettings({ provider: "cloud" })}
          >
            {settings.provider === "cloud" ? "Selected" : "Select Cloud"}
          </button>
        </div>
      </div>
    </div>
  );
}
