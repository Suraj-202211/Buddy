import { useBuddy } from "../context/BuddyContext";

export function LogsScreen() {
  const { activities } = useBuddy();

  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">Logs</h1>
          <p className="page-subtitle">System & audit log stream (Secrets redacted)</p>
        </div>
      </div>

      <div className="card" style={{ fontFamily: "Cascadia Code, Consolas, monospace", fontSize: 12 }}>
        {activities.map((a) => (
          <div key={a.id} style={{ padding: "4px 0", borderBottom: "1px solid var(--border-subtle)" }}>
            <span style={{ color: "var(--text-muted)" }}>[{a.time}]</span>{" "}
            <span style={{ color: "var(--accent-primary)" }}>[{a.type.toUpperCase()}]</span>{" "}
            <span>{a.title} — {a.detail}</span>
          </div>
        ))}
      </div>
    </div>
  );
}
