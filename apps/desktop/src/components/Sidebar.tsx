import {
  MessageSquare,
  FolderKanban,
  Bot,
  Activity,
  Clock,
  CheckSquare,
  Inbox,
  Database,
  Plug,
  Puzzle,
  Settings,
  PanelLeftClose,
  PanelLeftOpen,
} from "lucide-react";
import { useBuddy } from "../context/BuddyContext";
import type { ScreenId } from "../types/buddy";

export interface NavItemDef {
  id: ScreenId;
  label: string;
  group: "YOUR SPACE" | "YOUR WORK" | "INTELLIGENCE";
  shortcut?: string;
  icon: typeof MessageSquare;
}

export const NAV_ITEMS: NavItemDef[] = [
  { id: "chat", label: "Chat", group: "YOUR SPACE", shortcut: "Ctrl+1", icon: MessageSquare },
  { id: "sessions", label: "Projects", group: "YOUR SPACE", shortcut: "Ctrl+2", icon: FolderKanban },
  { id: "agents", label: "Agents", group: "YOUR SPACE", shortcut: "Ctrl+3", icon: Bot },

  { id: "activity", label: "Activity", group: "YOUR WORK", shortcut: "Ctrl+4", icon: Activity },
  { id: "automations", label: "Schedules", group: "YOUR WORK", icon: Clock },
  { id: "tasks", label: "Tasks", group: "YOUR WORK", shortcut: "Ctrl+5", icon: CheckSquare },
  { id: "overview", label: "Inbox", group: "YOUR WORK", icon: Inbox },

  { id: "memory", label: "Memory", group: "INTELLIGENCE", shortcut: "Ctrl+6", icon: Database },
  { id: "connections", label: "Connections", group: "INTELLIGENCE", icon: Plug },
  { id: "skills", label: "Skills", group: "INTELLIGENCE", icon: Puzzle },
  { id: "settings", label: "Settings", group: "INTELLIGENCE", shortcut: "Ctrl+7", icon: Settings },
];

const GROUPS: NavItemDef["group"][] = ["YOUR SPACE", "YOUR WORK", "INTELLIGENCE"];

export function Sidebar() {
  const { activeScreen, setActiveScreen, sidebarCollapsed, setSidebarCollapsed } = useBuddy();

  return (
    <aside className={`sidebar ${sidebarCollapsed ? "collapsed" : ""}`}>
      <div className="sidebar-header">
        {!sidebarCollapsed && (
          <span style={{ fontSize: 11, fontWeight: 700, color: "var(--text-muted)" }}>
            WORKSPACE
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
