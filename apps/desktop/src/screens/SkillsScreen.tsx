import { useState } from "react";

const INITIAL_SKILLS = [
  { id: "s1", name: "Filesystem Inspector", scope: "fs:read", installed: true, enabled: true },
  { id: "s2", name: "Terminal Runner", scope: "exec:allowlist", installed: true, enabled: false },
  { id: "s3", name: "Browser Automation", scope: "browser:cdp", installed: false, enabled: false },
];

export function SkillsScreen() {
  const [skills, setSkills] = useState(INITIAL_SKILLS);

  const toggleSkill = (id: string) => {
    setSkills((prev) =>
      prev.map((s) => (s.id === id && s.installed ? { ...s, enabled: !s.enabled } : s))
    );
  };

  return (
    <div>
      <div className="page-header">
        <div>
          <h1 className="page-title">Skills</h1>
          <p className="page-subtitle">
            Frontend demo catalogue — real skill registry & sandboxing scheduled for M7
          </p>
        </div>
      </div>

      <div className="card-grid">
        {skills.map((skill) => (
          <div key={skill.id} className="card">
            <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
              <strong>{skill.name}</strong>
              <span className="titlebar-badge">
                {skill.installed ? (skill.enabled ? "Enabled" : "Disabled") : "Unavailable"}
              </span>
            </div>
            <div style={{ fontSize: 11, color: "var(--text-muted)", margin: "8px 0" }}>
              Scope: <code>{skill.scope}</code>
            </div>
            {skill.installed && (
              <button className="btn-ghost" onClick={() => toggleSkill(skill.id)}>
                {skill.enabled ? "Disable" : "Enable"}
              </button>
            )}
          </div>
        ))}
      </div>
    </div>
  );
}
