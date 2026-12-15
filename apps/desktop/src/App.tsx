import { useEffect } from "react";
import { BuddyProvider, useBuddy } from "./context/BuddyContext";
import { TitleBar } from "./components/TitleBar";
import { Sidebar, NAV_ITEMS } from "./components/Sidebar";
import { StatusBar } from "./components/StatusBar";
import { CommandPalette } from "./components/CommandPalette";
import { ToastContainer } from "./components/ToastContainer";
import { OverviewScreen } from "./screens/OverviewScreen";
import { ChatScreen } from "./screens/ChatScreen";
import { SessionsScreen } from "./screens/SessionsScreen";
import { ActivityScreen } from "./screens/ActivityScreen";
import { TasksScreen } from "./screens/TasksScreen";
import { AutomationsScreen } from "./screens/AutomationsScreen";
import { AgentsScreen } from "./screens/AgentsScreen";
import { ModelsScreen } from "./screens/ModelsScreen";
import { MemoryScreen } from "./screens/MemoryScreen";
import { SkillsScreen } from "./screens/SkillsScreen";
import { ConnectionsScreen } from "./screens/ConnectionsScreen";
import { LogsScreen } from "./screens/LogsScreen";
import { SettingsScreen } from "./screens/SettingsScreen";

function DesktopShell() {
  const { activeScreen, setActiveScreen, paletteOpen, setPaletteOpen } = useBuddy();

  useEffect(() => {
    const shortcutTargets = NAV_ITEMS.filter((i) => i.shortcut);
    const onKeyDown = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement | null;
      const isEditable =
        target &&
        (target.tagName === "INPUT" ||
          target.tagName === "TEXTAREA" ||
          target.isContentEditable);

      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setPaletteOpen(!paletteOpen);
        return;
      }

      if (isEditable) return;

      if ((e.ctrlKey || e.metaKey) && e.key >= "1" && e.key <= "7") {
        const idx = Number(e.key) - 1;
        if (shortcutTargets[idx]) {
          e.preventDefault();
          setActiveScreen(shortcutTargets[idx].id);
        }
      }
    };

    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [paletteOpen, setPaletteOpen, setActiveScreen]);

  return (
    <div className="desktop-root">
      <TitleBar />
      <div className="workspace-body">
        <Sidebar />
        <div className="content-column">
          <StatusBar />
          <main className="main-workspace">
            {activeScreen === "overview" && <OverviewScreen />}
            {activeScreen === "chat" && <ChatScreen />}
            {activeScreen === "sessions" && <SessionsScreen />}
            {activeScreen === "activity" && <ActivityScreen />}
            {activeScreen === "tasks" && <TasksScreen />}
            {activeScreen === "automations" && <AutomationsScreen />}
            {activeScreen === "agents" && <AgentsScreen />}
            {activeScreen === "models" && <ModelsScreen />}
            {activeScreen === "memory" && <MemoryScreen />}
            {activeScreen === "skills" && <SkillsScreen />}
            {activeScreen === "connections" && <ConnectionsScreen />}
            {activeScreen === "logs" && <LogsScreen />}
            {activeScreen === "settings" && <SettingsScreen />}
          </main>
        </div>
      </div>
      <CommandPalette />
      <ToastContainer />
    </div>
  );
}

export default function App() {
  return (
    <BuddyProvider>
      <DesktopShell />
    </BuddyProvider>
  );
}
