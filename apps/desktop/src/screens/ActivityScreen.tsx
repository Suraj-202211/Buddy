import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Pause, Play } from "lucide-react";
import { useBuddy } from "../context/BuddyContext";

export function ActivityScreen() {
  const { activities, addToast } = useBuddy();
  const [filter, setFilter] = useState<string>("all");
  const [runtimeState, setRuntimeState] = useState<string>("running");

  useEffect(() => {
    invoke<string>("get_runtime_state")
      .then(setRuntimeState)
      .catch(() => {});
  }, []);

  const handleIntervene = async (action: "pause" | "resume") => {
    try {
      const res = await invoke<{ accepted: boolean; runtime_state: string; message: string }>(
        "intervene_runtime",
        { action, taskId: null }
      );
      setRuntimeState(res.runtime_state);
      addToast({
        title: res.message,
        variant: res.accepted ? "info" : "warning",
      });
    } catch {
      addToast({ title: "Runtime IPC unavailable", variant: "error" });
    }
  };

  const filtered =
    filter === "all" ? activities : activities.filter((a) => a.type === filter);

  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">Activity & Intervention Center</h1>
          <p className="page-subtitle">
            Runtime state: <strong>{runtimeState}</strong> · Chronological agent & system timeline
          </p>
        </div>
        <div style={{ display: "flex", gap: 6, alignItems: "center" }}>
          <button className="btn-ghost" onClick={() => handleIntervene("pause")}>
            <Pause size={12} />
            <span>Pause</span>
          </button>
          <button className="btn-primary" onClick={() => handleIntervene("resume")}>
            <Play size={12} />
            <span>Resume</span>
          </button>
          {["all", "agent", "model", "system"].map((f) => (
            <button
              key={f}
              className={filter === f ? "btn-primary" : "btn-ghost"}
              onClick={() => setFilter(f)}
            >
              {f}
            </button>
          ))}
        </div>
      </div>

      <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
        {filtered.map((a) => (
          <div key={a.id} className="card" style={{ display: "flex", justifyContent: "space-between" }}>
            <div>
              <strong style={{ fontSize: 13 }}>{a.title}</strong>
              <div style={{ fontSize: 12, color: "var(--text-secondary)", marginTop: 2 }}>
                {a.detail}
              </div>
            </div>
            <div style={{ textAlign: "right" }}>
              <span className="titlebar-badge">{a.type}</span>
              <div style={{ fontSize: 11, color: "var(--text-muted)", marginTop: 4 }}>{a.time}</div>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
