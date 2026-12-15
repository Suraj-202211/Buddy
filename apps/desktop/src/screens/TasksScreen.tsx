import { useState } from "react";
import { ChevronDown, ChevronRight, Square } from "lucide-react";
import { useBuddy } from "../context/BuddyContext";

export function TasksScreen() {
  const { tasks, cancelTask } = useBuddy();
  const [expandedId, setExpandedId] = useState<string | null>(tasks[0]?.id ?? null);

  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">Tasks</h1>
          <p className="page-subtitle">
            Autonomous task queue, execution timeline, and logs (Simulated until M5)
          </p>
        </div>
      </div>

      <div style={{ display: "flex", flexDirection: "column", gap: 10 }}>
        {tasks.map((task) => {
          const isExpanded = expandedId === task.id;
          return (
            <div key={task.id} className="card">
              <div
                style={{
                  display: "flex",
                  alignItems: "center",
                  justifyContent: "space-between",
                  cursor: "pointer",
                }}
                onClick={() => setExpandedId(isExpanded ? null : task.id)}
              >
                <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                  {isExpanded ? <ChevronDown size={14} /> : <ChevronRight size={14} />}
                  <strong style={{ fontSize: 13 }}>{task.title}</strong>
                  <span className="titlebar-badge">{task.status}</span>
                </div>
                <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
                  <span style={{ fontSize: 11, color: "var(--text-muted)" }}>
                    {task.createdAt}
                  </span>
                  {(task.status === "active" || task.status === "pending") && (
                    <button
                      className="btn-danger"
                      onClick={(e) => {
                        e.stopPropagation();
                        cancelTask(task.id);
                      }}
                    >
                      <Square size={10} fill="currentColor" />
                      <span>Cancel</span>
                    </button>
                  )}
                </div>
              </div>

              {isExpanded && (
                <div
                  style={{
                    marginTop: 10,
                    paddingTop: 10,
                    borderTop: "1px solid var(--border-subtle)",
                    fontSize: 12,
                  }}
                >
                  {task.logs.map((log, i) => (
                    <div key={i} style={{ color: "var(--text-secondary)", marginBottom: 4 }}>
                      <code style={{ color: "var(--text-muted)" }}>[{log.time}]</code>{" "}
                      {log.message}
                    </div>
                  ))}
                </div>
              )}
            </div>
          );
        })}
      </div>
    </div>
  );
}
