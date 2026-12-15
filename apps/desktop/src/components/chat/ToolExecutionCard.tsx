import { useState } from "react";
import { ChevronDown, ChevronRight, Terminal } from "lucide-react";
import type { ToolExecutionEvent } from "../../types/buddy";

export function ToolExecutionCard({ event }: { event: ToolExecutionEvent }) {
  const [expanded, setExpanded] = useState(false);

  const statusColor =
    event.status === "completed"
      ? "var(--success)"
      : event.status === "failed" || event.status === "cancelled"
      ? "var(--danger)"
      : "var(--accent-secondary)";

  return (
    <div className="tool-card">
      <div
        style={{
          display: "flex",
          alignItems: "center",
          justifyContent: "space-between",
          cursor: event.output ? "pointer" : "default",
        }}
        onClick={() => event.output && setExpanded(!expanded)}
      >
        <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
          <Terminal size={13} color="var(--accent-secondary)" />
          <span style={{ fontWeight: 600, fontSize: 12 }}>{event.toolName}</span>
          <span style={{ color: "var(--text-secondary)", fontSize: 12 }}>
            {event.description}
          </span>
        </div>
        <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
          <span style={{ fontSize: 11, color: statusColor, fontWeight: 600 }}>
            {event.status}
          </span>
          <span style={{ fontSize: 10, color: "var(--text-muted)" }}>{event.timestamp}</span>
          {event.output &&
            (expanded ? <ChevronDown size={13} /> : <ChevronRight size={13} />)}
        </div>
      </div>
      {expanded && event.output && (
        <pre
          style={{
            marginTop: 8,
            padding: 8,
            background: "var(--bg-surface)",
            borderRadius: 4,
            fontSize: 11,
            color: "var(--text-secondary)",
            overflowX: "auto",
          }}
        >
          {event.output}
        </pre>
      )}
    </div>
  );
}
