import { X } from "lucide-react";
import { useBuddy } from "../context/BuddyContext";

export function ToastContainer() {
  const { toasts, dismissToast } = useBuddy();

  if (toasts.length === 0) return null;

  return (
    <div className="toast-container">
      {toasts.map((t) => (
        <div key={t.id} className="toast">
          <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 8 }}>
            <strong style={{ fontSize: 12 }}>{t.title}</strong>
            <button
              className="win-btn"
              style={{ width: 20, height: 20 }}
              onClick={() => dismissToast(t.id)}
              aria-label="Dismiss notification"
            >
              <X size={12} />
            </button>
          </div>
          {t.description && (
            <div style={{ fontSize: 11, color: "var(--text-secondary)", marginTop: 2 }}>
              {t.description}
            </div>
          )}
        </div>
      ))}
    </div>
  );
}
