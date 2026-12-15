import { Lock, Search, Square } from "lucide-react";
import { useBuddy } from "../context/BuddyContext";

export function StatusBar() {
  const {
    settings,
    updateSettings,
    connectionState,
    agentState,
    stopAgent,
    setPaletteOpen,
  } = useBuddy();

  const providerLabel =
    settings.provider === "local"
      ? `Local: ${settings.localModel}`
      : `Cloud: ${settings.cloudProvider}`;

  const connLabel =
    connectionState === "connected"
      ? "Connected"
      : connectionState === "not_configured"
      ? "Not configured"
      : connectionState === "connecting"
      ? "Connecting"
      : "Offline";

  return (
    <div className="status-bar">
      <div className="status-group">
        <div className="status-chip">
          <span className={`dot ${connectionState === "connected" ? "idle" : connectionState === "offline" ? "offline" : "connecting"}`} />
          <span>{providerLabel}</span>
          <span style={{ color: "var(--text-muted)" }}>· {connLabel}</span>
        </div>

        <button
          className="btn-ghost"
          onClick={() => updateSettings({ localOnlyMode: !settings.localOnlyMode })}
          title="Prevent any cloud-provider requests"
        >
          <Lock size={12} color={settings.localOnlyMode ? "#06b6d4" : "#64748b"} />
          <span>{settings.localOnlyMode ? "Local-Only" : "Hybrid"}</span>
        </button>
      </div>

      <div className="status-group">
        <div className="status-chip">
          <span className={`dot ${agentState === "running" ? "running" : "idle"}`} />
          <span>{agentState === "running" ? "Agent running" : "Idle"}</span>
        </div>

        {agentState === "running" && (
          <button className="btn-danger" onClick={stopAgent}>
            <Square size={11} fill="currentColor" />
            <span>Stop</span>
          </button>
        )}

        <button className="btn-ghost" onClick={() => setPaletteOpen(true)}>
          <Search size={12} />
          <span>Ctrl+K</span>
        </button>
      </div>
    </div>
  );
}
