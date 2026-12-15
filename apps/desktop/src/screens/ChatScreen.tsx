import { useState } from "react";
import { PanelRightClose, PanelRightOpen, RefreshCw } from "lucide-react";
import { useBuddy } from "../context/BuddyContext";
import { ChatMessage } from "../components/chat/ChatMessage";
import { MessageComposer } from "../components/chat/MessageComposer";

export function ChatScreen() {
  const {
    sessions,
    activeSessionId,
    setActiveSessionId,
    messages,
    agentState,
    settings,
    sessionApprovals,
    sendMessage,
    stopAgent,
    newConversation,
    resolvePermission,
  } = useBuddy();

  const [detailsOpen, setDetailsOpen] = useState(false);

  const activeSession = sessions.find((s) => s.id === activeSessionId) ?? sessions[0];
  const activeSessions = sessions.filter((s) => s.status !== "archived");

  return (
    <div className="chat-3col">
      <div className="chat-layout" style={{ flex: 1, minWidth: 0 }}>
        <div className="page-header" style={{ marginBottom: 10 }}>
          <div>
            <h1 className="page-title">Chat</h1>
            <p className="page-subtitle">
              Direct Buddy workstation session · {settings.provider === "local" ? settings.localModel : settings.cloudProvider}
            </p>
          </div>
          <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
            <select
              value={activeSessionId}
              onChange={(e) => setActiveSessionId(e.target.value)}
              style={{
                padding: "5px 10px",
                background: "var(--bg-elevated)",
                color: "var(--text-primary)",
                border: "1px solid var(--border-subtle)",
                borderRadius: 6,
                fontSize: 12,
              }}
            >
              {activeSessions.map((s) => (
                <option key={s.id} value={s.id}>
                  {s.agentName}: {s.title}
                </option>
              ))}
            </select>
            <button className="btn-ghost" onClick={newConversation} title="New session">
              <RefreshCw size={13} />
            </button>
            <button
              className="btn-ghost"
              onClick={() => setDetailsOpen(!detailsOpen)}
              title="Toggle session details"
            >
              {detailsOpen ? <PanelRightClose size={14} /> : <PanelRightOpen size={14} />}
              <span>Details</span>
            </button>
          </div>
        </div>

        <div className="chat-thread">
          {messages.map((msg) => (
            <ChatMessage
              key={msg.id}
              message={msg}
              onResolvePermission={resolvePermission}
            />
          ))}
        </div>

        <MessageComposer
          isStreaming={agentState === "running"}
          onSend={sendMessage}
          onStop={stopAgent}
          onNewChat={newConversation}
        />
      </div>

      {detailsOpen && (
        <aside className="details-panel">
          <div className="card-label">Session Details</div>
          <div style={{ fontSize: 12, marginBottom: 12, lineHeight: 1.7 }}>
            <div><strong>Agent:</strong> {activeSession?.agentName}</div>
            <div><strong>Model:</strong> {settings.localModel}</div>
            <div><strong>Mode:</strong> {settings.localOnlyMode ? "Local-Only" : "Hybrid"}</div>
            <div><strong>Status:</strong> {agentState}</div>
          </div>

          <div className="card-label">Session Approvals ({sessionApprovals.length})</div>
          {sessionApprovals.length === 0 ? (
            <div style={{ fontSize: 11, color: "var(--text-muted)" }}>
              No scoped session approvals yet.
            </div>
          ) : (
            <div style={{ display: "flex", flexDirection: "column", gap: 4 }}>
              {sessionApprovals.map((scope) => (
                <code key={scope} style={{ fontSize: 11, color: "var(--accent-primary)" }}>
                  {scope}
                </code>
              ))}
            </div>
          )}
        </aside>
      )}
    </div>
  );
}
