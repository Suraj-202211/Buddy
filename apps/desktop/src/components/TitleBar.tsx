import { getCurrentWindow } from "@tauri-apps/api/window";
import { Minus, Moon, Square, Sun, X } from "lucide-react";
import { useBuddy } from "../context/BuddyContext";

export function TitleBar() {
  const { theme, toggleTheme } = useBuddy();

  const handleMinimize = () => {
    try {
      getCurrentWindow().minimize();
    } catch {
      // Browser preview fallback
    }
  };

  const handleMaximize = () => {
    try {
      getCurrentWindow().toggleMaximize();
    } catch {
      // Browser preview fallback
    }
  };

  const handleClose = () => {
    try {
      getCurrentWindow().close();
    } catch {
      // Browser preview fallback
    }
  };

  return (
    <header className="titlebar" data-tauri-drag-region>
      <div className="titlebar-left" data-tauri-drag-region>
        <div className="titlebar-logo">B</div>
        <span className="titlebar-title">BUDDY</span>
        <span className="titlebar-badge">Personal AI</span>
      </div>
      <div className="titlebar-controls">
        <button
          className="win-btn"
          onClick={toggleTheme}
          title={theme === "dark" ? "Switch to Light Theme" : "Switch to Dark Theme"}
          aria-label="Toggle theme"
        >
          {theme === "dark" ? <Sun size={14} /> : <Moon size={14} />}
        </button>
        <button className="win-btn" onClick={handleMinimize} aria-label="Minimize">
          <Minus size={14} />
        </button>
        <button className="win-btn" onClick={handleMaximize} aria-label="Maximize">
          <Square size={12} />
        </button>
        <button className="win-btn close" onClick={handleClose} aria-label="Close">
          <X size={14} />
        </button>
      </div>
    </header>
  );
}
