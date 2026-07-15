// Domain types shared with the Rust backend. Kept in sync manually with
// src-tauri/src/lib.rs and crates/daedalus-app.

export type Role = "user" | "assistant";

/// Snapshot of an updater check, returned by `updater_check`.
/// Mirrors `src-tauri/src/updater.rs::UpdateInfo`.
export type UpdateInfo = {
  available: boolean;
  currentVersion: string;
  version: string | null;
  notes: string | null;
  date: string | null;
};

/// Payload of the `updater://progress` event.
export type UpdateProgress = {
  downloaded: number;
  total: number | null;
};

/// Detail payload of the `daedalus:install-update` DOM event. Dispatched on the
/// `window` by <UpdateBadge /> when the user clicks "Install & restart" in
/// the in-session popover. <App /> listens for it and swaps the whole UI
/// for <UpdaterLockScreen autoInstall />, which then drives the download +
/// install + auto-restart flow.
export type InstallUpdateEventDetail = {
  info: UpdateInfo;
};

declare global {
  interface WindowEventMap {
    "daedalus:install-update": CustomEvent<InstallUpdateEventDetail>;
  }
}

export type TextPart = {
  type: "text";
  text: string;
  meta?: Record<string, unknown> | null;
};

export type ThinkingPart = {
  type: "thinking";
  text: string;
  meta?: Record<string, unknown> | null;
};

export type ImagePart = {
  type: "image";
  media_type: string;
  data: string;
  meta?: Record<string, unknown> | null;
};

export type ToolCallPart = {
  type: "tool_call";
  id: string;
  name: string;
  input: unknown;
  meta?: Record<string, unknown> | null;
};

export type ToolResultPart = {
  type: "tool_result";
  tool_call_id: string;
  content: string;
  images?: ToolResultImage[];
  is_error?: boolean;
  meta?: {
    file_changes?: FileChange[];
    todo_list?: TodoListState;
    [k: string]: unknown;
  } | null;
};

export type ToolResultImage = {
  media_type: string;
  data: string;
  path?: string | null;
};

export type Part =
  | TextPart
  | ImagePart
  | ThinkingPart
  | ToolCallPart
  | ToolResultPart;

export type QuestionAnswer = string[];

export type ChatMessage = {
  role: Role;
  parts: Part[];
};

export type WorkspaceInfo = {
  path: string;
  name: string;
};

export type ConversationSummary = {
  id: string;
  title: string;
  updatedAtMs: number;
};

export type SavedConversation = {
  id: string;
  workspaceId: string;
  title: string;
  model: ModelRef;
  modeModelSettings: ModeModelSettings;
  systemPrompt: string;
  todoList?: TodoListState;
  planWorkflow: PlanWorkflowState;
  goalWorkflow: GoalWorkflowState;
  history: ChatMessage[];
};

export type UsageStatistics = {
  totalTokens: number;
  inputTokens: number;
  outputTokens: number;
  reasoningTokens: number;
  cacheReadTokens: number;
  cacheCreationTokens: number;
  maxDailyTokens: number;
  longestTaskMs?: number | null;
  currentStreakDays: number;
  longestStreakDays: number;
  runs: number;
  daily: UsageDailyBucket[];
  models: UsageModelBucket[];
  tools: UsageToolBucket[];
};

export type UsageDailyBucket = {
  day: string;
  totalTokens: number;
  inputTokens: number;
  outputTokens: number;
  reasoningTokens: number;
  cacheReadTokens: number;
  cacheCreationTokens: number;
  runs: number;
};

export type UsageModelBucket = {
  provider: string;
  model: string;
  totalTokens: number;
  inputTokens: number;
  outputTokens: number;
  reasoningTokens: number;
  cacheReadTokens: number;
  cacheCreationTokens: number;
  runs: number;
};

export type UsageToolBucket = {
  name: string;
  runs: number;
};

export type TodoStatus = "pending" | "in_progress" | "done";

export type TodoTask = {
  id: string;
  text: string;
  status: TodoStatus;
};

export type TodoListState = {
  active: boolean;
  tasks: TodoTask[];
  nextId: number;
};

export type ModelRef = {
  provider: string;
  name: string;
  effort?: "none" | "low" | "medium" | "high" | "xhigh" | "max" | null;
};

export type AgentMode = "act" | "plan" | "goal" | "daedalus";

export type ServiceTier = "fast";

export type ModeModelSettings = Record<AgentMode, ModelRef> & {
  daedalusExecutor: ModelRef;
};

export type SubAgentConfig = {
  id: string;
  name: string;
  description: string;
  prompt: string;
  model: ModelRef;
  hideForSameModel: boolean;
  enabled: boolean;
};

export type SubAgentSettings = {
  agents: SubAgentConfig[];
};

export type ToolConfig = {
  name: string;
  displayName?: string;
  description: string;
  defaultDescription: string;
  enabled: boolean;
};

export type ImageProvider = "gptImage2" | "nanoBanana2";
export type WebSearchProvider = "linkup" | "classic";

export type ToolSettings = {
  tools: ToolConfig[];
  planModePrompt: string;
  defaultPlanModePrompt: string;
  imageProvider: ImageProvider;
  openaiImageUseSubscription: boolean;
  openaiImageApiKey: string;
  nanoBananaApiKey: string;
  webSearchProvider: WebSearchProvider;
  linkupApiKey: string;
};

export type ProviderConnectionState =
  | "connected"
  | "connecting"
  | "disconnected"
  | "error";

export type OpenAiProviderConnectionState = ProviderConnectionState;

export type OpenAiProviderStatus = {
  connected: boolean;
  connectionState: OpenAiProviderConnectionState;
  email?: string | null;
  accountId?: string | null;
  planType?: string | null;
  expiresAtMs?: number | null;
  lastRefreshMs?: number | null;
  loginId?: string | null;
  error?: string | null;
};

export type AnthropicProviderStatus = {
  connected: boolean;
  connectionState: ProviderConnectionState;
  expiresAtMs?: number | null;
  lastRefreshMs?: number | null;
  loginId?: string | null;
  error?: string | null;
};

export type StartOpenAiLoginOutput = {
  loginId: string;
  authUrl: string;
};

export type StartAnthropicLoginOutput = {
  loginId: string;
  authUrl: string;
};

export type GoogleProviderStatus = {
  connected: boolean;
  connectionState: ProviderConnectionState;
  email?: string | null;
  projectId?: string | null;
  userTier?: string | null;
  expiresAtMs?: number | null;
  lastRefreshMs?: number | null;
  loginId?: string | null;
  error?: string | null;
};

export type StartGoogleLoginOutput = {
  loginId: string;
  authUrl: string;
};

export type KimiProviderStatus = {
  connected: boolean;
  connectionState: ProviderConnectionState;
  expiresAtMs?: number | null;
  lastRefreshMs?: number | null;
  loginId?: string | null;
  error?: string | null;
};

export type StartKimiLoginOutput = {
  loginId: string;
  authUrl: string;
  userCode: string;
};

export type OpenRouterProviderStatus = {
  connected: boolean;
  connectionState: ProviderConnectionState;
  keyPreview?: string | null;
  lastValidatedMs?: number | null;
  modelCount: number;
  error?: string | null;
};

export type MimoProviderStatus = {
  connected: boolean;
  connectionState: ProviderConnectionState;
  keyPreview?: string | null;
  lastValidatedMs?: number | null;
  modelCount: number;
  error?: string | null;
};

export type OpenRouterModel = {
  id: string;
  name: string;
  contextWindow: number;
  maxOutputTokens: number;
  supportsImages: boolean;
  supportsThinking: boolean;
  supportsTools: boolean;
  addedAtMs?: number | null;
};

export type OpenRouterModelSearchResult = Omit<OpenRouterModel, "addedAtMs">;

export type OpenAiCompatibleModel = {
  id: string;
  name: string;
  contextWindow: number;
  maxOutputTokens: number;
  supportsImages: boolean;
  supportsThinking: boolean;
  supportsTools: boolean;
  addedAtMs?: number | null;
};

export type OpenAiCompatibleProvider = {
  id: string;
  label: string;
  baseUrl: string;
  enabled: boolean;
  keyPreview?: string | null;
  modelCount: number;
  models: OpenAiCompatibleModel[];
};

export type OpenAiCompatibleProviderInput = {
  id: string;
  label: string;
  baseUrl: string;
  apiKey?: string;
  enabled: boolean;
};

export type OpenAiCompatibleModelSearchResult = Omit<OpenAiCompatibleModel, "addedAtMs">;

export type OpenAiCompatibleModelInput = OpenAiCompatibleModelSearchResult;

export type OpenAiCompatibleProviderConnectionState = ProviderConnectionState;

export type OpenAiCompatibleProviderStatus = {
  connected: boolean;
  connectionState: ProviderConnectionState;
  keyPreview?: string | null;
  modelCount: number;
  error?: string | null;
};

export type McpEnvVar = {
  key: string;
  value: string;
};

export type McpHeader = {
  key: string;
  value: string;
};

export type McpAuthConfig = {
  // Mirrors the Rust `auth_type` field, serialized as `type`.
  type: string;
  token?: string;
  scopes: string[];
};

export type McpServerConfig = {
  id: string;
  name: string;
  // `command` drives stdio servers; `url` drives HTTP/streamable servers.
  // Exactly one transport is expected per server.
  command: string;
  url?: string | null;
  args: string[];
  env: McpEnvVar[];
  headers: McpHeader[];
  auth?: McpAuthConfig | null;
  cwd?: string | null;
  enabled: boolean;
};

export type McpSettings = {
  servers: McpServerConfig[];
};

export type McpRegistryAuthHeader = {
  name: string;
  description?: string | null;
  valueTemplate?: string | null;
  required: boolean;
  secret: boolean;
};

export type McpRegistryEntry = {
  name: string;
  title: string;
  description: string;
  version: string;
  websiteUrl?: string | null;
  repositoryUrl?: string | null;
  remoteUrl?: string | null;
  remoteType?: string | null;
  requiresAuth: boolean;
  authHeaders: McpRegistryAuthHeader[];
  packageCount: number;
};

export type McpRegistrySearchResult = {
  entries: McpRegistryEntry[];
  nextCursor?: string | null;
};

export type McpToolInfo = {
  serverId: string;
  serverName: string;
  name: string;
  toolName: string;
  title?: string | null;
  description?: string | null;
};

export type McpServerProbe = {
  serverId: string;
  serverName: string;
  enabled: boolean;
  ok: boolean;
  tools: McpToolInfo[];
  // "stdio" for command servers, "http" for URL-based servers.
  transport: string;
  // The probe failed because the server demands OAuth authentication.
  authRequired: boolean;
  // The server already has usable credentials (OAuth token, bearer, headers).
  authenticated: boolean;
  error?: string | null;
};

// Mirrors `McpOAuthStatus` in crates/daedalus-app/src/mcp.rs.
export type McpOAuthConnectionState =
  | "connected"
  | "connecting"
  | "disconnected"
  | "error";

export type McpOAuthStatus = {
  connected: boolean;
  connectionState: McpOAuthConnectionState | string;
  loginId?: string | null;
  error?: string | null;
};

export type StartMcpOAuthLoginOutput = {
  loginId: string;
  authUrl: string;
};

export type SkillSource = "workspace" | "global";

export type InstalledSkill = {
  name: string;
  description?: string | null;
  source: SkillSource;
  rootLabel: string;
  absolutePath: string;
  content: string;
  enabled: boolean;
};

export type SkillConfig = {
  name: string;
  enabled: boolean;
};

export type SkillSettings = {
  skills: SkillConfig[];
};

export type SkillRegistryEntry = {
  name: string;
  description: string;
  author: string;
  repoUrl: string;
  downloadUrl: string;
  stars?: number | null;
  tags: string[];
  skillCount: number;
};

export type SkillRegistrySearchResult = {
  entries: SkillRegistryEntry[];
};

export type PlanControl = "stopQuestions" | "updatePlan" | "implementPlan";

export type MessageVisibility = "normal" | "systemReminder";

export type PlanArtifact = {
  path: string;
  absolutePath?: string;
  title?: string;
  updatedAtMs?: number;
};

export type PlanWorkflowState =
  | { status: "idle" }
  | { status: "planningQuestions" }
  | { status: "planReady"; artifact: PlanArtifact };

export type GoalWorkflowState =
  | { status: "idle" }
  | {
      status: "active";
      objective: string;
      startedAtMs: number;
      updatedAtMs: number;
    }
  | {
      status: "paused";
      objective: string;
      startedAtMs: number;
      updatedAtMs: number;
    }
  | {
      status: "complete";
      objective: string;
      startedAtMs: number;
      completedAtMs: number;
    };

export type GitStatusKind =
  | "modified"
  | "added"
  | "deleted"
  | "untracked"
  | "renamed"
  | "conflicted";

export type GitStatusFile = {
  path: string;
  oldPath?: string | null;
  indexStatus: string;
  worktreeStatus: string;
  kind: GitStatusKind | string;
  staged: boolean;
};

export type GitWorktree = {
  name: string;
  path: string;
  branch?: string | null;
  head?: string | null;
  isCurrent: boolean;
  dirty: boolean;
  dirtyCount: number;
};

export type GitBranchKind = "local" | "remote";

export type GitBranch = {
  name: string;
  kind: GitBranchKind | string;
  current: boolean;
  upstream?: string | null;
};

export type GitRepositorySnapshot = {
  gitAvailable: boolean;
  ghAvailable: boolean;
  isRepository: boolean;
  workspacePath: string;
  repoRoot?: string | null;
  currentBranch?: string | null;
  mainBranch?: string | null;
  dirtyCount: number;
  status: GitStatusFile[];
  worktrees: GitWorktree[];
  branches: GitBranch[];
  error?: string | null;
};

export type GitOperationResult = {
  message: string;
  stdout?: string | null;
  stderr?: string | null;
};

export type GitCreateWorktreeOutput = {
  worktreePath: string;
  branch: string;
  pushed: boolean;
  message: string;
  warning?: string | null;
};

export type GitPullRequestOutput = {
  url: string;
  message: string;
};

export type WorkspaceBootstrap = {
  workspace: WorkspaceInfo;
  conversations: ConversationSummary[];
  activeConversation: SavedConversation;
  modeModelSettings: ModeModelSettings;
};

export type RemotePairingStatus = {
  code: string;
  expiresAtMs: number;
  qrUrl: string;
  attemptsRemaining: number;
  lockedUntilMs?: number | null;
};

export type RemoteDevice = {
  id: string;
  name: string;
  pairedAtMs: number;
  lastSeenAtMs?: number | null;
  revokedAtMs?: number | null;
  connected: boolean;
  pushEnabled: boolean;
};

export type RemoteStatus = {
  enabled: boolean;
  relayUrl: string;
  pcId: string;
  relayConnected: boolean;
  reachable: boolean;
  pairing?: RemotePairingStatus | null;
  devices: RemoteDevice[];
};

export type WorkspaceEntry = {
  name: string;
  relativePath: string;
  absolutePath: string;
  kind: "file" | "directory";
  hasChildren: boolean;
};

export type WorkspaceDeletedEntry = {
  name: string;
  relativePath: string;
  originalAbsolutePath: string;
  trashPath: string;
  kind: WorkspaceEntry["kind"];
};

export type FileDocument = {
  name: string;
  relativePath: string;
  absolutePath: string;
  editable: boolean;
  content: string | null;
  reason: string | null;
  size: number;
  lastModifiedMs: number | null;
  imageMediaType: string | null;
  imageData: string | null;
};

export type TerminalPathKind = "file" | "directory" | "missing";

export type TerminalPathResolution = {
  kind: TerminalPathKind;
  absolutePath: string;
  relativePath: string | null;
  isOutsideWorkspace: boolean;
  line: number | null;
  column: number | null;
};

export type WorkspaceSearchMatch = {
  lineNumber: number;
  columnStart: number;
  columnEnd: number;
  lineText: string;
  matchStart: number;
  matchEnd: number;
};

export type WorkspaceSearchFile = {
  name: string;
  relativePath: string;
  absolutePath: string;
  pathMatch: boolean;
  matchCount: number;
  matches: WorkspaceSearchMatch[];
};

export type WorkspaceSearchResult = {
  query: string;
  filesScanned: number;
  totalMatches: number;
  files: WorkspaceSearchFile[];
};

export type EditorRevealTarget = {
  id: number;
  relativePath: string;
  lineNumber: number;
  columnStart: number;
  columnEnd: number;
  query: string;
};

export type DiffLineKind = "context" | "added" | "removed";

export type DiffLine = {
  kind: DiffLineKind;
  text: string;
};

export type FileChangeKind = "added" | "modified" | "deleted";

export type FileChange = {
  relativePath: string;
  kind: FileChangeKind;
  summary: string;
  binary: boolean;
  addedLines?: number;
  removedLines?: number;
  truncated: boolean;
  lines: DiffLine[];
};

// Agent event stream - tagged union on `type`.
export type AgentEvent =
  | { type: "turn_started" }
  | { type: "text_started" }
  | { type: "text_chunk"; delta: string }
  | { type: "text_finished" }
  | { type: "thinking_started" }
  | { type: "thinking_chunk"; delta: string }
  | { type: "thinking_finished" }
  | { type: "tool_started"; id: string; name: string }
  | { type: "tool_args_delta"; id: string; delta: string }
  | { type: "tool_output_delta"; id: string; delta: string }
  | { type: "tool_ready"; id: string; summary: string; args_pretty: string }
  | {
      type: "tool_finished";
      id: string;
      output: string;
      is_error: boolean;
      file_changes: FileChange[];
      images: ToolResultImage[];
      meta?: Record<string, unknown> | null;
    }
  | {
      type: "token_usage";
      provider: string;
      model: string;
      context_window: number;
      preferred_window: number;
      max_output_tokens: number;
      usage: StreamTokenUsage;
    }
  | { type: "interrupted" }
  | { type: "error"; message: string }
  | {
      type: "peer_message_received";
      id: string;
      from: string;
      to: string;
      message: string;
    }
  | {
      type: "sub_agent_event";
      id: string;
      agent_id: string;
      agent_name: string;
      team_name?: string;
      model?: ModelRef;
      initial_message?: string;
      event: AgentEvent;
    }
  | { type: "agent_slept" }
  | { type: "turn_finished"; duration_ms?: number | null };

export type StreamTokenUsage = {
  input_tokens: number;
  output_tokens: number;
  total_tokens: number;
  reasoning_tokens: number;
  cache_read_tokens: number;
  cache_creation_tokens: number;
};

export type ConversationEventPayload = {
  conversationId: string;
  workspaceId?: string;
  sequence?: number;
  event: AgentEvent;
};

export type SequencedAgentEvent = {
  sequence: number;
  event: AgentEvent;
};

export type ActiveTurnSummary = {
  workspaceId: string;
  conversationId: string;
  startedAtMs: number;
  latestSequence: number;
};

export type ActiveTurnsChangedPayload = {
  activeTurns: ActiveTurnSummary[];
};

export type ActiveTurnReplay = {
  active: boolean;
  workspaceId: string;
  conversationId: string;
  startedAtMs?: number | null;
  latestSequence: number;
  events: SequencedAgentEvent[];
};

export type WorkspaceFileChangedPayload = {
  workspacePath: string;
  relativePath: string;
};

// Attachment payload for send_message.
export type AttachmentInput = {
  path: string;
  name?: string;
};

export type ClipboardImageAttachment = {
  path: string;
  name: string;
};

export type ThinkingLevel =
  | "off"
  | "minimal"
  | "low"
  | "medium"
  | "high"
  | "max"
  | "xhigh";

export type TerminalCommandResult = {
  content: string;
  isError: boolean;
};

export type TerminalSpawnResult = {
  sessionId: string;
};

export type TerminalDataPayload = {
  sessionId: string;
  token: string;
  data: string;
};

export type TerminalExitPayload = {
  sessionId: string;
  token: string;
  exitCode?: number | null;
  signal?: string | null;
};

export type RewriteWorkspaceRestoreCheck = {
  hasCheckpoints: boolean;
  restorable: boolean;
  reason?: string | null;
};

export type ContextEstimate = {
  usedTokens: number;
  contextWindow: number;
  preferredWindow: number;
  maxOutputTokens: number;
  inputTokens: number;
  outputTokens: number;
  reasoningTokens: number;
  cacheReadTokens: number;
  cacheCreationTokens: number;
  exact: boolean;
  error?: string | null;
  breakdown: ContextBreakdownItem[];
};

export type ContextBreakdownItem = {
  key: string;
  label: string;
  tokens: number;
};

// A loaded tab in the editor.
export type EditorTab = {
  relativePath: string;
  doc: FileDocument;
  // Current editor buffer; diverges from `doc.content` when dirty.
  buffer: string;
  dirty: boolean;
  // When set, the tab represents a file that lives *outside* the active
  // workspace (typically opened from the terminal). External tabs are
  // always rendered read-only and ignore save / rename / file-tree
  // events.
  external?: boolean;
};

// Recent workspace entry persisted in localStorage.
export type RecentWorkspace = {
  path: string;
  name: string;
  lastOpenedMs: number;
};

// --------------- Runs ---------------

export type RunMode = "act" | "plan" | "goal" | "team" | "swarm";
export type RunStatus = "queued" | "running" | "waiting" | "failed" | "cancelled" | "completed";
export type RunSource = "user" | "playbook" | "trigger" | "api";

export type Run = {
  id: string;
  workspace_id: string;
  conversation_id: string;
  playbook_id: string | null;
  trigger_id: string | null;
  parent_run_id: string | null;
  mode: RunMode;
  status: RunStatus;
  source: RunSource;
  objective: string;
  provider: string | null;
  model: string | null;
  started_at_ms: number;
  updated_at_ms: number;
  completed_at_ms: number | null;
  summary: string | null;
  error: string | null;
  workspace_root: string;
  branch: string | null;
  commit_before: string | null;
  commit_after: string | null;
  files_changed: string[];
  commands_run: string[];
  token_usage_json: string | null;
  metadata_json: string | null;
};

export type RunSummary = {
  id: string;
  workspace_id: string;
  conversation_id: string;
  mode: RunMode;
  status: RunStatus;
  source: RunSource;
  objective: string;
  provider: string | null;
  model: string | null;
  started_at_ms: number;
  updated_at_ms: number;
  completed_at_ms: number | null;
  summary: string | null;
  error: string | null;
  files_changed_count: number;
  commands_run_count: number;
};

export type RunEventType =
  | "run_created"
  | "run_started"
  | "message"
  | "tool_started"
  | "tool_finished"
  | "file_changed"
  | "command_started"
  | "command_finished"
  | "plan_updated"
  | "task_created"
  | "task_updated"
  | "run_failed"
  | "run_cancelled"
  | "run_completed";

export type RunEventActor = "user" | "agent" | "sub_agent" | "team" | "system" | "trigger";

export type RunEvent = {
  id: string;
  run_id: string;
  sequence: number;
  timestamp_ms: number;
  event_type: RunEventType;
  actor: RunEventActor;
  title: string | null;
  payload_json: string | null;
  is_error: boolean;
  tool_call_id: string | null;
  file_path: string | null;
  command: string | null;
};

// --------------- Playbooks ---------------

export type PlaybookScope = "workspace" | "global";

export type PlaybookToolPolicy = {
  bash: boolean;
  edit_file: boolean;
  read: boolean;
  write_file: boolean;
  glob: boolean;
  grep: boolean;
  web_search: boolean;
  web_fetch: boolean;
};

export type PlaybookApprovalPolicy = {
  before_commit: boolean;
  before_push: boolean;
  before_edit: boolean;
};

export type PlaybookVerification = {
  command: string;
};

export type PlaybookMemoryPolicy = {
  include_project_memory: boolean;
};

export type PlaybookInput = {
  name: string;
  description: string;
  required: boolean;
  default_value: string;
};

export type PlaybookFrontmatter = {
  name: string;
  description: string;
  mode: string;
  model_policy: string;
  tools: PlaybookToolPolicy;
  approval: PlaybookApprovalPolicy;
  verification: PlaybookVerification;
  memory: PlaybookMemoryPolicy;
  inputs: PlaybookInput[];
  created_from_run_id: string | null;
  version: number;
};

export type Playbook = {
  slug: string;
  path: string;
  scope: PlaybookScope;
  frontmatter: PlaybookFrontmatter;
  body: string;
  updated_at_ms: number;
};

export type PlaybookSummary = {
  slug: string;
  path: string;
  scope: PlaybookScope;
  name: string;
  description: string;
  mode: string;
  updated_at_ms: number;
};

// --------------- Triggers ---------------

export type TriggerType = "schedule" | "filesystem" | "git" | "github" | "webhook" | "app";

export type FilesystemEventType = "created" | "modified" | "deleted" | "any";

export type ScheduleConfig = {
  cron: string;
  timezone: string;
};

export type FilesystemConfig = {
  pattern: string;
  event_types: FilesystemEventType[];
  debounce_ms: number;
};

export type TriggerConfig =
  | { type: "schedule"; config: ScheduleConfig }
  | { type: "filesystem"; config: FilesystemConfig }
  | { type: "git"; config: Record<string, never> }
  | { type: "github"; config: Record<string, never> }
  | { type: "webhook"; config: Record<string, never> }
  | { type: "app"; config: Record<string, never> };

export type Trigger = {
  id: string;
  name: string;
  enabled: boolean;
  trigger_type: TriggerType;
  playbook_slug: string;
  config: TriggerConfig;
  last_run_id: string | null;
  last_run_at_ms: number | null;
  last_error: string | null;
  created_at_ms: number;
  updated_at_ms: number;
};

// --------------- Memory ---------------

export type MemoryStatus = "proposed" | "approved" | "archived";

export type MemoryCategory =
  | "commands"
  | "architecture"
  | "conventions"
  | "deployment"
  | "testing"
  | "security"
  | "user_preferences"
  | "known_failures"
  | "sensitive_paths"
  | "playbook_notes";

export type MemoryEntry = {
  id: string;
  workspace_id: string;
  category: MemoryCategory;
  content: string;
  source_run_id: string | null;
  status: MemoryStatus;
  created_at_ms: number;
  updated_at_ms: number;
  last_used_at_ms: number | null;
};

// --------------- Local API ---------------

export type ApiSettings = {
  enabled: boolean;
  port: number;
  token: string;
};

// --------------- GitHub ---------------

export type GitHubSettings = {
  connected: boolean;
  token: string;
  username: string;
  selected_repo: string;
  webhook_secret: string;
};

export type GitHubRepo = {
  full_name: string;
  name: string;
  owner: string;
  description: string | null;
  default_branch: string;
  private: boolean;
};

export type GitHubPullRequest = {
  number: number;
  title: string;
  state: string;
  user: string;
  body: string | null;
  head_sha: string;
  base_branch: string;
  html_url: string;
  created_at: string;
  updated_at: string;
};

export type GitHubIssue = {
  number: number;
  title: string;
  state: string;
  user: string;
  body: string | null;
  labels: string[];
  html_url: string;
  created_at: string;
  updated_at: string;
};

export type GitHubCheckRun = {
  id: number;
  name: string;
  status: string;
  conclusion: string | null;
  head_sha: string;
  html_url: string;
  started_at: string;
  completed_at: string | null;
};
