export type ScreenId =
  | "overview"
  | "chat"
  | "sessions"
  | "activity"
  | "tasks"
  | "automations"
  | "agents"
  | "models"
  | "memory"
  | "skills"
  | "connections"
  | "logs"
  | "settings";

export type ProviderKind = "local" | "cloud";
export type ConnectionState = "connected" | "offline" | "connecting" | "not_configured";
export type AgentState = "idle" | "running";
export type ToolStatus = "running" | "completed" | "failed" | "cancelled";
export type PermissionDecision = "pending" | "approved" | "denied" | "session_approved";

export interface AppInfo {
  name: string;
  version: string;
  status: string;
}

export interface ToolExecutionEvent {
  id: string;
  toolName: string;
  description: string;
  status: ToolStatus;
  output?: string;
  timestamp: string;
}

export interface PermissionRequest {
  id: string;
  action: string;
  scope: string;
  description: string;
  riskLevel: "low" | "medium" | "high";
  decision: PermissionDecision;
  timestamp: string;
}

export interface ChatMessageItem {
  id: string;
  role: "user" | "assistant";
  content: string;
  timestamp: string;
  isStreaming?: boolean;
  isSimulated?: boolean;
  toolEvents?: ToolExecutionEvent[];
  permissionRequest?: PermissionRequest;
}

export interface ChatSession {
  id: string;
  title: string;
  agentName: string;
  model: string;
  updatedAt: string;
  status: "active" | "idle" | "archived";
  messages: ChatMessageItem[];
}

export type TaskStatus = "active" | "pending" | "completed" | "failed" | "cancelled";

export interface AgentTask {
  id: string;
  title: string;
  status: TaskStatus;
  progress: number;
  createdAt: string;
  isSimulated: boolean;
  logs: { time: string; message: string; level: "info" | "warn" | "error" }[];
}

export interface ActivityEvent {
  id: string;
  time: string;
  type: "agent" | "model" | "tool" | "permission" | "system";
  title: string;
  detail: string;
}

export interface ToastItem {
  id: string;
  title: string;
  description?: string;
  variant: "info" | "success" | "warning" | "error";
}

export interface BuddySettings {
  provider: ProviderKind;
  localModel: string;
  cloudProvider: string;
  localOnlyMode: boolean;
  enableNotifications: boolean;
  compactSidebar: boolean;
}
