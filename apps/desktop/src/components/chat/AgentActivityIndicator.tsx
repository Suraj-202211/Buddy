export function AgentActivityIndicator({ active }: { active: boolean }) {
  if (!active) return null;

  return (
    <div
      style={{
        display: "inline-flex",
        alignItems: "center",
        gap: 6,
        fontSize: 11,
        color: "var(--accent-secondary)",
      }}
    >
      <span className="dot running" />
      <span>Streaming response...</span>
    </div>
  );
}
