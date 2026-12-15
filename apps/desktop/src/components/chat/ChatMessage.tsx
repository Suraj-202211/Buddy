import { useState } from "react";
import { Check, Copy } from "lucide-react";
import type { ChatMessageItem, PermissionDecision } from "../../types/buddy";
import { ToolExecutionCard } from "./ToolExecutionCard";
import { PermissionApprovalCard } from "./PermissionApprovalCard";
import { AgentActivityIndicator } from "./AgentActivityIndicator";

interface Props {
  message: ChatMessageItem;
  onResolvePermission: (messageId: string, decision: PermissionDecision) => void;
}

function renderContentWithCodeBlocks(content: string) {
  const parts = content.split(/(```[\s\S]*?```)/g);
  return parts.map((part, idx) => {
    if (part.startsWith("```") && part.endsWith("```")) {
      const lines = part.slice(3, -3).split("\n");
      const lang = lines[0]?.trim() || "text";
      const code = lines.slice(1).join("\n");
      return <CodeBlock key={idx} lang={lang} code={code} />;
    }
    return (
      <div key={idx} style={{ whiteSpace: "pre-wrap" }}>
        {part}
      </div>
    );
  });
}

function CodeBlock({ lang, code }: { lang: string; code: string }) {
  const [copied, setCopied] = useState(false);

  const handleCopy = () => {
    navigator.clipboard?.writeText(code);
    setCopied(true);
    setTimeout(() => setCopied(false), 1500);
  };

  return (
    <div className="code-block">
      <div className="code-header">
        <span>{lang}</span>
        <button className="btn-ghost" style={{ padding: "2px 6px", fontSize: 11 }} onClick={handleCopy}>
          {copied ? <Check size={11} /> : <Copy size={11} />}
          <span>{copied ? "Copied" : "Copy"}</span>
        </button>
      </div>
      <pre className="code-pre">
        <code>{code}</code>
      </pre>
    </div>
  );
}

export function ChatMessage({ message, onResolvePermission }: Props) {
  const isUser = message.role === "user";

  return (
    <div className={`chat-row ${message.role}`}>
      <div className={`chat-avatar ${message.role}`}>
        {isUser ? "U" : "B"}
      </div>
      <div style={{ minWidth: 0 }}>
        <div className={`chat-bubble ${message.role}`}>
          {renderContentWithCodeBlocks(message.content)}

          {message.toolEvents?.map((ev) => (
            <ToolExecutionCard key={ev.id} event={ev} />
          ))}

          {message.permissionRequest && (
            <PermissionApprovalCard
              request={message.permissionRequest}
              onResolve={(decision) => onResolvePermission(message.id, decision)}
            />
          )}
        </div>
        <div className="chat-meta">
          <span>{isUser ? "You" : "Buddy"}</span>
          <span>{message.timestamp}</span>
          {message.isSimulated && <span className="titlebar-badge">Simulated</span>}
          <AgentActivityIndicator active={Boolean(message.isStreaming)} />
        </div>
      </div>
    </div>
  );
}
