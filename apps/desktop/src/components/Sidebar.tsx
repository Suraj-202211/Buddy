import {
  LayoutDashboard,
  MessageSquare,
  MessagesSquare,
  Activity,
  CheckSquare,
  Clock,
  Bot,
  Cpu,
  Database,
  Puzzle,
  Plug,
  FileText,
  Settings,
  PanelLeftClose,
  PanelLeftOpen,
} from "lucide-react";
import { useBuddy } from "../context/BuddyContext";
import type { ScreenId } from "../types/buddy";

export interface NavItemDef {
  id: ScreenId;
  label: string;
  group: "WORKSPACE" | "AUTOMATION" | "INTELLIGENCE" | "SYSTEM";
  shortcut?: string;
  icon: typeof LayoutDashboard;
}

export const NAV_ITEMS: NavItemDef[] = [
  { id: "overview", label: "Overview", group: "WORKSPACE", shortcut: "Ctrl+1", icon: LayoutDashboard },
  { id: "chat", label: "Chat", group: "WORKSPACE", shortcut: "Ctrl+2", icon: MessageSquare },
  { id: "sessions", label: "Sessions", group: "WORKSPACE", shortcut: "Ctrl+3", icon: MessagesSquare },

  { id: "activity", label: "Activity", group: "AUTOMATION", shortcut: "Ctrl+4", icon: Activity },
  { id: "tasks", label: "Tasks", group: "AUTOMATION", shortcut: "Ctrl+5", icon: CheckSquare },
  { id: "automations", label: "Automations", group: "AUTOMATION", icon: Clock },

  { id: "agents", label: "Agents", group: "INTELLIGENCE", shortcut: "Ctrl+6", icon: Bot },
  { id: "models", label: "Models", group: "INTELLIGENCE", icon: Cpu },
  { id: "memory", label: "Memory", group: "INTELLIGENCE", icon: Database },
  { id: "skills", label: "Skills", group: "INTELLIGENCE", icon: Puzzle },

  { id: "connections", label: "Connections", group: "SYSTEM", icon: Plug },
  { id: "logs", label: "Logs", group: "SYSTEM", icon: FileText },
  { id: "settings", label: "Settings", group: "SYSTEM", shortcut: "Ctrl+7", icon: Settings },
];

const GROUPS: NavItemDef["group"][] = ["WORKSPACE", "AUTOMATION", "INTELLIGENCE", "SYSTEM"];

export function Sidebar() {
  const { activeScreen, setActiveScreen, sidebarCollapsed, setSidebarCollapsed } = useBuddy();

  return (
    <aside className={`sidebar ${sidebarCollapsed ? "collapsed" : ""}`}>
      <div className="sidebar-header">
        {!sidebarCollapsed && (
          <span style={{ fontSize: 11, fontWeight: 700, color: "var(--accent-primary)" }}>
            CONTROL CENTER
          </span>
        )}
        <button
          className="win-btn"
          onClick={() => setSidebarCollapsed(!sidebarCollapsed)}
          title={sidebarCollapsed ? "Expand sidebar" : "Collapse sidebar"}
          aria-label="Toggle sidebar"
        >
          {sidebarCollapsed ? <PanelLeftOpen size={15} /> : <PanelLeftClose size={15} />}
        </button>
      </div>

      <nav className="nav-list">
        {GROUPS.map((group) => (
          <div key={group}>
            {!sidebarCollapsed && <div className="sidebar-group-label">{group}</div>}
            {NAV_ITEMS.filter((i) => i.group === group).map(({ id, label, shortcut, icon: Icon }) => (
              <button
                key={id}
                className={`nav-item ${activeScreen === id ? "active" : ""}`}
                onClick={() => setActiveScreen(id)}
                title={sidebarCollapsed ? `${label}${shortcut ? ` (${shortcut})` : ""}` : undefined}
              >
                <Icon size={15} />
                {!sidebarCollapsed && (
                  <>
                    <span>{label}</span>
                    {shortcut && <span className="nav-shortcut">{shortcut}</span>}
                  </>
                )}
              </button>
            ))}
          </div>
        ))}
      </nav>
    </aside>
  );
}
