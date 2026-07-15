import { invoke } from "@tauri-apps/api/core";
import type {
  AttachmentInput,
  ActiveTurnReplay,
  ActiveTurnSummary,
  AgentMode,
  AnthropicProviderStatus,
  ChatMessage,
  ClipboardImageAttachment,
  ContextEstimate,
  ConversationSummary,
  RemoteStatus,
  RewriteWorkspaceRestoreCheck,
  FileDocument,
  GitCreateWorktreeOutput,
  GitOperationResult,
  GitPullRequestOutput,
  GitRepositorySnapshot,
  GoogleProviderStatus,
  InstalledSkill,
  KimiProviderStatus,
  MimoProviderStatus,
  MessageVisibility,
  McpRegistrySearchResult,
  McpOAuthStatus,
  McpServerProbe,
  McpSettings,
  ModeModelSettings,
  ModelRef,
  OpenAiProviderStatus,
  OpenRouterModel,
  OpenAiCompatibleModelInput,
  OpenAiCompatibleModelSearchResult,
  OpenAiCompatibleProvider,
  OpenAiCompatibleProviderInput,
  OpenRouterModelSearchResult,
  OpenRouterProviderStatus,
  PlanControl,
  QuestionAnswer,
  Run,
  RunEvent,
  RunSummary,
  Playbook,
  PlaybookApprovalPolicy,
  PlaybookMemoryPolicy,
  PlaybookSummary,
  PlaybookToolPolicy,
  PlaybookVerification,
  SavedConversation,
  Trigger,
  MemoryEntry,
  ApiSettings,
  GitHubSettings,
  GitHubRepo,
  GitHubPullRequest,
  GitHubIssue,
  GitHubCheckRun,
  ServiceTier,
  SkillRegistrySearchResult,
  SkillSettings,
  StartAnthropicLoginOutput,
  StartGoogleLoginOutput,
  StartKimiLoginOutput,
  StartMcpOAuthLoginOutput,
  StartOpenAiLoginOutput,
  SubAgentSettings,
  TerminalCommandResult,
  TerminalPathResolution,
  TerminalSpawnResult,
  ThinkingLevel,
  ToolSettings,
  UsageStatistics,
  UpdateInfo,
  WorkspaceBootstrap,
  WorkspaceDeletedEntry,
  WorkspaceEntry,
  WorkspaceSearchResult,
} from "../types";

export const api = {
  openWorkspace(workspacePath: string) {
    return invoke<WorkspaceBootstrap>("open_workspace", {
      input: { workspacePath },
    });
  },
  gitSnapshot(workspacePath: string) {
    return invoke<GitRepositorySnapshot>("git_repository_snapshot_command", {
      input: { workspacePath },
    });
  },
  gitInit(workspacePath: string) {
    return invoke<GitRepositorySnapshot>("git_init_command", {
      input: { workspacePath },
    });
  },
  gitCreateWorktree(
    workspacePath: string,
    branchName: string,
    baseBranch: string | null,
    pushImmediately: boolean,
  ) {
    return invoke<GitCreateWorktreeOutput>("git_create_worktree_command", {
      input: { workspacePath, branchName, baseBranch, pushImmediately },
    });
  },
  gitRemoveWorktree(workspacePath: string, targetPath: string, force: boolean) {
    return invoke<GitOperationResult>("git_remove_worktree_command", {
      input: { workspacePath, targetPath, force },
    });
  },
  gitCreateBranch(
    workspacePath: string,
    branchName: string,
    baseBranch: string | null,
  ) {
    return invoke<GitOperationResult>("git_create_branch_command", {
      input: { workspacePath, branchName, baseBranch },
    });
  },
  gitDeleteBranch(
    workspacePath: string,
    branchName: string,
    force: boolean,
    deleteRemote: boolean,
  ) {
    return invoke<GitOperationResult>("git_delete_branch_command", {
      input: { workspacePath, branchName, force, deleteRemote },
    });
  },
  gitRenameBranch(
    workspacePath: string,
    oldName: string,
    newName: string,
    syncRemote: boolean,
  ) {
    return invoke<GitOperationResult>("git_rename_branch_command", {
      input: { workspacePath, oldName, newName, syncRemote },
    });
  },
  gitCommit(workspacePath: string, message: string, paths: string[]) {
    return invoke<GitOperationResult>("git_commit_command", {
      input: { workspacePath, message, paths },
    });
  },
  gitDiscard(workspacePath: string, paths: string[]) {
    return invoke<GitOperationResult>("git_discard_command", {
      input: { workspacePath, paths },
    });
  },
  gitPush(workspacePath: string) {
    return invoke<GitOperationResult>("git_push_command", {
      input: { workspacePath },
    });
  },
  gitPull(workspacePath: string) {
    return invoke<GitOperationResult>("git_pull_command", {
      input: { workspacePath },
    });
  },
  gitCreatePullRequest(
    workspacePath: string,
    title: string,
    body: string,
    targetBranch: string,
  ) {
    return invoke<GitPullRequestOutput>("git_create_pull_request_command", {
      input: { workspacePath, title, body, targetBranch },
    });
  },
  openNewWindow() {
    return invoke<void>("open_new_window");
  },
  resetWindowTitle() {
    return invoke<void>("reset_window_title");
  },
  watchWorkspace(workspacePath: string) {
    return invoke<void>("watch_workspace_command", {
      input: { workspacePath },
    });
  },
  unwatchWorkspace(workspacePath: string) {
    return invoke<boolean>("unwatch_workspace_command", {
      input: { workspacePath },
    });
  },
  listEntries(workspacePath: string, relativePath?: string) {
    return invoke<WorkspaceEntry[]>("list_workspace_entries_command", {
      input: { workspacePath, relativePath },
    });
  },
  listAllFiles(workspacePath: string) {
    return invoke<WorkspaceEntry[]>("list_workspace_files_command", {
      input: { workspacePath },
    });
  },
  searchWorkspace(workspacePath: string, query: string) {
    return invoke<WorkspaceSearchResult>("search_workspace_files_command", {
      input: { workspacePath, query },
    });
  },
  readFile(workspacePath: string, relativePath: string) {
    return invoke<FileDocument>("read_workspace_file_command", {
      input: { workspacePath, relativePath },
    });
  },
  writeFile(workspacePath: string, relativePath: string, content: string) {
    return invoke<FileDocument>("write_workspace_file_command", {
      input: { workspacePath, relativePath, content },
    });
  },
  createFile(workspacePath: string, targetRelativePath: string | null, name: string) {
    return invoke<WorkspaceEntry>("create_workspace_file_command", {
      input: { workspacePath, targetRelativePath, name },
    });
  },
  createDirectory(
    workspacePath: string,
    targetRelativePath: string | null,
    name: string,
  ) {
    return invoke<WorkspaceEntry>("create_workspace_directory_command", {
      input: { workspacePath, targetRelativePath, name },
    });
  },
  renameEntry(workspacePath: string, relativePath: string, newName: string) {
    return invoke<WorkspaceEntry>("rename_workspace_entry_command", {
      input: { workspacePath, relativePath, newName },
    });
  },
  deleteEntry(workspacePath: string, relativePath: string) {
    return invoke<void>("delete_workspace_entry_command", {
      input: { workspacePath, relativePath },
    });
  },
  trashEntry(workspacePath: string, relativePath: string) {
    return invoke<WorkspaceDeletedEntry>("trash_workspace_entry_command", {
      input: { workspacePath, relativePath },
    });
  },
  restoreDeletedEntries(
    workspacePath: string,
    entries: WorkspaceDeletedEntry[],
  ) {
    return invoke<WorkspaceEntry[]>("restore_workspace_deleted_entries_command", {
      input: { workspacePath, entries },
    });
  },
  revealEntry(workspacePath: string, relativePath: string) {
    return invoke<void>("reveal_workspace_entry_command", {
      input: { workspacePath, relativePath },
    });
  },
  revealAbsolutePath(path: string) {
    return invoke<void>("reveal_absolute_path_command", {
      input: { path },
    });
  },
  resolveTerminalPath(workspacePath: string, rawPath: string) {
    return invoke<TerminalPathResolution>("resolve_terminal_path_command", {
      input: { workspacePath, rawPath },
    });
  },
  readExternalFile(path: string) {
    return invoke<FileDocument>("read_external_file_command", {
      input: { path },
    });
  },
  deleteSkill(workspacePath: string, path: string) {
    return invoke<void>("delete_skill_command", {
      input: { workspacePath, path },
    });
  },
  createSkill(workspacePath: string) {
    return invoke<{ name: string; skills: InstalledSkill[] }>(
      "create_skill_command",
      { input: { workspacePath } },
    );
  },
  generateSkill(
    workspacePath: string,
    description: string,
    orchestratorModel: string,
    executorModel: string,
  ) {
    return invoke<{ name: string; skills: InstalledSkill[] }>(
      "generate_skill_command",
      {
        input: { workspacePath, description, orchestratorModel, executorModel },
      },
    );
  },
  updateSkillContent(workspacePath: string, path: string, content: string) {
    return invoke<{ name: string; skills: InstalledSkill[] }>(
      "update_skill_content_command",
      { input: { workspacePath, path, content } },
    );
  },
  openExternalUrl(url: string) {
    return invoke<void>("open_external_url_command", {
      input: { url },
    });
  },
  openPathWithDefaultApp(path: string) {
    return invoke<void>("open_path_with_default_app_command", {
      input: { path },
    });
  },
  copyFileToPath(sourcePath: string, destinationPath: string) {
    return invoke<void>("copy_file_to_path_command", {
      input: { sourcePath, destinationPath },
    });
  },
  copyEntries(
    workspacePath: string,
    sources: string[],
    targetRelativePath: string | null,
    cut: boolean,
  ) {
    return invoke<WorkspaceEntry[]>("copy_workspace_entries_command", {
      input: { workspacePath, sources, targetRelativePath, cut },
    });
  },
  importPaths(
    workspacePath: string,
    sources: string[],
    targetRelativePath?: string,
  ) {
    return invoke<{ sourcePath: string; relativePath: string }[]>(
      "import_workspace_paths_command",
      { input: { workspacePath, sources, targetRelativePath } },
    );
  },
  readClipboardFilePaths() {
    return invoke<string[]>("read_clipboard_file_paths_command");
  },
  saveClipboardImage(
    workspacePath: string,
    name: string | null,
    mediaType: string,
    data: string,
  ) {
    return invoke<ClipboardImageAttachment>(
      "save_clipboard_image_attachment_command",
      {
        input: { workspacePath, name, mediaType, data },
      },
    );
  },
  listConversations(workspacePath: string) {
    return invoke<ConversationSummary[]>("list_conversations", {
      input: { workspacePath },
    });
  },
  createConversation(workspacePath: string) {
    return invoke<WorkspaceBootstrap>("create_conversation", {
      input: { workspacePath },
    });
  },
  loadConversation(workspacePath: string, conversationId: string) {
    return invoke<SavedConversation>("load_conversation", {
      input: { workspacePath, conversationId },
    });
  },
  renameConversation(
    workspacePath: string,
    conversationId: string,
    title: string,
  ) {
    return invoke<ConversationSummary[]>("rename_conversation", {
      input: { workspacePath, conversationId, title },
    });
  },
  deleteConversation(workspacePath: string, conversationId: string) {
    return invoke<WorkspaceBootstrap>("delete_conversation", {
      input: { workspacePath, conversationId },
    });
  },
  usageStatistics(workspacePath: string) {
    return invoke<UsageStatistics>("usage_statistics", {
      input: { workspacePath },
    });
  },
  setConversationMode(
    workspacePath: string,
    conversationId: string,
    mode: AgentMode,
  ) {
    return invoke<SavedConversation>("set_conversation_mode", {
      input: { workspacePath, conversationId, mode },
    });
  },
  setConversationDaedalusModels(
    workspacePath: string,
    conversationId: string,
    orchestrator: ModelRef,
    executor: ModelRef,
  ) {
    return invoke<ModeModelSettings>("set_conversation_daedalus_models", {
      input: { workspacePath, conversationId, orchestrator, executor },
    });
  },
  setConversationModelPreference(
    workspacePath: string,
    conversationId: string,
    mode: AgentMode,
    model: ModelRef,
    thinking: ThinkingLevel,
  ) {
    return invoke<ModeModelSettings>("set_conversation_model_preference", {
      input: { workspacePath, conversationId, mode, model, thinking },
    });
  },
  listMcpSettings() {
    return invoke<McpSettings>("list_mcp_settings");
  },
  saveMcpSettings(settings: McpSettings) {
    return invoke<McpSettings>("save_mcp_settings", {
      input: { settings },
    });
  },
  searchMcpRegistry(query: string, cursor?: string | null, limit = 24) {
    return invoke<McpRegistrySearchResult>("search_mcp_registry", {
      input: { query, cursor, limit },
    });
  },
  listToolSettings(workspacePath: string) {
    return invoke<ToolSettings>("list_tool_settings", {
      input: { workspacePath },
    });
  },
  saveToolSettings(workspacePath: string, settings: ToolSettings) {
    return invoke<ToolSettings>("save_tool_settings", {
      input: { workspacePath, settings },
    });
  },
  listSubAgentSettings() {
    return invoke<SubAgentSettings>("list_sub_agent_settings");
  },
  saveSubAgentSettings(settings: SubAgentSettings) {
    return invoke<SubAgentSettings>("save_sub_agent_settings", {
      input: { settings },
    });
  },
  listConfiguredModelProviders() {
    return invoke<string[]>("list_configured_model_providers");
  },
  getOpenAiProviderStatus() {
    return invoke<OpenAiProviderStatus>("get_openai_provider_status");
  },
  startOpenAiOAuthLogin() {
    return invoke<StartOpenAiLoginOutput>("start_openai_oauth_login");
  },
  cancelOpenAiOAuthLogin() {
    return invoke<OpenAiProviderStatus>("cancel_openai_oauth_login");
  },
  disconnectOpenAiProvider() {
    return invoke<OpenAiProviderStatus>("disconnect_openai_provider");
  },
  getAnthropicProviderStatus() {
    return invoke<AnthropicProviderStatus>("get_anthropic_provider_status");
  },
  startAnthropicOAuthLogin() {
    return invoke<StartAnthropicLoginOutput>("start_anthropic_oauth_login");
  },
  cancelAnthropicOAuthLogin() {
    return invoke<AnthropicProviderStatus>("cancel_anthropic_oauth_login");
  },
  disconnectAnthropicProvider() {
    return invoke<AnthropicProviderStatus>("disconnect_anthropic_provider");
  },
  getGoogleProviderStatus() {
    return invoke<GoogleProviderStatus>("get_google_provider_status");
  },
  startGoogleOAuthLogin() {
    return invoke<StartGoogleLoginOutput>("start_google_oauth_login");
  },
  cancelGoogleOAuthLogin() {
    return invoke<GoogleProviderStatus>("cancel_google_oauth_login");
  },
  disconnectGoogleProvider() {
    return invoke<GoogleProviderStatus>("disconnect_google_provider");
  },
  getKimiProviderStatus() {
    return invoke<KimiProviderStatus>("get_kimi_provider_status");
  },
  startKimiOAuthLogin() {
    return invoke<StartKimiLoginOutput>("start_kimi_oauth_login");
  },
  cancelKimiOAuthLogin() {
    return invoke<KimiProviderStatus>("cancel_kimi_oauth_login");
  },
  disconnectKimiProvider() {
    return invoke<KimiProviderStatus>("disconnect_kimi_provider");
  },
  getMimoProviderStatus() {
    return invoke<MimoProviderStatus>("get_mimo_provider_status");
  },
  validateMimoApiKey(apiKey: string) {
    return invoke<MimoProviderStatus>("validate_mimo_api_key", {
      input: { apiKey },
    });
  },
  disconnectMimoProvider() {
    return invoke<MimoProviderStatus>("disconnect_mimo_provider");
  },
  getOpenRouterProviderStatus() {
    return invoke<OpenRouterProviderStatus>("get_openrouter_provider_status");
  },
  validateOpenRouterApiKey(apiKey: string) {
    return invoke<OpenRouterProviderStatus>("validate_openrouter_api_key", {
      input: { apiKey },
    });
  },
  disconnectOpenRouterProvider() {
    return invoke<OpenRouterProviderStatus>("disconnect_openrouter_provider");
  },
  listOpenRouterModels() {
    return invoke<OpenRouterModel[]>("list_openrouter_models");
  },
  searchOpenRouterModels(query: string) {
    return invoke<OpenRouterModelSearchResult[]>("search_openrouter_models", {
      input: { query },
    });
  },
  addOpenRouterModel(model: OpenRouterModelSearchResult) {
    return invoke<OpenRouterModel[]>("add_openrouter_model", {
      input: { model },
    });
  },
  removeOpenRouterModel(id: string) {
    return invoke<OpenRouterModel[]>("remove_openrouter_model", {
      input: { id },
    });
  },
  listOpenAiCompatibleProviders() {
    return invoke<OpenAiCompatibleProvider[]>("list_openai_compatible_providers");
  },
  saveOpenAiCompatibleProvider(provider: OpenAiCompatibleProviderInput) {
    return invoke<OpenAiCompatibleProvider[]>("save_openai_compatible_provider", {
      input: provider,
    });
  },
  removeOpenAiCompatibleProvider(id: string) {
    return invoke<OpenAiCompatibleProvider[]>("remove_openai_compatible_provider_command", {
      input: { id },
    });
  },
  searchOpenAiCompatibleModels(providerId: string, query: string) {
    return invoke<OpenAiCompatibleModelSearchResult[]>("search_openai_compatible_models", {
      input: { providerId, query },
    });
  },
  addOpenAiCompatibleModel(providerId: string, model: OpenAiCompatibleModelInput) {
    return invoke<OpenAiCompatibleProvider[]>("add_openai_compatible_model", {
      input: { providerId, model },
    });
  },
  removeOpenAiCompatibleModel(providerId: string, id: string) {
    return invoke<OpenAiCompatibleProvider[]>("remove_openai_compatible_model", {
      input: { providerId, id },
    });
  },
  probeMcpTools() {
    return invoke<McpServerProbe[]>("probe_mcp_tools");
  },
  getMcpOAuthStatus(serverId: string) {
    return invoke<McpOAuthStatus>("get_mcp_oauth_status", {
      input: { serverId },
    });
  },
  startMcpOAuthLogin(serverId: string) {
    return invoke<StartMcpOAuthLoginOutput>("start_mcp_oauth_login_command", {
      input: { serverId },
    });
  },
  cancelMcpOAuthLogin(serverId: string) {
    return invoke<McpOAuthStatus>("cancel_mcp_oauth_login", {
      input: { serverId },
    });
  },
  disconnectMcpOAuth(serverId: string) {
    return invoke<McpOAuthStatus>("disconnect_mcp_oauth", {
      input: { serverId },
    });
  },
  listInstalledSkills(workspacePath: string) {
    return invoke<InstalledSkill[]>("list_installed_skills_command", {
      input: { workspacePath },
    });
  },
  saveSkillSettings(workspacePath: string, settings: SkillSettings) {
    return invoke<InstalledSkill[]>("save_skill_settings", {
      input: { workspacePath, settings },
    });
  },
  searchSkillsRegistry(query: string, limit = 24) {
    return invoke<SkillRegistrySearchResult>("search_skills_registry", {
      input: { query, limit },
    });
  },
  installSkillFromRegistry(workspacePath: string, name: string, downloadUrl: string) {
    return invoke<{ name: string; skills: InstalledSkill[] }>(
      "install_skill_from_registry",
      { input: { workspacePath, name, downloadUrl } },
    );
  },
  checkRewriteWorkspaceRestore(
    workspacePath: string,
    conversationId: string,
    historyIndex: number,
  ) {
    return invoke<RewriteWorkspaceRestoreCheck>("check_rewrite_workspace_restore", {
      input: { workspacePath, conversationId, historyIndex },
    });
  },
  sendMessage(
    workspacePath: string,
    conversationId: string,
    text: string,
    attachments: AttachmentInput[],
    model: ModelRef,
    thinking: ThinkingLevel,
    mode: AgentMode,
    serviceTier?: ServiceTier | null,
    rewriteFromHistoryIndex?: number,
    planControl?: PlanControl,
    messageVisibility?: MessageVisibility,
    revertWorkspaceChanges?: boolean,
  ) {
    return invoke<void>("send_message", {
      input: {
        workspacePath,
        conversationId,
        text,
        attachments,
        model,
        thinking,
        mode,
        serviceTier,
        rewriteFromHistoryIndex,
        planControl,
        messageVisibility,
        revertWorkspaceChanges,
      },
    });
  },
  compactConversation(
    workspacePath: string,
    conversationId: string,
    model: ModelRef,
    thinking: ThinkingLevel,
    serviceTier?: ServiceTier | null,
    instruction?: string,
  ) {
    return invoke<void>("compact_conversation", {
      input: { workspacePath, conversationId, model, thinking, serviceTier, instruction },
    });
  },
  listActiveTurns() {
    return invoke<ActiveTurnSummary[]>("list_active_turns");
  },
  replayActiveTurnEvents(
    workspacePath: string,
    conversationId: string,
    afterSequence?: number,
  ) {
    return invoke<ActiveTurnReplay>("replay_active_turn_events", {
      input: { workspacePath, conversationId, afterSequence },
    });
  },
  estimateContext(
    workspacePath: string,
    conversationId: string,
    text: string,
    attachments: AttachmentInput[],
    model: ModelRef,
    thinking: ThinkingLevel,
    mode: AgentMode,
    rewriteFromHistoryIndex?: number,
  ) {
    return invoke<ContextEstimate>("estimate_context", {
      input: {
        workspacePath,
        conversationId,
        text,
        attachments,
        model,
        thinking,
        mode,
        rewriteFromHistoryIndex,
      },
    });
  },
  estimateSubAgentContext(
    workspacePath: string,
    agentId: string,
    agentName: string | undefined,
    history: ChatMessage[],
    model: ModelRef,
    mode: AgentMode,
  ) {
    return invoke<ContextEstimate>("estimate_sub_agent_context", {
      input: {
        workspacePath,
        agentId,
        agentName,
        history,
        model,
        mode,
      },
    });
  },
  cancelTurn(workspacePath: string, conversationId: string) {
    return invoke<boolean>("cancel_turn", {
      input: { workspacePath, conversationId },
    });
  },
  answerQuestion(
    workspacePath: string,
    conversationId: string,
    toolCallId: string,
    answers: QuestionAnswer[],
    stopQuestions = false,
  ) {
    return invoke<boolean>("answer_question", {
      input: {
        workspacePath,
        conversationId,
        toolCallId,
        answers,
        stopQuestions,
      },
    });
  },
  rejectQuestion(
    workspacePath: string,
    conversationId: string,
    toolCallId: string,
  ) {
    return invoke<boolean>("reject_question", {
      input: { workspacePath, conversationId, toolCallId },
    });
  },
  stopAgentSwarm(
    workspacePath: string,
    conversationId: string,
    teamName?: string,
  ) {
    return invoke<string>("stop_agent_swarm_command", {
      input: { workspacePath, conversationId, teamName },
    });
  },
  runTerminalCommand(workspacePath: string, command: string) {
    return invoke<TerminalCommandResult>("run_terminal_command", {
      input: { workspacePath, command },
    });
  },
  spawnTerminal(
    workspacePath: string,
    sessionId: string,
    token: string,
    cols: number,
    rows: number,
    pixelWidth?: number,
    pixelHeight?: number,
  ) {
    return invoke<TerminalSpawnResult>("spawn_terminal", {
      input: {
        workspacePath,
        sessionId,
        token,
        cols,
        rows,
        pixelWidth,
        pixelHeight,
      },
    });
  },
  writeTerminal(sessionId: string, token: string, data: string) {
    return invoke<void>("write_terminal", {
      input: { sessionId, token, data },
    });
  },
  resizeTerminal(
    sessionId: string,
    token: string,
    cols: number,
    rows: number,
    pixelWidth?: number,
    pixelHeight?: number,
  ) {
    return invoke<void>("resize_terminal", {
      input: { sessionId, token, cols, rows, pixelWidth, pixelHeight },
    });
  },
  killTerminal(sessionId: string, token: string) {
    return invoke<boolean>("kill_terminal", {
      input: { sessionId, token },
    });
  },
  // ── Auto-updater ──────────────────────────────────────────────────────
  // Round-trips to the `tauri-plugin-updater` integration. Progress events
  // (`updater://progress`, `updater://finished`) are consumed by the
  // <UpdateBadge /> component via `@tauri-apps/api/event::listen`.
  checkForUpdate() {
    return invoke<UpdateInfo>("updater_check");
  },
  installUpdate() {
    return invoke<void>("updater_download_and_install");
  },
  restartForUpdate() {
    return invoke<void>("updater_restart");
  },
  currentAppVersion() {
    return invoke<string>("updater_current_version");
  },
  remoteGetStatus() {
    return invoke<RemoteStatus>("remote_get_status");
  },
  remoteSetEnabled(enabled: boolean, relayUrl?: string | null) {
    return invoke<RemoteStatus>("remote_set_enabled", {
      input: { enabled, relayUrl },
    });
  },
  remoteStartPairing() {
    return invoke<RemoteStatus>("remote_start_pairing");
  },
  remoteStopPairing() {
    return invoke<RemoteStatus>("remote_stop_pairing");
  },
  remoteRevokeDevice(deviceId: string) {
    return invoke<RemoteStatus>("remote_revoke_device", {
      input: { deviceId },
    });
  },

  // ---- Runs ----
  listRuns(
    workspacePath: string,
    status?: string | null,
    limit?: number | null,
  ) {
    return invoke<{ runs: RunSummary[] }>("list_runs", {
      input: { workspacePath, status: status ?? null, limit: limit ?? null },
    });
  },
  getRun(runId: string) {
    return invoke<{ run: Run | null }>("get_run", {
      input: { runId },
    });
  },
  getRunEvents(runId: string, limit?: number | null) {
    return invoke<{ events: RunEvent[] }>("get_run_events", {
      input: { runId, limit: limit ?? null },
    });
  },
  cancelRun(runId: string) {
    return invoke<void>("cancel_run", {
      input: { runId },
    });
  },
  createRun(
    workspacePath: string,
    conversationId: string,
    objective: string,
    mode?: string | null,
    source?: string | null,
  ) {
    return invoke<{ run: Run }>("create_run", {
      input: { workspacePath, conversationId, objective, mode: mode ?? null, source: source ?? null },
    });
  },

  // ---- Playbooks ----
  listPlaybooks(workspacePath: string) {
    return invoke<{ playbooks: PlaybookSummary[] }>("list_playbooks", {
      input: { workspacePath },
    });
  },
  getPlaybook(workspacePath: string, slug: string) {
    return invoke<{ playbook: Playbook | null }>("get_playbook", {
      input: { workspacePath, slug },
    });
  },
  savePlaybook(input: {
    workspacePath: string;
    slug: string;
    name: string;
    description?: string;
    mode?: string;
    modelPolicy?: string;
    tools?: PlaybookToolPolicy;
    approval?: PlaybookApprovalPolicy;
    verification?: PlaybookVerification;
    memory?: PlaybookMemoryPolicy;
    body?: string;
    createdFromRunId?: string | null;
  }) {
    return invoke<PlaybookSummary>("save_playbook_command", {
      input: {
        workspace_path: input.workspacePath,
        slug: input.slug,
        name: input.name,
        description: input.description ?? "",
        mode: input.mode ?? "goal",
        model_policy: input.modelPolicy ?? "",
        tools: input.tools ?? {},
        approval: input.approval ?? {},
        verification: input.verification ?? {},
        memory: input.memory ?? { include_project_memory: true },
        body: input.body ?? "",
        created_from_run_id: input.createdFromRunId ?? null,
      },
    });
  },
  deletePlaybook(workspacePath: string, slug: string) {
    return invoke<boolean>("delete_playbook_command", {
      input: { workspacePath, slug },
    });
  },
  runPlaybook(workspacePath: string, slug: string) {
    return invoke<void>("run_playbook", {
      input: { workspacePath, slug },
    });
  },
  saveRunAsPlaybook(
    workspacePath: string,
    runId: string,
    name?: string | null,
    body?: string | null,
  ) {
    return invoke<PlaybookSummary>("save_run_as_playbook", {
      input: { workspacePath, runId, name: name ?? null, body: body ?? null },
    });
  },

  // ---- Triggers ----
  listTriggers(workspacePath: string) {
    return invoke<{ triggers: Trigger[]; all_paused: boolean }>("list_triggers", {
      input: { workspacePath },
    });
  },
  saveTrigger(input: {
    workspacePath: string;
    id?: string | null;
    name: string;
    enabled?: boolean;
    triggerType: string;
    playbookSlug: string;
    config: { cron?: string; timezone?: string; pattern?: string; eventTypes?: string[]; debounceMs?: number };
  }) {
    return invoke<Trigger>("save_trigger", {
      input: {
        workspace_path: input.workspacePath,
        id: input.id ?? null,
        name: input.name,
        enabled: input.enabled ?? true,
        trigger_type: input.triggerType,
        playbook_slug: input.playbookSlug,
        config: {
          cron: input.config.cron ?? null,
          timezone: input.config.timezone ?? null,
          pattern: input.config.pattern ?? null,
          event_types: input.config.eventTypes ?? null,
          debounce_ms: input.config.debounceMs ?? null,
        },
      },
    });
  },
  deleteTrigger(workspacePath: string, triggerId: string) {
    return invoke<boolean>("delete_trigger_command", {
      input: { workspacePath, triggerId },
    });
  },
  setTriggerEnabled(workspacePath: string, triggerId: string, enabled: boolean) {
    return invoke<boolean>("set_trigger_enabled_command", {
      input: { workspacePath, triggerId, enabled },
    });
  },
  setAllTriggersPaused(workspacePath: string, paused: boolean) {
    return invoke<void>("set_all_triggers_paused", {
      input: { workspacePath, paused },
    });
  },

  // ---- Memory ----
  listMemory(workspacePath: string, status?: string | null, category?: string | null) {
    return invoke<{ entries: MemoryEntry[] }>("list_memory", {
      input: { workspacePath, status: status ?? null, category: category ?? null },
    });
  },
  addMemory(input: {
    workspacePath: string;
    category: string;
    content: string;
    sourceRunId?: string | null;
    status?: string;
  }) {
    return invoke<MemoryEntry>("add_memory", {
      input: {
        workspace_path: input.workspacePath,
        category: input.category,
        content: input.content,
        source_run_id: input.sourceRunId ?? null,
        status: input.status ?? "approved",
      },
    });
  },
  updateMemory(input: { id: string; content?: string | null; status?: string | null; category?: string | null }) {
    return invoke<boolean>("update_memory", {
      input: {
        id: input.id,
        content: input.content ?? null,
        status: input.status ?? null,
        category: input.category ?? null,
      },
    });
  },
  deleteMemory(id: string) {
    return invoke<boolean>("delete_memory", {
      input: { id },
    });
  },

  // ---- Local API ----
  getApiStatus() {
    return invoke<ApiSettings>("get_api_status");
  },
  setApiEnabled(enabled: boolean, port?: number | null) {
    return invoke<ApiSettings>("set_api_enabled", {
      input: { enabled, port: port ?? null },
    });
  },
  regenerateApiToken() {
    return invoke<string>("regenerate_api_token");
  },

  // ---- GitHub ----
  getGithubStatus() {
    return invoke<GitHubSettings>("get_github_status");
  },
  connectGithub(token: string) {
    return invoke<GitHubSettings>("connect_github", {
      input: { token },
    });
  },
  disconnectGithub() {
    return invoke<GitHubSettings>("disconnect_github");
  },
  selectGithubRepo(repo: string) {
    return invoke<GitHubSettings>("select_github_repo", {
      input: { repo },
    });
  },
  listGithubRepos() {
    return invoke<{ repos: GitHubRepo[] }>("list_github_repos");
  },
  listGithubPrs(stateFilter?: string | null) {
    return invoke<{ pull_requests: GitHubPullRequest[] }>("list_github_prs", {
      input: { state_filter: stateFilter ?? null },
    });
  },
  listGithubIssues(stateFilter?: string | null) {
    return invoke<{ issues: GitHubIssue[] }>("list_github_issues", {
      input: { state_filter: stateFilter ?? null },
    });
  },
  listGithubCheckRuns(sha: string) {
    return invoke<{ check_runs: GitHubCheckRun[] }>("list_github_check_runs", {
      input: { sha },
    });
  },
  createGithubPrComment(prNumber: number, body: string) {
    return invoke<void>("create_github_pr_comment", {
      input: { pr_number: prNumber, body },
    });
  },
  getGithubPrFiles(prNumber: number) {
    return invoke<{ files: string[] }>("get_github_pr_files", {
      input: { pr_number: prNumber },
    });
  },
};
