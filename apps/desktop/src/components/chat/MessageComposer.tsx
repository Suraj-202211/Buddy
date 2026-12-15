import { useState } from "react";
import { Mic, MicOff, Plus, Send, Square } from "lucide-react";

interface Props {
  isStreaming: boolean;
  onSend: (text: string) => void;
  onStop: () => void;
  onNewChat: () => void;
}

export function MessageComposer({ isStreaming, onSend, onStop, onNewChat }: Props) {
  const [text, setText] = useState("");
  const [voiceState, setVoiceState] = useState<"idle" | "listening">("idle");

  const handleSend = () => {
    if (!text.trim() || isStreaming) return;
    onSend(text);
    setText("");
  };

  const handleKeyDown = (e: React.KeyboardEvent<HTMLTextAreaElement>) => {
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      handleSend();
    }
  };

  const toggleVoice = () => {
    setVoiceState((prev) => (prev === "idle" ? "listening" : "idle"));
  };

  return (
    <div className="chat-composer">
      <textarea
        className="chat-textarea"
        placeholder="Ask Buddy anything... (Enter to send, Shift+Enter for newline)"
        value={text}
        onChange={(e) => setText(e.target.value)}
        onKeyDown={handleKeyDown}
      />
      <div className="composer-actions">
        <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
          <button className="btn-ghost" onClick={onNewChat}>
            <Plus size={13} />
            <span>New conversation</span>
          </button>
          <button
            className="btn-ghost"
            onClick={toggleVoice}
            title="Voice input (Simulated — M8 speech recognition not yet connected)"
            style={
              voiceState === "listening"
                ? { borderColor: "var(--accent-secondary)", color: "var(--accent-secondary)" }
                : undefined
            }
          >
            {voiceState === "listening" ? <Mic size={13} /> : <MicOff size={13} />}
            <span>{voiceState === "listening" ? "Listening (Sim)" : "Voice"}</span>
          </button>
        </div>
        <div style={{ display: "flex", gap: 8 }}>
          {isStreaming ? (
            <button className="btn-danger" onClick={onStop}>
              <Square size={12} fill="currentColor" />
              <span>Stop</span>
            </button>
          ) : (
            <button className="btn-primary" onClick={handleSend} disabled={!text.trim()}>
              <Send size={12} />
              <span>Send</span>
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
