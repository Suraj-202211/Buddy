import { useEffect, useMemo, useState } from "react";
import { useBuddy } from "../context/BuddyContext";
import { NAV_ITEMS } from "./Sidebar";

interface CommandItem {
  id: string;
  label: string;
  category: string;
  action: () => void;
}

export function CommandPalette() {
  const {
    paletteOpen,
    setPaletteOpen,
    setActiveScreen,
    newConversation,
    stopAgent,
    settings,
    updateSettings,
  } = useBuddy();

  const [query, setQuery] = useState("");
  const [selectedIndex, setSelectedIndex] = useState(0);

  const commands: CommandItem[] = useMemo(
    () => [
      ...NAV_ITEMS.map((item) => ({
        id: `nav-${item.id}`,
        label: `Go to ${item.label}`,
        category: "Navigation",
        action: () => setActiveScreen(item.id),
      })),
      {
        id: "cmd-new-chat",
        label: "New Conversation",
        category: "Chat",
        action: () => {
          setActiveScreen("chat");
          newConversation();
        },
      },
      {
        id: "cmd-stop-agent",
        label: "Stop Active Agent",
        category: "Agent",
        action: stopAgent,
      },
      {
        id: "cmd-toggle-local",
        label: settings.localOnlyMode ? "Disable Local-Only Mode" : "Enable Local-Only Mode",
        category: "Privacy",
        action: () => updateSettings({ localOnlyMode: !settings.localOnlyMode }),
      },
    ],
    [setActiveScreen, newConversation, stopAgent, settings.localOnlyMode, updateSettings]
  );

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return commands;
    return commands.filter(
      (c) => c.label.toLowerCase().includes(q) || c.category.toLowerCase().includes(q)
    );
  }, [commands, query]);

  useEffect(() => {
    setSelectedIndex(0);
  }, [query, paletteOpen]);

  useEffect(() => {
    if (!paletteOpen) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        setPaletteOpen(false);
      } else if (e.key === "ArrowDown") {
        e.preventDefault();
        setSelectedIndex((i) => (filtered.length ? (i + 1) % filtered.length : 0));
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        setSelectedIndex((i) => (filtered.length ? (i - 1 + filtered.length) % filtered.length : 0));
      } else if (e.key === "Enter" && filtered[selectedIndex]) {
        e.preventDefault();
        filtered[selectedIndex].action();
        setPaletteOpen(false);
        setQuery("");
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [paletteOpen, filtered, selectedIndex, setPaletteOpen]);

  if (!paletteOpen) return null;

  return (
    <div className="palette-backdrop" onClick={() => setPaletteOpen(false)}>
      <div className="palette-modal" onClick={(e) => e.stopPropagation()}>
        <input
          autoFocus
          className="palette-input"
          placeholder="Type a command or destination..."
          value={query}
          onChange={(e) => setQuery(e.target.value)}
        />
        <div className="palette-list">
          {filtered.length === 0 ? (
            <div style={{ padding: 12, color: "var(--text-muted)" }}>No matching commands</div>
          ) : (
            filtered.map((cmd, idx) => (
              <div
                key={cmd.id}
                className={`palette-item ${idx === selectedIndex ? "selected" : ""}`}
                onClick={() => {
                  cmd.action();
                  setPaletteOpen(false);
                  setQuery("");
                }}
              >
                <span>{cmd.label}</span>
                <span style={{ fontSize: 11, color: "var(--text-muted)" }}>{cmd.category}</span>
              </div>
            ))
          )}
        </div>
      </div>
    </div>
  );
}
