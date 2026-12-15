import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Check, RefreshCw, Trash2, X } from "lucide-react";
import { useBuddy } from "../context/BuddyContext";

interface MemoryRecord {
  id: string;
  memory_type: "working" | "personal" | "project";
  status: "candidate" | "approved" | "disabled";
  content: string;
  metadata: {
    confidence: number;
    project_id?: string | null;
    task_id?: string | null;
  };
}

type MemoryTab = "approved" | "candidate" | "projects";

export function MemoryScreen() {
  const { addToast } = useBuddy();
  const [tab, setTab] = useState<MemoryTab>("approved");
  const [query, setQuery] = useState("");
  const [records, setRecords] = useState<MemoryRecord[]>([]);

  const loadMemories = useCallback(async () => {
    const status = tab === "candidate" ? "candidate" : "approved";
    try {
      const res = await invoke<MemoryRecord[]>("list_memories", { status });
      setRecords(res);
    } catch {
      setRecords([]);
    }
  }, [tab]);

  useEffect(() => {
    loadMemories();
  }, [loadMemories]);

  const handleApprove = async (id: string) => {
    try {
      await invoke("approve_memory_candidate", { id, editedContent: null });
      addToast({ title: "Memory approved", variant: "success" });
      loadMemories();
    } catch {
      addToast({ title: "Failed to approve memory", variant: "error" });
    }
  };

  const handleReject = async (id: string) => {
    try {
      await invoke("reject_memory_candidate", { id });
      addToast({ title: "Candidate rejected", variant: "warning" });
      loadMemories();
    } catch {
      addToast({ title: "Failed to reject candidate", variant: "error" });
    }
  };

  const handleDelete = async (id: string) => {
    if (!window.confirm("Delete this memory permanently?")) return;
    try {
      await invoke("delete_memory_record", { id });
      addToast({ title: "Memory deleted", variant: "info" });
      loadMemories();
    } catch {
      addToast({ title: "Failed to delete memory", variant: "error" });
    }
  };

  const filtered = records.filter((m) => {
    if (tab === "projects" && m.memory_type !== "project") return false;
    return m.content.toLowerCase().includes(query.toLowerCase());
  });

  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">Memory Center</h1>
          <p className="page-subtitle">
            SQLite-backed Working, Personal & Project memory (Rust-enforced)
          </p>
        </div>
        <div style={{ display: "flex", gap: 6 }}>
          {(["approved", "candidate", "projects"] as const).map((t) => (
            <button
              key={t}
              className={tab === t ? "btn-primary" : "btn-ghost"}
              onClick={() => setTab(t)}
            >
              {t === "approved" ? "Approved" : t === "candidate" ? "Candidates" : "Projects"}
            </button>
          ))}
          <button className="btn-ghost" onClick={loadMemories} title="Refresh">
            <RefreshCw size={13} />
          </button>
        </div>
      </div>

      <input
        className="palette-input"
        style={{ borderRadius: 8, border: "1px solid var(--border-subtle)", marginBottom: 12 }}
        placeholder="Search memories..."
        value={query}
        onChange={(e) => setQuery(e.target.value)}
      />

      {filtered.length === 0 ? (
        <div className="card" style={{ color: "var(--text-muted)", textAlign: "center", padding: 24 }}>
          No {tab} memories found in SQLite.
        </div>
      ) : (
        <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
          {filtered.map((m) => (
            <div
              key={m.id}
              className="card"
              style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 12 }}
            >
              <div>
                <div>{m.content}</div>
                <div style={{ fontSize: 11, color: "var(--text-muted)", marginTop: 4 }}>
                  Type: {m.memory_type} · Confidence: {Math.round(m.metadata.confidence * 100)}%
                  {m.metadata.project_id ? ` · Project: ${m.metadata.project_id}` : ""}
                </div>
              </div>
              <div style={{ display: "flex", gap: 6 }}>
                {tab === "candidate" ? (
                  <>
                    <button className="btn-primary" onClick={() => handleApprove(m.id)}>
                      <Check size={12} />
                      <span>Approve</span>
                    </button>
                    <button className="btn-danger" onClick={() => handleReject(m.id)}>
                      <X size={12} />
                      <span>Reject</span>
                    </button>
                  </>
                ) : (
                  <button className="btn-ghost" onClick={() => handleDelete(m.id)} title="Delete memory">
                    <Trash2 size={12} />
                  </button>
                )}
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
