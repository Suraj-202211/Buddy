import { useState } from "react";
import { Mic, MicOff } from "lucide-react";

export function VoiceScreen() {
  const [voiceState, setVoiceState] = useState<"idle" | "listening" | "processing">("idle");

  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">Voice</h1>
          <p className="page-subtitle">
            Speech recognition & TTS are not yet connected (scheduled for M8)
          </p>
        </div>
      </div>

      <div className="card" style={{ maxWidth: 480, textAlign: "center", padding: 28 }}>
        <div style={{ marginBottom: 12 }}>
          {voiceState === "listening" ? (
            <Mic size={32} color="var(--accent-secondary)" />
          ) : (
            <MicOff size={32} color="var(--text-muted)" />
          )}
        </div>
        <div className="card-value" style={{ marginBottom: 8, textTransform: "capitalize" }}>
          {voiceState} (Simulated)
        </div>
        <div style={{ display: "flex", justifyContent: "center", gap: 8, marginTop: 14 }}>
          <button className="btn-primary" onClick={() => setVoiceState("listening")}>
            Simulate Listen
          </button>
          <button className="btn-ghost" onClick={() => setVoiceState("processing")}>
            Simulate Process
          </button>
          <button className="btn-ghost" onClick={() => setVoiceState("idle")}>
            Idle
          </button>
        </div>
      </div>
    </div>
  );
}
