import React, { createContext, useCallback, useContext, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type {
  ActivityEvent,
  AgentState,
  AgentTask,
  AppInfo,
  BuddySettings,
  ChatMessageItem,
  ChatSession,
  ConnectionState,
  PermissionDecision,
  ScreenId,
  ToastItem,
} from "../types/buddy";

interface BuddyContextValue {
  appInfo: AppInfo | null;
  activeScreen: ScreenId;
  setActiveScreen: (screen: ScreenId) => void;
  sidebarCollapsed: boolean;
  setSidebarCollapsed: (v: boolean) => void;
  theme: "dark" | "light";
  toggleTheme: () => void;
  paletteOpen: boolean;
  setPaletteOpen: (v: boolean) => void;
  settings: BuddySettings;
  updateSettings: (patch: Partial<BuddySettings>) => void;
  connectionState: ConnectionState;
  ollamaConnected: boolean;
  ollamaModels: string[];
  refreshOllama: () => Promise<void>;
  agentState: AgentState;
  sessions: ChatSession[];
  activeSessionId: string;
  setActiveSessionId: (id: string) => void;
  renameSession: (id: string, title: string) => void;
  archiveSession: (id: string) => void;
  messages: ChatMessageItem[];
  sendMessage: (text: string) => void;
  newConversation: () => void;
  stopAgent: () => void;
  resolvePermission: (messageId: string, decision: PermissionDecision) => void;
  sessionApprovals: string[];
  tasks: AgentTask[];
  cancelTask: (taskId: string) => void;
  activities: ActivityEvent[];
  toasts: ToastItem[];
  addToast: (toast: Omit<ToastItem, "id">) => void;
  dismissToast: (id: string) => void;
}

const BuddyContext = createContext<BuddyContextValue | null>(null);

const INITIAL_MESSAGES: ChatMessageItem[] = [
  {
    id: "welcome-1",
    role: "assistant",
    content:
      "BUDDY Control Center (M2.3) is online.\n\n- **AI Providers**: Not connected yet (M3 will wire Ollama `qwen3.5:2b` and cloud adapters).\n- **Demo Mode**: Send a message below to test **streaming**, **tool execution cards**, **permission gates**, and **Stop cancellation**.",
    timestamp: new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }),
    isSimulated: true,
  },
];

const INITIAL_SESSIONS: ChatSession[] = [
  {
    id: "session-main",
    title: "Main Workstation",
    agentName: "Buddy Core",
    model: "qwen3.5:2b",
    updatedAt: "Just now",
    status: "active",
    messages: INITIAL_MESSAGES,
  },
  {
    id: "session-rust",
    title: "Rust Workspace Audit",
    agentName: "Code Inspector",
    model: "qwen3.5:2b",
    updatedAt: "Today",
    status: "idle",
    messages: [
      {
        id: "rust-1",
        role: "assistant",
        content: "Simulated session: 9 Rust crates verified in `D:\\Buddy\\crates`.",
        timestamp: "10:15 AM",
        isSimulated: true,
      },
    ],
  },
];

const INITIAL_TASKS: AgentTask[] = [
  {
    id: "task-sim-1",
    title: "Inspect D:\\Buddy workspace structure (Simulated)",
    status: "completed",
    progress: 100,
    createdAt: "10:15 AM",
    isSimulated: true,
    logs: [
      { time: "10:15:01", message: "Started simulated workspace scan", level: "info" },
      { time: "10:15:03", message: "Found 9 Rust crates in crates/", level: "info" },
      { time: "10:15:04", message: "Completed scan", level: "info" },
    ],
  },
  {
    id: "task-sim-2",
    title: "Benchmark local Ollama readiness (Simulated)",
    status: "pending",
    progress: 0,
    createdAt: "10:20 AM",
    isSimulated: true,
    logs: [{ time: "10:20:00", message: "Waiting for M3 Ollama integration", level: "warn" }],
  },
];

const INITIAL_ACTIVITIES: ActivityEvent[] = [
  {
    id: "act-1",
    time: "10:15:00",
    type: "system",
    title: "Control Center initialized",
    detail: "Tauri 2 + Rust core bridge online",
  },
  {
    id: "act-2",
    time: "10:15:02",
    type: "model",
    title: "Model selected: qwen3.5:2b",
    detail: "Local-only privacy mode active (Ollama not yet connected)",
  },
];

export function BuddyProvider({ children }: { children: React.ReactNode }) {
  const [appInfo, setAppInfo] = useState<AppInfo | null>(null);
  const [activeScreen, setActiveScreen] = useState<ScreenId>("chat");
  const [sidebarCollapsed, setSidebarCollapsedState] = useState<boolean>(() => {
    try {
      return localStorage.getItem("buddy.sidebarCollapsed") === "true";
    } catch {
      return false;
    }
  });
  const [theme, setTheme] = useState<"dark" | "light">(() => {
    try {
      return localStorage.getItem("buddy.theme") === "light" ? "light" : "dark";
    } catch {
      return "dark";
    }
  });

  useEffect(() => {
    document.documentElement.setAttribute("data-theme", theme);
    try {
      localStorage.setItem("buddy.theme", theme);
    } catch {
      // ignore
    }
  }, [theme]);

  const setSidebarCollapsed = useCallback((v: boolean) => {
    setSidebarCollapsedState(v);
    try {
      localStorage.setItem("buddy.sidebarCollapsed", String(v));
    } catch {
      // ignore
    }
  }, []);

  const toggleTheme = useCallback(() => {
    setTheme((t) => (t === "dark" ? "light" : "dark"));
  }, []);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [settings, setSettings] = useState<BuddySettings>({
    provider: "local",
    localModel: "qwen3.5:2b",
    cloudProvider: "Gemini (Free Tier)",
    localOnlyMode: true,
    enableNotifications: true,
    compactSidebar: false,
  });
  const [agentState, setAgentState] = useState<AgentState>("idle");
  const [ollamaConnected, setOllamaConnected] = useState(false);
  const [ollamaModels, setOllamaModels] = useState<string[]>([]);
  const [sessions, setSessions] = useState<ChatSession[]>(INITIAL_SESSIONS);
  const [activeSessionId, setActiveSessionId] = useState<string>("session-main");
  const [sessionApprovals, setSessionApprovals] = useState<string[]>([]);
  const [tasks, setTasks] = useState<AgentTask[]>(INITIAL_TASKS);
  const [activities, setActivities] = useState<ActivityEvent[]>(INITIAL_ACTIVITIES);
  const [toasts, setToasts] = useState<ToastItem[]>([]);

  const abortRef = useRef<AbortController | null>(null);

  const activeSession = sessions.find((s) => s.id === activeSessionId) ?? sessions[0];
  const messages = activeSession?.messages ?? [];

  const refreshOllama = useCallback(async () => {
    try {
      const res = await invoke<{ connected: boolean; models: string[]; error?: string | null }>(
        "check_ollama_health"
      );
      setOllamaConnected(res.connected);
      setOllamaModels(res.models ?? []);
    } catch {
      setOllamaConnected(false);
      setOllamaModels([]);
    }
  }, []);

  useEffect(() => {
    invoke<AppInfo>("get_app_info")
      .then(setAppInfo)
      .catch(() => {
        setAppInfo({
          name: "BUDDY",
          version: "0.1.0",
          status: "Browser preview (Tauri IPC unavailable)",
        });
      });
    refreshOllama();
  }, [refreshOllama]);

  const addToast = useCallback(
    (toast: Omit<ToastItem, "id">) => {
      if (!settings.enableNotifications) return;
      const id = `toast-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`;
      setToasts((prev) => [...prev, { ...toast, id }]);
      setTimeout(() => {
        setToasts((prev) => prev.filter((t) => t.id !== id));
      }, 3500);
    },
    [settings.enableNotifications]
  );

  const dismissToast = useCallback((id: string) => {
    setToasts((prev) => prev.filter((t) => t.id !== id));
  }, []);

  const updateSettings = useCallback(
    (patch: Partial<BuddySettings>) => {
      setSettings((prev) => {
        const next = { ...prev, ...patch };
        if (next.localOnlyMode && next.provider === "cloud") {
          next.provider = "local";
        }
        return next;
      });
      addToast({ title: "Settings updated (UI state)", variant: "info" });
    },
    [addToast]
  );

  const connectionState: ConnectionState =
    settings.provider === "cloud"
      ? "not_configured"
      : ollamaConnected
      ? "connected"
      : "offline";

  const stopAgent = useCallback(() => {
    invoke("stop_generation").catch(() => {});
    if (abortRef.current) {
      abortRef.current.abort();
      abortRef.current = null;
    }
    setAgentState("idle");
    setSessions((prev) =>
      prev.map((s) =>
        s.id === activeSessionId
          ? {
              ...s,
              messages: s.messages.map((m) =>
                m.isStreaming
                  ? { ...m, isStreaming: false, content: m.content + "\n\n*[Generation stopped by user]*" }
                  : m
              ),
            }
          : s
      )
    );
    setActivities((prev) => [
      {
        id: `act-${Date.now()}`,
        time: new Date().toLocaleTimeString(),
        type: "agent",
        title: "Agent stopped by user",
        detail: "Active stream cancelled",
      },
      ...prev,
    ]);
    addToast({ title: "Agent stopped", description: "Active stream cancelled.", variant: "warning" });
  }, [activeSessionId, addToast]);

  const sendMessage = useCallback(
    (text: string) => {
      const trimmed = text.trim();
      if (!trimmed) return;

      if (abortRef.current) {
        abortRef.current.abort();
      }
      const controller = new AbortController();
      abortRef.current = controller;

      const now = new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
      const userMsg: ChatMessageItem = {
        id: `u-${Date.now()}`,
        role: "user",
        content: trimmed,
        timestamp: now,
      };

      const assistantId = `a-${Date.now() + 1}`;
      const assistantMsg: ChatMessageItem = {
        id: assistantId,
        role: "assistant",
        content: "",
        timestamp: now,
        isStreaming: true,
        isSimulated: true,
        toolEvents: [
          {
            id: `tool-${Date.now()}`,
            toolName: "workspace.inspect",
            description: "Simulated read-only workspace check",
            status: "running",
            timestamp: now,
          },
        ],
        permissionRequest: {
          id: `perm-${Date.now()}`,
          action: "fs.read_file",
          scope: "fs:read:D:\\Buddy\\Cargo.toml",
          description: "Read Cargo.toml to inspect workspace crates (Simulated)",
          riskLevel: "low",
          decision: "pending",
          timestamp: now,
        },
      };

      const targetSessionId = activeSessionId;
      const historyForOllama = [...messages, userMsg].map((m) => ({
        role: m.role,
        content: m.content,
      }));

      setSessions((prev) =>
        prev.map((s) =>
          s.id === targetSessionId
            ? { ...s, updatedAt: "Just now", messages: [...s.messages, userMsg, assistantMsg] }
            : s
        )
      );
      setAgentState("running");

      if (ollamaConnected && settings.provider === "local") {
        let unlistenChunk: (() => void) | undefined;
        let unlistenDone: (() => void) | undefined;
        let unlistenErr: (() => void) | undefined;

        const cleanup = () => {
          unlistenChunk?.();
          unlistenDone?.();
          unlistenErr?.();
        };

        Promise.all([
          listen<string>("ai:stream:chunk", (ev) => {
            setSessions((prev) =>
              prev.map((s) =>
                s.id === targetSessionId
                  ? {
                      ...s,
                      messages: s.messages.map((m) =>
                        m.id === assistantId
                          ? { ...m, content: m.content + ev.payload, isSimulated: false }
                          : m
                      ),
                    }
                  : s
              )
            );
          }),
          listen("ai:stream:done", () => {
            setSessions((prev) =>
              prev.map((s) =>
                s.id === targetSessionId
                  ? {
                      ...s,
                      messages: s.messages.map((m) =>
                        m.id === assistantId ? { ...m, isStreaming: false, isSimulated: false } : m
                      ),
                    }
                  : s
              )
            );
            setAgentState("idle");
            abortRef.current = null;
            cleanup();
          }),
          listen<string>("ai:stream:error", (ev) => {
            setSessions((prev) =>
              prev.map((s) =>
                s.id === targetSessionId
                  ? {
                      ...s,
                      messages: s.messages.map((m) =>
                        m.id === assistantId
                          ? {
                              ...m,
                              content: m.content + `\n\n[Ollama error: ${ev.payload}]`,
                              isStreaming: false,
                              isSimulated: false,
                            }
                          : m
                      ),
                    }
                  : s
              )
            );
            setAgentState("idle");
            abortRef.current = null;
            cleanup();
          }),
        ]).then(([u1, u2, u3]) => {
          unlistenChunk = u1;
          unlistenDone = u2;
          unlistenErr = u3;
          invoke("ollama_chat_stream", {
            model: settings.localModel,
            messages: historyForOllama,
          }).catch(() => {
            cleanup();
          });
        });
        return;
      }

      const fullReply =
        `[Simulated Response — M3 AI Brain not yet connected]\n\nYou asked: "${trimmed}"\n\nHere is a sample Rust check command:\n\`\`\`powershell\ncargo check --workspace\n\`\`\`\nUse the **Permission Card** below to test Approve / Deny / Allow for session.`;

      let idx = 0;
      const interval = setInterval(() => {
        if (controller.signal.aborted) {
          clearInterval(interval);
          return;
        }
        idx += 12;
        const slice = fullReply.slice(0, idx);
        const done = idx >= fullReply.length;
        setSessions((prev) =>
          prev.map((s) =>
            s.id === targetSessionId
              ? {
                  ...s,
                  messages: s.messages.map((m) =>
                    m.id === assistantId
                      ? {
                          ...m,
                          content: slice,
                          isStreaming: !done,
                          toolEvents: m.toolEvents?.map((t) =>
                            done
                              ? {
                                  ...t,
                                  status: "completed",
                                  output: "Simulated output: 9 crates verified in D:\\Buddy\\crates",
                                }
                              : t
                          ),
                        }
                      : m
                  ),
                }
              : s
          )
        );
        if (done) {
          clearInterval(interval);
          setAgentState("idle");
          abortRef.current = null;
        }
      }, 45);
    },
    [activeSessionId]
  );

  const newConversation = useCallback(() => {
    stopAgent();
    const newId = `session-${Date.now()}`;
    const newSession: ChatSession = {
      id: newId,
      title: `Session ${sessions.length + 1}`,
      agentName: "Buddy Core",
      model: settings.localModel,
      updatedAt: "Just now",
      status: "active",
      messages: INITIAL_MESSAGES,
    };
    setSessions((prev) => [newSession, ...prev]);
    setActiveSessionId(newId);
    addToast({ title: "New session created", variant: "info" });
  }, [stopAgent, sessions.length, settings.localModel, addToast]);

  const renameSession = useCallback((id: string, title: string) => {
    setSessions((prev) => prev.map((s) => (s.id === id ? { ...s, title } : s)));
  }, []);

  const archiveSession = useCallback(
    (id: string) => {
      setSessions((prev) => prev.map((s) => (s.id === id ? { ...s, status: "archived" } : s)));
      addToast({ title: "Session archived", variant: "info" });
    },
    [addToast]
  );

  const resolvePermission = useCallback(
    (messageId: string, decision: PermissionDecision) => {
      setSessions((prev) =>
        prev.map((s) =>
          s.id === activeSessionId
            ? {
                ...s,
                messages: s.messages.map((m) => {
                  if (m.id !== messageId || !m.permissionRequest) return m;
                  if (decision === "session_approved") {
                    const scope = m.permissionRequest.scope;
                    setSessionApprovals((sa) => (sa.includes(scope) ? sa : [...sa, scope]));
                  }
                  return {
                    ...m,
                    permissionRequest: { ...m.permissionRequest, decision },
                  };
                }),
              }
            : s
        )
      );
      addToast({
        title: `Permission ${decision.replace("_", " ")}`,
        variant: decision === "denied" ? "warning" : "success",
      });
    },
    [activeSessionId, addToast]
  );

  const cancelTask = useCallback(
    (taskId: string) => {
      setTasks((prev) =>
        prev.map((t) =>
          t.id === taskId
            ? {
                ...t,
                status: "cancelled",
                logs: [
                  ...t.logs,
                  { time: new Date().toLocaleTimeString(), message: "Task cancelled by user", level: "warn" },
                ],
              }
            : t
        )
      );
      addToast({ title: "Task cancelled", variant: "warning" });
    },
    [addToast]
  );

  return (
    <BuddyContext.Provider
      value={{
        appInfo,
        activeScreen,
        setActiveScreen,
        sidebarCollapsed,
        setSidebarCollapsed,
        theme,
        toggleTheme,
        paletteOpen,
        setPaletteOpen,
        settings,
        updateSettings,
        connectionState,
        ollamaConnected,
        ollamaModels,
        refreshOllama,
        agentState,
        sessions,
        activeSessionId,
        setActiveSessionId,
        renameSession,
        archiveSession,
        messages,
        sendMessage,
        newConversation,
        stopAgent,
        resolvePermission,
        sessionApprovals,
        tasks,
        cancelTask,
        activities,
        toasts,
        addToast,
        dismissToast,
      }}
    >
      {children}
    </BuddyContext.Provider>
  );
}

export function useBuddy() {
  const ctx = useContext(BuddyContext);
  if (!ctx) throw new Error("useBuddy must be used within BuddyProvider");
  return ctx;
}
