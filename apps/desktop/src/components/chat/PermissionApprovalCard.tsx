import { ShieldAlert } from "lucide-react";
import type { PermissionDecision, PermissionRequest } from "../../types/buddy";

interface Props {
  request: PermissionRequest;
  onResolve: (decision: PermissionDecision) => void;
}

export function PermissionApprovalCard({ request, onResolve }: Props) {
  const isResolved = request.decision !== "pending";

  return (
    <div className="permission-card">
      <div style={{ display: "flex", alignItems: "center", gap: 8, marginBottom: 4 }}>
        <ShieldAlert size={14} color="var(--warning)" />
        <strong style={{ fontSize: 12 }}>Permission Required: {request.action}</strong>
        <span style={{ marginLeft: "auto", fontSize: 11, color: "var(--text-muted)" }}>
          Scope: <code>{request.scope}</code>
        </span>
      </div>
      <p style={{ fontSize: 12, color: "var(--text-secondary)", marginBottom: 8 }}>
        {request.description}
      </p>

      {isResolved ? (
        <div style={{ fontSize: 11, fontWeight: 600, color: "var(--accent-secondary)" }}>
          Decision: {request.decision.replace("_", " ").toUpperCase()}
        </div>
      ) : (
        <div style={{ display: "flex", gap: 8 }}>
          <button className="btn-primary" onClick={() => onResolve("approved")}>
            Approve
          </button>
          <button className="btn-ghost" onClick={() => onResolve("session_approved")}>
            Allow for session
          </button>
          <button className="btn-danger" onClick={() => onResolve("denied")}>
            Deny
          </button>
        </div>
      )}
    </div>
  );
}
