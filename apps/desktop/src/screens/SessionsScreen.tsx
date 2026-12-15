import { useState } from "react";
import { Archive, MessageSquare, Plus } from "lucide-react";
import { useBuddy } from "../context/BuddyContext";

export function SessionsScreen() {
  const {
    sessions,
    activeSessionId,
    setActiveSessionId,
    setActiveScreen,
    newConversation,
    archiveSession,
  } = useBuddy();
  const [query, setQuery] = useState("");

  const filtered = sessions.filter((s) =>
    s.title.toLowerCase().includes(query.toLowerCase())
  );

  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">Sessions</h1>
          <p className="page-subtitle">
            Manage conversation contexts (In-memory demo until M4 SQLite persistence)
          </p>
        </div>
        <button
          className="btn-primary"
          onClick={() => {
            newConversation();
            setActiveScreen("chat");
          }}
        >
          <Plus size={13} />
          <span>New Session</span>
        </button>
      </div>

      <input
        className="palette-input"
        style={{ borderRadius: 8, border: "1px solid var(--border-subtle)", marginBottom: 12 }}
        placeholder="Search sessions..."
        value={query}
        onChange={(e) => setQuery(e.target.value)}
      />

      <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
        {filtered.map((s) => (
          <div
            key={s.id}
            className="card"
            style={{ display: "flex", alignItems: "center", justifyContent: "space-between" }}
          >
            <div>
              <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                <strong>{s.title}</strong>
                <span className="titlebar-badge">{s.status}</span>
                {s.id === activeSessionId && (
                  <span className="titlebar-badge" style={{ color: "var(--accent-primary)" }}>
                    Current
                  </span>
                )}
              </div>
              <div style={{ fontSize: 11, color: "var(--text-muted)", marginTop: 4 }}>
                Agent: {s.agentName} · Model: {s.model} · {s.messages.length} messages · {s.updatedAt}
              </div>
            </div>
            <div style={{ display: "flex", gap: 8 }}>
              <button
                className="btn-ghost"
                onClick={() => {
                  setActiveSessionId(s.id);
                  setActiveScreen("chat");
                }}
              >
                <MessageSquare size={12} />
                <span>Open</span>
              </button>
              {s.status !== "archived" && (
                <button className="btn-ghost" onClick={() => archiveSession(s.id)}>
                  <Archive size={12} />
                  <span>Archive</span>
                </button>
              )}
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
