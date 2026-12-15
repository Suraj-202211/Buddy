import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useBuddy } from "../context/BuddyContext";

interface PermissionSnapshot {
  profile: "default" | "restricted" | "custom";
  emergency_pause: boolean;
  behavior_rules: { id: string; instruction: string; enabled: boolean }[];
}

export function SettingsScreen() {
  const { settings, updateSettings, addToast } = useBuddy();
  const [permState, setPermState] = useState<PermissionSnapshot | null>(null);

  useEffect(() => {
    invoke<PermissionSnapshot>("get_permission_state")
      .then(setPermState)
      .catch(() => {});
  }, []);

  const changeProfile = (profile: "default" | "restricted" | "custom") => {
    invoke<PermissionSnapshot>("set_permission_profile", { profile })
      .then((res) => {
        setPermState(res);
        addToast({ title: `Permission profile: ${profile}`, variant: "info" });
      })
      .catch(() => {});
  };

  const togglePause = () => {
    if (!permState) return;
    invoke<PermissionSnapshot>("toggle_emergency_pause", { paused: !permState.emergency_pause })
      .then((res) => {
        setPermState(res);
        addToast({
          title: res.emergency_pause ? "Emergency Pause ACTIVE" : "Emergency Pause cleared",
          variant: res.emergency_pause ? "warning" : "success",
        });
      })
      .catch(() => {});
  };

  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">Settings & Permissions</h1>
          <p className="page-subtitle">
            AI provider settings & Rust-enforced Permission Management (M4.4)
          </p>
        </div>
      </div>

      <div style={{ display: "flex", flexDirection: "column", gap: 12, maxWidth: 640 }}>
        <div className="card">
          <div className="card-label">Permission Profile (Rust-Enforced)</div>
          <div style={{ display: "flex", gap: 8, marginTop: 8 }}>
            {(["default", "restricted", "custom"] as const).map((p) => (
              <button
                key={p}
                className={permState?.profile === p ? "btn-primary" : "btn-ghost"}
                onClick={() => changeProfile(p)}
              >
                {p.toUpperCase()}
              </button>
            ))}
            <button
              className={permState?.emergency_pause ? "btn-danger" : "btn-ghost"}
              style={{ marginLeft: "auto" }}
              onClick={togglePause}
            >
              {permState?.emergency_pause ? "Resume Tools" : "Emergency Pause"}
            </button>
          </div>
        </div>

        <div className="card">
          <div className="card-label">AI Provider Mode</div>
          <div style={{ display: "flex", gap: 8, marginTop: 8 }}>
            <button
              className={settings.provider === "local" ? "btn-primary" : "btn-ghost"}
              onClick={() => updateSettings({ provider: "local" })}
            >
              Local (Ollama)
            </button>
            <button
              className={settings.provider === "cloud" ? "btn-primary" : "btn-ghost"}
              disabled={settings.localOnlyMode}
              onClick={() => updateSettings({ provider: "cloud" })}
            >
              Cloud (Free APIs)
            </button>
          </div>
          {settings.localOnlyMode && (
            <p style={{ fontSize: 11, color: "var(--text-muted)", marginTop: 6 }}>
              Cloud provider is disabled while Local-Only Privacy Mode is active.
            </p>
          )}
        </div>

        <div className="card">
          <div className="card-label">Local Model</div>
          <select
            value={settings.localModel}
            onChange={(e) => updateSettings({ localModel: e.target.value })}
            style={{
              marginTop: 6,
              padding: "6px 10px",
              background: "var(--bg-elevated)",
              color: "var(--text-primary)",
              border: "1px solid var(--border-subtle)",
              borderRadius: 6,
            }}
          >
            <option value="qwen3.5:2b">qwen3.5:2b (Recommended)</option>
            <option value="qwen3.5:0.8b">qwen3.5:0.8b (Lightweight)</option>
          </select>
        </div>

        <div className="card">
          <div className="card-label">Privacy & Notifications</div>
          <label style={{ display: "flex", alignItems: "center", gap: 8, marginTop: 8, cursor: "pointer" }}>
            <input
              type="checkbox"
              checked={settings.localOnlyMode}
              onChange={(e) => updateSettings({ localOnlyMode: e.target.checked })}
            />
            <span>Local-Only Privacy Mode (block cloud requests)</span>
          </label>
          <label style={{ display: "flex", alignItems: "center", gap: 8, marginTop: 8, cursor: "pointer" }}>
            <input
              type="checkbox"
              checked={settings.enableNotifications}
              onChange={(e) => updateSettings({ enableNotifications: e.target.checked })}
            />
            <span>Enable toast notifications</span>
          </label>
        </div>
      </div>
    </div>
  );
}
