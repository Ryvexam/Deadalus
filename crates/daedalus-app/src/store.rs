use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result};
use daedalus_core::{ChatMessage, ModelRef, Part, Role, ToolDescriptor};
use directories::{BaseDirs, ProjectDirs};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Deserializer, Serialize, de::DeserializeOwned};
use serde_json::Value;
use uuid::Uuid;

use crate::agent::AgentMode;
use crate::bash::active_shell_display_name;
use crate::mcp::McpSettings;
use crate::skill::SkillSettings;
use crate::subagent::SubAgentSettings;
use crate::todo::TodoListState;
use crate::tool_names;
use crate::tool_run::TurnCheckpoint;
use crate::workspace::{WorkspaceInfo, workspace_info};

const DEFAULT_CONVERSATION_TITLE: &str = "New conversation";
const MODE_MODEL_SETTINGS_KEY: &str = "mode_model_settings";
const MCP_SETTINGS_KEY: &str = "mcp_settings";
const SUB_AGENT_SETTINGS_KEY: &str = "sub_agent_settings";
const TOOL_SETTINGS_KEY: &str = "tool_settings";
const SKILL_SETTINGS_KEY: &str = "skill_settings";
const OPENROUTER_MODELS_KEY: &str = "openrouter_models";
const OPENAI_COMPATIBLE_PROVIDERS_KEY: &str = "openai_compatible_providers";
const HIDDEN_TOOL_SETTING_NAMES: &[&str] = &["skill"];

pub const DEFAULT_PLAN_MODE_PROMPT: &str = r#"You are in Plan mode.

Rules:
- Build understanding by reading/searching/running diagnostic shell commands as needed.
- Do not edit workspace files.
- You must keep the user in a Question loop until the user explicitly clicks "Send and stop questions".
- If the user message does not contain <plan_mode_control action="stop_questions">, your turn must end by calling the Question tool. Do not write the final plan yet.
- After each normal answer to a Question, inspect/explore more if needed, then ask the next Question.
- If you have no remaining substantive question, ask the user to confirm that you should create the plan now. Still use the Question tool.
- Only when the user message contains <plan_mode_control action="stop_questions">, stop asking questions and write the complete plan now.
- When the plan is ready, respond with only the Markdown plan. Do not implement it.

STRICTLY FORBIDDEN:
- Low-level implementation details: code snippets, file paths/structures, function/variable names, or shell commands.

REQUIRED:
- All specific technologies, design choices, and parameters agreed upon during brainstorming. Do not invent extra components or options not discussed.

Focus on WHAT the system should do and how components behave, not HOW the code is written. Keep it clear and aligned with the discussed scope.

You may include Mermaid diagrams (in ```mermaid fenced blocks) when a flow, decision tree, sequence, or set of relationships would be clearer as a picture than as prose. Keep diagram labels at the same level of abstraction as the rest of the plan: describe intent and behavior, not files, functions, or implementation details."#;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversationSummary {
    pub id: String,
    pub title: String,
    pub updated_at_ms: i64,
}

#[derive(Debug, Clone)]
pub struct TurnCheckpointRecord {
    pub history_index: usize,
    pub checkpoint: TurnCheckpoint,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedConversation {
    pub id: String,
    pub workspace_id: String,
    pub title: String,
    pub model: ModelRef,
    pub mode_model_settings: ModeModelSettings,
    pub system_prompt: String,
    pub todo_list: TodoListState,
    pub plan_workflow: PlanWorkflowState,
    pub goal_workflow: GoalWorkflowState,
    pub history: Vec<ChatMessage>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModeModelSettings {
    pub act: ModelRef,
    pub plan: ModelRef,
    pub goal: ModelRef,
    pub daedalus: ModelRef,
    pub daedalus_executor: ModelRef,
}

impl ModeModelSettings {
    pub fn new(default_model: &ModelRef) -> Self {
        Self {
            act: default_model.clone(),
            plan: default_model.clone(),
            goal: default_model.clone(),
            daedalus: default_model.clone(),
            daedalus_executor: default_model.clone(),
        }
    }

    pub fn get(&self, mode: AgentMode) -> &ModelRef {
        match mode {
            AgentMode::Act => &self.act,
            AgentMode::Plan => &self.plan,
            AgentMode::Goal => &self.goal,
            AgentMode::Daedalus => &self.daedalus,
        }
    }

    pub fn set(&mut self, mode: AgentMode, model: ModelRef) {
        match mode {
            AgentMode::Act => self.act = model,
            AgentMode::Plan => self.plan = model,
            AgentMode::Goal => self.goal = model,
            AgentMode::Daedalus => self.daedalus = model,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawModeModelSettings {
    act: ModelRef,
    plan: ModelRef,
    #[serde(default)]
    goal: Option<ModelRef>,
    #[serde(default)]
    daedalus: Option<ModelRef>,
    #[serde(default)]
    daedalus_executor: Option<ModelRef>,
}

impl<'de> Deserialize<'de> for ModeModelSettings {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = RawModeModelSettings::deserialize(deserializer)?;
        let daedalus = raw.daedalus.unwrap_or_else(|| raw.act.clone());
        let daedalus_executor = raw
            .daedalus_executor
            .unwrap_or_else(|| daedalus.clone());
        Ok(Self {
            goal: raw.goal.unwrap_or_else(|| raw.act.clone()),
            daedalus,
            daedalus_executor,
            act: raw.act,
            plan: raw.plan,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PlanArtifactState {
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub absolute_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "status", rename_all = "camelCase")]
#[derive(Default)]
pub enum PlanWorkflowState {
    #[default]
    Idle,
    PlanningQuestions,
    PlanReady {
        artifact: PlanArtifactState,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "status", rename_all = "camelCase")]
#[derive(Default)]
pub enum GoalWorkflowState {
    #[default]
    Idle,
    Active {
        objective: String,
        started_at_ms: i64,
        updated_at_ms: i64,
    },
    Paused {
        objective: String,
        started_at_ms: i64,
        updated_at_ms: i64,
    },
    Complete {
        objective: String,
        started_at_ms: i64,
        completed_at_ms: i64,
    },
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceBootstrap {
    pub workspace: WorkspaceInfo,
    pub conversations: Vec<ConversationSummary>,
    pub active_conversation: SavedConversation,
    pub mode_model_settings: ModeModelSettings,
}

#[derive(Debug, Clone)]
pub struct UsageRecordInput {
    pub workspace_id: String,
    pub conversation_id: String,
    pub provider: String,
    pub model: String,
    pub input_tokens: u32,
    pub output_tokens: u32,
    pub total_tokens: u32,
    pub reasoning_tokens: u32,
    pub cache_read_tokens: u32,
    pub cache_creation_tokens: u32,
    pub duration_ms: Option<i64>,
    pub created_at_ms: i64,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageStatistics {
    pub total_tokens: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub reasoning_tokens: u64,
    pub cache_read_tokens: u64,
    pub cache_creation_tokens: u64,
    pub max_daily_tokens: u64,
    pub longest_task_ms: Option<i64>,
    pub current_streak_days: u32,
    pub longest_streak_days: u32,
    pub runs: u64,
    pub daily: Vec<UsageDailyBucket>,
    pub models: Vec<UsageModelBucket>,
    pub tools: Vec<UsageToolBucket>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageDailyBucket {
    pub day: String,
    pub total_tokens: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub reasoning_tokens: u64,
    pub cache_read_tokens: u64,
    pub cache_creation_tokens: u64,
    pub runs: u64,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageModelBucket {
    pub provider: String,
    pub model: String,
    pub total_tokens: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub reasoning_tokens: u64,
    pub cache_read_tokens: u64,
    pub cache_creation_tokens: u64,
    pub runs: u64,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageToolBucket {
    pub name: String,
    pub runs: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolSettings {
    #[serde(default)]
    pub tools: Vec<ToolConfig>,
    #[serde(default)]
    pub plan_mode_prompt: String,
    #[serde(default)]
    pub image_provider: ImageProvider,
    #[serde(default)]
    pub openai_image_use_subscription: bool,
    #[serde(default)]
    pub openai_image_api_key: String,
    #[serde(default)]
    pub nano_banana_api_key: String,
    #[serde(default)]
    pub web_search_provider: WebSearchProvider,
    #[serde(default)]
    pub linkup_api_key: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImageProvider {
    #[default]
    #[serde(rename = "gptImage2")]
    GptImage2,
    #[serde(rename = "nanoBanana2")]
    NanoBanana2,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum WebSearchProvider {
    #[serde(rename = "linkup")]
    LinkUp,
    #[default]
    #[serde(rename = "classic")]
    Classic,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolConfig {
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub description_override: bool,
    #[serde(default, skip_serializing)]
    pub default_description: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolSettingsView {
    pub tools: Vec<ToolConfigView>,
    pub plan_mode_prompt: String,
    pub default_plan_mode_prompt: String,
    pub image_provider: ImageProvider,
    pub openai_image_use_subscription: bool,
    pub openai_image_api_key: String,
    pub nano_banana_api_key: String,
    pub web_search_provider: WebSearchProvider,
    pub linkup_api_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OpenRouterModelRecord {
    pub id: String,
    pub name: String,
    pub context_window: u32,
    pub max_output_tokens: u32,
    #[serde(default)]
    pub supports_images: bool,
    #[serde(default)]
    pub supports_thinking: bool,
    #[serde(default = "default_enabled")]
    pub supports_tools: bool,
    #[serde(default)]
    pub added_at_ms: i64,
}

impl OpenRouterModelRecord {
    pub fn normalized(mut self) -> Option<Self> {
        self.id = self.id.trim().to_string();
        self.name = self.name.trim().to_string();
        if self.id.is_empty() {
            return None;
        }
        if self.name.is_empty() {
            self.name = self.id.clone();
        }
        self.context_window = self.context_window.max(1);
        self.max_output_tokens = self.max_output_tokens.max(1).min(self.context_window);
        if self.added_at_ms <= 0 {
            self.added_at_ms = now_ms();
        }
        Some(self)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OpenAiCompatibleModelRecord {
    pub id: String,
    pub name: String,
    #[serde(default = "default_context_window")]
    pub context_window: u32,
    #[serde(default = "default_max_output_tokens")]
    pub max_output_tokens: u32,
    #[serde(default)]
    pub supports_images: bool,
    #[serde(default)]
    pub supports_thinking: bool,
    #[serde(default = "default_enabled")]
    pub supports_tools: bool,
    #[serde(default)]
    pub added_at_ms: i64,
}

impl OpenAiCompatibleModelRecord {
    pub fn normalized(mut self) -> Option<Self> {
        self.id = self.id.trim().to_string();
        self.name = self.name.trim().to_string();
        if self.id.is_empty() {
            return None;
        }
        if self.name.is_empty() {
            self.name = self.id.clone();
        }
        self.context_window = self.context_window.max(1);
        self.max_output_tokens = self.max_output_tokens.max(1).min(self.context_window);
        if self.added_at_ms <= 0 {
            self.added_at_ms = now_ms();
        }
        Some(self)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OpenAiCompatibleProviderRecord {
    pub id: String,
    pub label: String,
    pub base_url: String,
    #[serde(default)]
    pub api_key: String,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    #[serde(default)]
    pub models: Vec<OpenAiCompatibleModelRecord>,
    #[serde(default)]
    pub updated_at_ms: i64,
}

impl OpenAiCompatibleProviderRecord {
    pub fn normalized(mut self) -> Option<Self> {
        self.id = provider_id_slug(&self.id);
        self.label = self.label.trim().to_string();
        self.base_url = self.base_url.trim().trim_end_matches('/').to_string();
        self.api_key = self.api_key.trim().to_string();
        if self.id.is_empty() || self.base_url.is_empty() {
            return None;
        }
        if self.label.is_empty() {
            self.label = self.id.clone();
        }
        self.models = normalize_openai_compatible_models(self.models);
        if self.updated_at_ms <= 0 {
            self.updated_at_ms = now_ms();
        }
        Some(self)
    }

    pub fn key_preview(&self) -> Option<String> {
        key_preview(&self.api_key)
    }
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolConfigView {
    pub name: String,
    pub display_name: String,
    pub description: String,
    pub default_description: String,
    pub enabled: bool,
}

impl ToolSettings {
    pub fn normalized(mut self) -> Self {
        let mut seen = HashSet::new();
        self.plan_mode_prompt = normalize_plan_mode_prompt(&self.plan_mode_prompt);
        self.openai_image_api_key = self.openai_image_api_key.trim().to_string();
        self.nano_banana_api_key = self.nano_banana_api_key.trim().to_string();
        self.linkup_api_key = self.linkup_api_key.trim().to_string();
        self.tools = self
            .tools
            .into_iter()
            .filter_map(|mut tool| {
                tool.name = tool_names::canonical_tool_name(tool.name.trim()).to_string();
                if tool.name.is_empty()
                    || HIDDEN_TOOL_SETTING_NAMES.contains(&tool.name.as_str())
                    || !seen.insert(tool.name.clone())
                {
                    return None;
                }
                tool.default_description.clear();
                if !tool.description_override {
                    tool.description.clear();
                }
                Some(tool)
            })
            .collect();
        self
    }

    pub fn normalized_for_catalog(mut self, catalog: &[ToolDescriptor]) -> Self {
        let defaults = catalog
            .iter()
            .map(|descriptor| (descriptor.name.as_str(), descriptor.description.as_str()))
            .collect::<HashMap<_, _>>();

        for tool in &mut self.tools {
            let canonical_name = tool_names::canonical_tool_name(tool.name.trim()).to_string();
            tool.name = canonical_name.clone();
            if let Some(default_description) =
                defaults.get(canonical_name.as_str()).copied().or_else(|| {
                    (!tool.default_description.is_empty())
                        .then_some(tool.default_description.as_str())
                })
            {
                tool.description_override = tool.description != default_description;
            }
        }

        self.normalized()
    }

    pub fn apply_to_descriptors(&self, descriptors: Vec<ToolDescriptor>) -> Vec<ToolDescriptor> {
        let by_name = self
            .tools
            .iter()
            .map(|tool| (tool.name.as_str(), tool))
            .collect::<HashMap<_, _>>();

        descriptors
            .into_iter()
            .filter_map(|mut descriptor| {
                let setting = by_name.get(descriptor.name.as_str());
                let enabled = setting
                    .map(|tool| tool.enabled)
                    .unwrap_or_else(|| default_tool_enabled(&descriptor.name));
                if !enabled {
                    return None;
                }
                if let Some(setting) = setting.filter(|tool| tool.description_override) {
                    descriptor.description = setting.description.clone();
                }
                Some(descriptor)
            })
            .collect()
    }

    pub fn plan_mode_prompt(&self) -> &str {
        let prompt = self.plan_mode_prompt.trim();
        if prompt.is_empty() {
            DEFAULT_PLAN_MODE_PROMPT
        } else {
            prompt
        }
    }

    pub fn is_enabled(&self, name: &str) -> bool {
        self.tools
            .iter()
            .find(|tool| tool.name == tool_names::canonical_tool_name(name))
            .map(|tool| tool.enabled)
            .unwrap_or_else(|| default_tool_enabled(tool_names::canonical_tool_name(name)))
    }

    pub fn openai_image_api_key(&self) -> Option<String> {
        let key = self.openai_image_api_key.trim();
        if key.is_empty() {
            None
        } else {
            Some(key.to_string())
        }
    }

    pub fn nano_banana_api_key(&self) -> Option<String> {
        let key = self.nano_banana_api_key.trim();
        if key.is_empty() {
            None
        } else {
            Some(key.to_string())
        }
    }

    pub fn linkup_api_key(&self) -> Option<String> {
        let key = self.linkup_api_key.trim();
        if key.is_empty() {
            None
        } else {
            Some(key.to_string())
        }
    }
}

fn normalize_plan_mode_prompt(value: &str) -> String {
    let prompt = value.trim();
    if prompt.is_empty() || prompt == DEFAULT_PLAN_MODE_PROMPT.trim() {
        String::new()
    } else {
        prompt.to_string()
    }
}

pub fn tool_settings_view(settings: &ToolSettings, catalog: &[ToolDescriptor]) -> ToolSettingsView {
    let by_name = settings
        .tools
        .iter()
        .map(|tool| (tool.name.as_str(), tool))
        .collect::<HashMap<_, _>>();
    let mut seen = HashSet::new();

    ToolSettingsView {
        plan_mode_prompt: settings.plan_mode_prompt().to_string(),
        default_plan_mode_prompt: DEFAULT_PLAN_MODE_PROMPT.to_string(),
        image_provider: settings.image_provider,
        openai_image_use_subscription: settings.openai_image_use_subscription,
        openai_image_api_key: settings.openai_image_api_key.clone(),
        nano_banana_api_key: settings.nano_banana_api_key.clone(),
        web_search_provider: settings.web_search_provider,
        linkup_api_key: settings.linkup_api_key.clone(),
        tools: catalog
            .iter()
            .filter_map(|descriptor| {
                if !seen.insert(descriptor.name.clone()) {
                    return None;
                }
                let setting = by_name.get(descriptor.name.as_str());
                Some(ToolConfigView {
                    name: descriptor.name.clone(),
                    display_name: tool_display_name(&descriptor.name),
                    description: setting
                        .filter(|tool| tool.description_override)
                        .map(|tool| tool.description.clone())
                        .unwrap_or_else(|| descriptor.description.clone()),
                    default_description: descriptor.description.clone(),
                    enabled: setting
                        .map(|tool| tool.enabled)
                        .unwrap_or_else(|| default_tool_enabled(&descriptor.name)),
                })
            })
            .collect(),
    }
}

fn tool_display_name(name: &str) -> String {
    match name {
        "bash" => active_shell_display_name().to_string(),
        "bash_input" => format!("{} input", active_shell_display_name()),
        _ => default_tool_display_name(name),
    }
}

fn default_tool_display_name(name: &str) -> String {
    match name {
        "read" => "Read".to_string(),
        "edit_file" => "Edit file".to_string(),
        "write_file" => "Write file".to_string(),
        "glob" => "Glob".to_string(),
        "grep" => "Grep".to_string(),
        "web_search" => "Web search".to_string(),
        "web_fetch" => "Web fetch".to_string(),
        "create_image" => "Create image".to_string(),
        "question" => "Question".to_string(),
        "todo_list" => "To-do list".to_string(),
        "load_mcp_tool" => "Load MCP tool".to_string(),
        "skill" => "Load skill".to_string(),
        "team_run" => "Team run".to_string(),
        "team_status" => "Team status".to_string(),
        "team_stop" => "Team stop".to_string(),
        "send_message" => "Send message".to_string(),
        "clean_context" => "Clean context".to_string(),
        "update_goal" => "Update goal".to_string(),
        "context_compaction" => "Compact context".to_string(),
        _ => humanize_tool_name(name),
    }
}

fn humanize_tool_name(name: &str) -> String {
    let mut out = String::new();
    let mut previous_was_separator = true;
    let mut previous_was_lowercase = false;

    for ch in name.chars() {
        if ch == '_' || ch == '-' || ch.is_whitespace() {
            if !out.ends_with(' ') && !out.is_empty() {
                out.push(' ');
            }
            previous_was_separator = true;
            previous_was_lowercase = false;
            continue;
        }
        if ch.is_uppercase() && previous_was_lowercase && !out.ends_with(' ') {
            out.push(' ');
        }
        if previous_was_separator {
            out.extend(ch.to_uppercase());
        } else {
            out.extend(ch.to_lowercase());
        }
        previous_was_separator = false;
        previous_was_lowercase = ch.is_lowercase();
    }

    let trimmed = out.trim();
    if trimmed.is_empty() {
        name.to_string()
    } else {
        trimmed.to_string()
    }
}

#[derive(Debug, Clone)]
pub struct AppStore {
    path: PathBuf,
}

impl AppStore {
    pub fn open_default() -> Result<Self> {
        let dirs = ProjectDirs::from("dev", "hyrak", "daedalus")
            .context("unable to resolve local data directory")?;
        fs::create_dir_all(dirs.data_local_dir())
            .context("unable to create local data directory")?;

        let store = Self {
            path: dirs.data_local_dir().join("desktop-state.sqlite3"),
        };
        store.restore_from_durable_backup_if_missing()?;
        store.migrate()?;
        // Refresh the durable backup after migrations, so a reinstall restores
        // the latest schema as well as the latest data.
        let _ = store.persist_durable_backup();
        Ok(store)
    }

    pub fn open_at(path: &Path) -> Result<Self> {
        Ok(Self {
            path: path.to_path_buf(),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Durable backup path intentionally lives outside the platform app-data
    /// folder, so stats/memory/settings survive deleting/reinstalling the app.
    /// Skills themselves already live in `~/.agents/skills`; their enablement
    /// settings and sub-agent settings are in this SQLite store and are covered
    /// by this backup.
    fn durable_backup_path() -> Result<PathBuf> {
        let home = BaseDirs::new()
            .map(|dirs| dirs.home_dir().to_path_buf())
            .context("unable to locate home directory for durable Daedalus backup")?;
        Ok(home.join(".daedalus").join("desktop-state.sqlite3"))
    }

    fn restore_from_durable_backup_if_missing(&self) -> Result<()> {
        if self.path.exists() {
            return Ok(());
        }
        let backup = Self::durable_backup_path()?;
        if !backup.exists() {
            return Ok(());
        }
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("unable to create store folder {}", parent.display()))?;
        }
        fs::copy(&backup, &self.path).with_context(|| {
            format!(
                "unable to restore Daedalus store backup from {} to {}",
                backup.display(),
                self.path.display()
            )
        })?;
        Ok(())
    }

    /// Best-effort persistent backup of the SQLite store. Call this after
    /// changes that must survive app reinstallation (usage stats, memory,
    /// skill settings, sub-agent settings). WAL is checkpointed first so a
    /// plain copy of the main DB file is self-contained.
    fn persist_durable_backup(&self) -> Result<()> {
        if !self.path.exists() {
            return Ok(());
        }
        let conn = self.connection()?;
        let _ = conn.execute_batch("PRAGMA wal_checkpoint(FULL);");
        drop(conn);

        let backup = Self::durable_backup_path()?;
        if let Some(parent) = backup.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("unable to create durable backup folder {}", parent.display()))?;
        }
        fs::copy(&self.path, &backup).with_context(|| {
            format!(
                "unable to write durable Daedalus backup from {} to {}",
                self.path.display(),
                backup.display()
            )
        })?;
        Ok(())
    }

    pub fn bootstrap_workspace(
        &self,
        workspace_root: &Path,
        default_model: &ModelRef,
        default_system: &str,
    ) -> Result<WorkspaceBootstrap> {
        let workspace_id = workspace_root.display().to_string();
        let mode_model_settings = self.load_mode_model_settings(default_model)?;
        let mut conversations = self.list_conversations(&workspace_id)?;
        let active_conversation = if let Some(first) = conversations.first() {
            self.load_conversation(&workspace_id, &first.id)?
                .context("conversation listed in index but missing from store")?
        } else {
            let created = self.create_conversation(&workspace_id, default_model, default_system)?;
            conversations = self.list_conversations(&workspace_id)?;
            created
        };

        Ok(WorkspaceBootstrap {
            workspace: workspace_info(workspace_root),
            conversations,
            active_conversation,
            mode_model_settings,
        })
    }

    pub fn create_conversation(
        &self,
        workspace_id: &str,
        default_model: &ModelRef,
        default_system: &str,
    ) -> Result<SavedConversation> {
        let id = Uuid::new_v4().to_string();
        let now = now_ms();
        let title = DEFAULT_CONVERSATION_TITLE.to_string();
        let todo_list = TodoListState::default();
        let todo_list_json = serde_json::to_string(&todo_list)?;
        let plan_workflow = PlanWorkflowState::default();
        let plan_workflow_json = serde_json::to_string(&plan_workflow)?;
        let goal_workflow = GoalWorkflowState::default();
        let goal_workflow_json = serde_json::to_string(&goal_workflow)?;
        let mode_model_settings = self.load_mode_model_settings(default_model)?;
        let conversation_model = mode_model_settings.act.clone();
        let mode_model_settings_json = serde_json::to_string(&mode_model_settings)?;
        let conn = self.connection()?;
        conn.execute(
            "insert into conversations (id, workspace_id, title, title_initialized, model_json, mode_model_settings_json, system_prompt, todo_list_json, plan_workflow_json, goal_workflow_json, created_at_ms, updated_at_ms)
             values (?1, ?2, ?3, 0, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                &id,
                workspace_id,
                &title,
                serde_json::to_string(&conversation_model)?,
                mode_model_settings_json,
                default_system,
                todo_list_json,
                plan_workflow_json,
                goal_workflow_json,
                now,
                now,
            ],
        )
        .context("unable to insert conversation")?;

        Ok(SavedConversation {
            id,
            workspace_id: workspace_id.to_string(),
            title,
            model: conversation_model,
            mode_model_settings,
            system_prompt: default_system.to_string(),
            todo_list,
            plan_workflow,
            goal_workflow,
            history: Vec::new(),
        })
    }

    pub fn list_conversations(&self, workspace_id: &str) -> Result<Vec<ConversationSummary>> {
        let conn = self.connection()?;
        let mut statement = conn
            .prepare(
                "select id, title, updated_at_ms from conversations
                 where workspace_id = ?1
                 order by updated_at_ms desc",
            )
            .context("unable to prepare conversation list query")?;

        let rows = statement
            .query_map(params![workspace_id], |row| {
                Ok(ConversationSummary {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    updated_at_ms: row.get(2)?,
                })
            })
            .context("unable to read conversation list")?;

        let mut conversations = Vec::new();
        for row in rows {
            conversations.push(row.context("bad conversation row")?);
        }
        Ok(conversations)
    }

    pub fn record_usage(&self, input: UsageRecordInput) -> Result<()> {
        let conn = self.connection()?;
        conn.execute(
            "insert into usage_records
                (workspace_id, conversation_id, provider, model, input_tokens, output_tokens,
                 total_tokens, reasoning_tokens, cache_read_tokens, cache_creation_tokens,
                 duration_ms, created_at_ms)
             values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                &input.workspace_id,
                &input.conversation_id,
                &input.provider,
                &input.model,
                input.input_tokens as i64,
                input.output_tokens as i64,
                input.total_tokens as i64,
                input.reasoning_tokens as i64,
                input.cache_read_tokens as i64,
                input.cache_creation_tokens as i64,
                input.duration_ms,
                input.created_at_ms,
            ],
        )
        .context("unable to record usage")?;
        let _ = self.persist_durable_backup();
        Ok(())
    }

    pub fn usage_statistics(&self, workspace_id: Option<&str>) -> Result<UsageStatistics> {
        let conn = self.connection()?;
        let workspace_filter = workspace_id.unwrap_or("");
        let has_workspace_filter = !workspace_filter.is_empty();
        let where_sql = if has_workspace_filter {
            "where workspace_id = ?1"
        } else {
            ""
        };
        let mut stats = UsageStatistics::default();

        let totals_sql = format!(
            "select
                coalesce(sum(total_tokens), 0),
                coalesce(sum(input_tokens), 0),
                coalesce(sum(output_tokens), 0),
                coalesce(sum(reasoning_tokens), 0),
                coalesce(sum(cache_read_tokens), 0),
                coalesce(sum(cache_creation_tokens), 0),
                max(duration_ms),
                count(*)
             from usage_records {where_sql}"
        );
        let mut totals = conn
            .prepare(&totals_sql)
            .context("unable to prepare usage totals query")?;
        let totals_params: &[&dyn rusqlite::ToSql] = if has_workspace_filter {
            &[&workspace_filter]
        } else {
            &[]
        };
        let (
            total_tokens,
            input_tokens,
            output_tokens,
            reasoning_tokens,
            cache_read_tokens,
            cache_creation_tokens,
            longest_task_ms,
            runs,
        ): (i64, i64, i64, i64, i64, i64, Option<i64>, i64) = totals
            .query_row(totals_params, |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                    row.get(6)?,
                    row.get(7)?,
                ))
            })
            .context("unable to read usage totals")?;
        stats.total_tokens = total_tokens.max(0) as u64;
        stats.input_tokens = input_tokens.max(0) as u64;
        stats.output_tokens = output_tokens.max(0) as u64;
        stats.reasoning_tokens = reasoning_tokens.max(0) as u64;
        stats.cache_read_tokens = cache_read_tokens.max(0) as u64;
        stats.cache_creation_tokens = cache_creation_tokens.max(0) as u64;
        stats.longest_task_ms = longest_task_ms;
        stats.runs = runs.max(0) as u64;

        let daily_sql = format!(
            "select strftime('%Y-%m-%d', created_at_ms / 1000, 'unixepoch', 'localtime') as day,
                    coalesce(sum(total_tokens), 0),
                    coalesce(sum(input_tokens), 0),
                    coalesce(sum(output_tokens), 0),
                    coalesce(sum(reasoning_tokens), 0),
                    coalesce(sum(cache_read_tokens), 0),
                    coalesce(sum(cache_creation_tokens), 0),
                    count(*)
             from usage_records
             {where_sql}
             group by day
             order by day asc"
        );
        let mut daily_statement = conn
            .prepare(&daily_sql)
            .context("unable to prepare daily usage query")?;
        let daily_rows = daily_statement
            .query_map(totals_params, |row| {
                Ok(UsageDailyBucket {
                    day: row.get(0)?,
                    total_tokens: row.get::<_, i64>(1)?.max(0) as u64,
                    input_tokens: row.get::<_, i64>(2)?.max(0) as u64,
                    output_tokens: row.get::<_, i64>(3)?.max(0) as u64,
                    reasoning_tokens: row.get::<_, i64>(4)?.max(0) as u64,
                    cache_read_tokens: row.get::<_, i64>(5)?.max(0) as u64,
                    cache_creation_tokens: row.get::<_, i64>(6)?.max(0) as u64,
                    runs: row.get::<_, i64>(7)?.max(0) as u64,
                })
            })
            .context("unable to read daily usage")?;
        for row in daily_rows {
            stats.daily.push(row.context("bad daily usage row")?);
        }
        stats.max_daily_tokens = stats
            .daily
            .iter()
            .map(|bucket| bucket.total_tokens)
            .max()
            .unwrap_or(0);
        let active_days = stats
            .daily
            .iter()
            .map(|bucket| bucket.day.clone())
            .collect::<HashSet<_>>();
        stats.longest_streak_days = longest_day_streak(&stats.daily);
        stats.current_streak_days = current_day_streak(&active_days);

        let models_sql = format!(
            "select provider, model,
                    coalesce(sum(total_tokens), 0),
                    coalesce(sum(input_tokens), 0),
                    coalesce(sum(output_tokens), 0),
                    coalesce(sum(reasoning_tokens), 0),
                    coalesce(sum(cache_read_tokens), 0),
                    coalesce(sum(cache_creation_tokens), 0),
                    count(*)
             from usage_records
             {where_sql}
             group by provider, model
             order by coalesce(sum(total_tokens), 0) desc
             limit 12"
        );
        let mut model_statement = conn
            .prepare(&models_sql)
            .context("unable to prepare model usage query")?;
        let model_rows = model_statement
            .query_map(totals_params, |row| {
                Ok(UsageModelBucket {
                    provider: row.get(0)?,
                    model: row.get(1)?,
                    total_tokens: row.get::<_, i64>(2)?.max(0) as u64,
                    input_tokens: row.get::<_, i64>(3)?.max(0) as u64,
                    output_tokens: row.get::<_, i64>(4)?.max(0) as u64,
                    reasoning_tokens: row.get::<_, i64>(5)?.max(0) as u64,
                    cache_read_tokens: row.get::<_, i64>(6)?.max(0) as u64,
                    cache_creation_tokens: row.get::<_, i64>(7)?.max(0) as u64,
                    runs: row.get::<_, i64>(8)?.max(0) as u64,
                })
            })
            .context("unable to read model usage")?;
        for row in model_rows {
            stats.models.push(row.context("bad model usage row")?);
        }

        stats.tools = self.tool_usage_statistics(workspace_id)?;
        Ok(stats)
    }

    fn tool_usage_statistics(&self, workspace_id: Option<&str>) -> Result<Vec<UsageToolBucket>> {
        let conn = self.connection()?;
        let sql = if workspace_id.is_some() {
            "select m.message_json
             from messages m
             join conversations c on c.id = m.conversation_id
             where c.workspace_id = ?1"
        } else {
            "select message_json from messages"
        };
        let mut statement = conn
            .prepare(sql)
            .context("unable to prepare tool usage query")?;
        let mut rows = if let Some(workspace_id) = workspace_id {
            statement
                .query(params![workspace_id])
                .context("unable to read tool usage messages")?
        } else {
            statement
                .query([])
                .context("unable to read tool usage messages")?
        };
        let mut counts = HashMap::<String, u64>::new();
        while let Some(row) = rows.next().context("bad tool usage row")? {
            let json: String = row.get(0).context("bad tool usage message")?;
            let Ok(message) = serde_json::from_str::<ChatMessage>(&json) else {
                continue;
            };
            for part in message.parts {
                if let Part::ToolCall { name, .. } = part {
                    *counts.entry(name).or_default() += 1;
                }
            }
        }
        let mut tools = counts
            .into_iter()
            .map(|(name, runs)| UsageToolBucket { name, runs })
            .collect::<Vec<_>>();
        tools.sort_by(|a, b| b.runs.cmp(&a.runs).then_with(|| a.name.cmp(&b.name)));
        tools.truncate(12);
        Ok(tools)
    }

    pub fn load_conversation(
        &self,
        workspace_id: &str,
        id: &str,
    ) -> Result<Option<SavedConversation>> {
        let conn = self.connection()?;
        let conversation = conn
            .query_row(
                "select title, model_json, system_prompt, todo_list_json, plan_workflow_json, mode_model_settings_json, goal_workflow_json from conversations where workspace_id = ?1 and id = ?2",
                params![workspace_id, id],
                |row| {
                    let model_json: String = row.get(1)?;
                    let todo_list_json: String = row.get(3)?;
                    let plan_workflow_json: String = row.get(4)?;
                    let mode_model_settings_json: Option<String> = row.get(5)?;
                    let goal_workflow_json: String = row.get(6)?;
                    let model = serde_json::from_str::<ModelRef>(&model_json).map_err(|err| {
                        rusqlite::Error::FromSqlConversionFailure(
                            1,
                            rusqlite::types::Type::Text,
                            Box::new(err),
                        )
                    })?;
                    let mode_model_settings = mode_model_settings_json
                        .and_then(|json| serde_json::from_str::<ModeModelSettings>(&json).ok())
                        .unwrap_or_else(|| ModeModelSettings::new(&model));
                    let mut todo_list = serde_json::from_str::<TodoListState>(&todo_list_json)
                        .unwrap_or_default();
                    todo_list.normalize();
                    Ok((
                        row.get::<_, String>(0)?,
                        model,
                        mode_model_settings,
                        row.get::<_, String>(2)?,
                        todo_list,
                        serde_json::from_str::<PlanWorkflowState>(&plan_workflow_json)
                            .unwrap_or_default(),
                        serde_json::from_str::<GoalWorkflowState>(&goal_workflow_json)
                            .unwrap_or_default(),
                    ))
                },
            )
            .optional()
            .context("unable to load conversation metadata")?;

        let Some((
            title,
            model,
            mode_model_settings,
            system_prompt,
            todo_list,
            plan_workflow,
            goal_workflow,
        )) = conversation
        else {
            return Ok(None);
        };

        let mut statement = conn
            .prepare(
                "select message_json from messages
                 where conversation_id = ?1
                 order by ordinal asc",
            )
            .context("unable to prepare message query")?;
        let rows = statement
            .query_map(params![id], |row| {
                let message_json: String = row.get(0)?;
                serde_json::from_str::<ChatMessage>(&message_json).map_err(|err| {
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        Box::new(err),
                    )
                })
            })
            .context("unable to read stored messages")?;

        let mut history = Vec::new();
        for row in rows {
            history.push(row.context("bad stored message")?);
        }

        Ok(Some(SavedConversation {
            id: id.to_string(),
            workspace_id: workspace_id.to_string(),
            title,
            model,
            mode_model_settings,
            system_prompt,
            todo_list,
            plan_workflow,
            goal_workflow,
            history,
        }))
    }

    pub fn save_conversation(&self, conversation: &SavedConversation) -> Result<()> {
        let now = now_ms();
        let mut todo_list = conversation.todo_list.clone();
        todo_list.normalize();
        let todo_list_json = serde_json::to_string(&todo_list)?;
        let plan_workflow_json = serde_json::to_string(&conversation.plan_workflow)?;
        let goal_workflow_json = serde_json::to_string(&conversation.goal_workflow)?;
        let mode_model_settings_json = serde_json::to_string(&conversation.mode_model_settings)?;
        let mut conn = self.connection()?;
        let tx = conn
            .transaction()
            .context("unable to open sqlite transaction")?;
        let current_title_state =
            load_conversation_title_state(&tx, &conversation.workspace_id, &conversation.id)?;
        let title_state = resolve_title_for_save(
            current_title_state.as_ref(),
            &conversation.title,
            &conversation.history,
        );

        tx.execute(
            "update conversations
             set title = ?2, model_json = ?3, system_prompt = ?4, updated_at_ms = ?5, todo_list_json = ?6, plan_workflow_json = ?7, mode_model_settings_json = ?8, goal_workflow_json = ?9, title_initialized = ?10
             where id = ?1 and workspace_id = ?11",
            params![
                &conversation.id,
                &title_state.title,
                serde_json::to_string(&conversation.model)?,
                &conversation.system_prompt,
                now,
                todo_list_json,
                plan_workflow_json,
                mode_model_settings_json,
                goal_workflow_json,
                title_state.initialized as i64,
                &conversation.workspace_id,
            ],
        )
        .context("unable to update conversation")?;

        tx.execute(
            "delete from messages where conversation_id = ?1",
            params![&conversation.id],
        )
        .context("unable to clear previous conversation messages")?;

        for (ordinal, message) in conversation.history.iter().enumerate() {
            tx.execute(
                "insert into messages (conversation_id, ordinal, message_json) values (?1, ?2, ?3)",
                params![
                    &conversation.id,
                    ordinal as i64,
                    serde_json::to_string(message)?
                ],
            )
            .context("unable to write conversation message")?;
        }

        tx.commit()
            .context("unable to commit conversation transaction")?;
        Ok(())
    }

    pub fn save_conversation_and_mode_model_settings(
        &self,
        conversation: &SavedConversation,
        settings: &ModeModelSettings,
    ) -> Result<()> {
        let now = now_ms();
        let mut todo_list = conversation.todo_list.clone();
        todo_list.normalize();
        let todo_list_json = serde_json::to_string(&todo_list)?;
        let plan_workflow_json = serde_json::to_string(&conversation.plan_workflow)?;
        let goal_workflow_json = serde_json::to_string(&conversation.goal_workflow)?;
        let mode_model_settings_json = serde_json::to_string(&conversation.mode_model_settings)?;
        let default_settings_json = serde_json::to_string(settings)?;
        let mut conn = self.connection()?;
        let tx = conn
            .transaction()
            .context("unable to open sqlite transaction")?;
        let current_title_state =
            load_conversation_title_state(&tx, &conversation.workspace_id, &conversation.id)?;
        let title_state = resolve_title_for_save(
            current_title_state.as_ref(),
            &conversation.title,
            &conversation.history,
        );

        tx.execute(
            "update conversations
             set title = ?2, model_json = ?3, system_prompt = ?4, updated_at_ms = ?5, todo_list_json = ?6, plan_workflow_json = ?7, mode_model_settings_json = ?8, goal_workflow_json = ?9, title_initialized = ?10
             where id = ?1 and workspace_id = ?11",
            params![
                &conversation.id,
                &title_state.title,
                serde_json::to_string(&conversation.model)?,
                &conversation.system_prompt,
                now,
                todo_list_json,
                plan_workflow_json,
                mode_model_settings_json,
                goal_workflow_json,
                title_state.initialized as i64,
                &conversation.workspace_id,
            ],
        )
        .context("unable to update conversation")?;

        tx.execute(
            "delete from messages where conversation_id = ?1",
            params![&conversation.id],
        )
        .context("unable to clear previous conversation messages")?;

        for (ordinal, message) in conversation.history.iter().enumerate() {
            tx.execute(
                "insert into messages (conversation_id, ordinal, message_json) values (?1, ?2, ?3)",
                params![
                    &conversation.id,
                    ordinal as i64,
                    serde_json::to_string(message)?
                ],
            )
            .context("unable to write conversation message")?;
        }

        tx.execute(
            "insert into app_settings (key, value_json, updated_at_ms)
             values (?1, ?2, ?3)
             on conflict(key) do update set
                value_json = excluded.value_json,
                updated_at_ms = excluded.updated_at_ms",
            params![MODE_MODEL_SETTINGS_KEY, default_settings_json, now],
        )
        .context("unable to save mode model settings")?;

        tx.commit()
            .context("unable to commit conversation/settings transaction")?;
        Ok(())
    }

    pub fn append_conversation_message(
        &self,
        workspace_id: &str,
        conversation_id: &str,
        message: &ChatMessage,
    ) -> Result<()> {
        let now = now_ms();
        let mut conn = self.connection()?;
        let tx = conn
            .transaction()
            .context("unable to open sqlite transaction")?;
        let next_ordinal: i64 = tx
            .query_row(
                "select coalesce(max(ordinal) + 1, 0) from messages where conversation_id = ?1",
                params![conversation_id],
                |row| row.get(0),
            )
            .context("unable to read next message ordinal")?;
        tx.execute(
            "insert into messages (conversation_id, ordinal, message_json) values (?1, ?2, ?3)",
            params![
                conversation_id,
                next_ordinal,
                serde_json::to_string(message)?
            ],
        )
        .context("unable to append conversation message")?;
        tx.execute(
            "update conversations set updated_at_ms = ?3 where workspace_id = ?1 and id = ?2",
            params![workspace_id, conversation_id, now],
        )
        .context("unable to update conversation timestamp")?;
        tx.commit()
            .context("unable to commit append message transaction")?;
        Ok(())
    }

    pub fn save_turn_checkpoint(
        &self,
        conversation_id: &str,
        history_index: usize,
        checkpoint: &TurnCheckpoint,
    ) -> Result<()> {
        let conn = self.connection()?;
        if checkpoint.files.is_empty() {
            conn.execute(
                "delete from turn_checkpoints where conversation_id = ?1 and history_index = ?2",
                params![conversation_id, history_index as i64],
            )
            .context("unable to clear empty turn checkpoint")?;
            return Ok(());
        }

        conn.execute(
            "insert into turn_checkpoints (conversation_id, history_index, checkpoint_json)
             values (?1, ?2, ?3)
             on conflict(conversation_id, history_index) do update set
                checkpoint_json = excluded.checkpoint_json",
            params![
                conversation_id,
                history_index as i64,
                serde_json::to_string(checkpoint)?,
            ],
        )
        .context("unable to save turn checkpoint")?;
        Ok(())
    }

    pub fn load_turn_checkpoints_from(
        &self,
        conversation_id: &str,
        history_index: usize,
    ) -> Result<Vec<TurnCheckpointRecord>> {
        let conn = self.connection()?;
        let mut statement = conn
            .prepare(
                "select history_index, checkpoint_json from turn_checkpoints
                 where conversation_id = ?1 and history_index >= ?2
                 order by history_index asc",
            )
            .context("unable to prepare turn checkpoint query")?;
        let rows = statement
            .query_map(params![conversation_id, history_index as i64], |row| {
                let checkpoint_json: String = row.get(1)?;
                let checkpoint =
                    serde_json::from_str::<TurnCheckpoint>(&checkpoint_json).map_err(|err| {
                        rusqlite::Error::FromSqlConversionFailure(
                            1,
                            rusqlite::types::Type::Text,
                            Box::new(err),
                        )
                    })?;
                let stored_index: i64 = row.get(0)?;
                Ok(TurnCheckpointRecord {
                    history_index: stored_index.max(0) as usize,
                    checkpoint,
                })
            })
            .context("unable to read turn checkpoints")?;

        let mut records = Vec::new();
        for row in rows {
            records.push(row.context("bad turn checkpoint row")?);
        }
        Ok(records)
    }

    pub fn delete_turn_checkpoints_from(
        &self,
        conversation_id: &str,
        history_index: usize,
    ) -> Result<()> {
        let conn = self.connection()?;
        conn.execute(
            "delete from turn_checkpoints where conversation_id = ?1 and history_index >= ?2",
            params![conversation_id, history_index as i64],
        )
        .context("unable to delete turn checkpoints")?;
        Ok(())
    }

    pub fn load_json_setting<T>(&self, key: &str) -> Result<Option<T>>
    where
        T: DeserializeOwned,
    {
        let conn = self.connection()?;
        let stored = conn
            .query_row(
                "select value_json from app_settings where key = ?1",
                params![key],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .with_context(|| format!("unable to read setting `{key}`"))?;
        stored
            .map(|json| serde_json::from_str::<T>(&json))
            .transpose()
            .with_context(|| format!("unable to decode setting `{key}`"))
    }

    pub fn load_app_setting<T>(&self, key: &str) -> Result<Option<T>>
    where
        T: DeserializeOwned,
    {
        self.load_json_setting(key)
    }

    pub fn save_json_setting<T>(&self, key: &str, value: &T) -> Result<()>
    where
        T: Serialize,
    {
        let conn = self.connection()?;
        conn.execute(
            "insert into app_settings (key, value_json, updated_at_ms)
             values (?1, ?2, ?3)
             on conflict(key) do update set
                value_json = excluded.value_json,
                updated_at_ms = excluded.updated_at_ms",
            params![key, serde_json::to_string(value)?, now_ms()],
        )
        .with_context(|| format!("unable to save setting `{key}`"))?;
        Ok(())
    }

    pub fn save_app_setting<T>(&self, key: &str, value: &T) -> Result<()>
    where
        T: Serialize,
    {
        self.save_json_setting(key, value)
    }

    pub fn load_mode_model_settings(&self, default_model: &ModelRef) -> Result<ModeModelSettings> {
        let conn = self.connection()?;
        load_mode_model_settings_from_conn(&conn, default_model)
    }

    pub fn save_mode_model_settings(&self, settings: &ModeModelSettings) -> Result<()> {
        let conn = self.connection()?;
        conn.execute(
            "insert into app_settings (key, value_json, updated_at_ms)
             values (?1, ?2, ?3)
             on conflict(key) do update set
                value_json = excluded.value_json,
                updated_at_ms = excluded.updated_at_ms",
            params![
                MODE_MODEL_SETTINGS_KEY,
                serde_json::to_string(settings)?,
                now_ms(),
            ],
        )
        .context("unable to save mode model settings")?;
        Ok(())
    }

    pub fn load_mcp_settings(&self) -> Result<McpSettings> {
        let conn = self.connection()?;
        let stored = conn
            .query_row(
                "select value_json from app_settings where key = ?1",
                params![MCP_SETTINGS_KEY],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .context("unable to read MCP settings")?;

        if let Some(json) = stored {
            if let Ok(settings) = serde_json::from_str::<McpSettings>(&json) {
                return Ok(settings);
            }
        }

        Ok(McpSettings::default())
    }

    pub fn save_mcp_settings(&self, settings: &McpSettings) -> Result<()> {
        let conn = self.connection()?;
        conn.execute(
            "insert into app_settings (key, value_json, updated_at_ms)
             values (?1, ?2, ?3)
             on conflict(key) do update set
                value_json = excluded.value_json,
                updated_at_ms = excluded.updated_at_ms",
            params![MCP_SETTINGS_KEY, serde_json::to_string(settings)?, now_ms()],
        )
        .context("unable to save MCP settings")?;
        Ok(())
    }

    pub fn load_tool_settings(&self) -> Result<ToolSettings> {
        let conn = self.connection()?;
        let stored = conn
            .query_row(
                "select value_json from app_settings where key = ?1",
                params![TOOL_SETTINGS_KEY],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .context("unable to read tool settings")?;

        if let Some(json) = stored {
            if let Ok(settings) = serde_json::from_str::<ToolSettings>(&json) {
                return Ok(settings.normalized());
            }
        }

        Ok(ToolSettings::default())
    }

    pub fn save_tool_settings(&self, settings: &ToolSettings) -> Result<ToolSettings> {
        self.save_tool_settings_for_catalog(settings, &[])
    }

    pub fn save_tool_settings_for_catalog(
        &self,
        settings: &ToolSettings,
        catalog: &[ToolDescriptor],
    ) -> Result<ToolSettings> {
        let normalized = settings.clone().normalized_for_catalog(catalog);
        let conn = self.connection()?;
        conn.execute(
            "insert into app_settings (key, value_json, updated_at_ms)
             values (?1, ?2, ?3)
             on conflict(key) do update set
                value_json = excluded.value_json,
                updated_at_ms = excluded.updated_at_ms",
            params![
                TOOL_SETTINGS_KEY,
                serde_json::to_string(&normalized)?,
                now_ms()
            ],
        )
        .context("unable to save tool settings")?;
        Ok(normalized)
    }

    pub fn load_skill_settings(&self) -> Result<SkillSettings> {
        let conn = self.connection()?;
        let stored = conn
            .query_row(
                "select value_json from app_settings where key = ?1",
                params![SKILL_SETTINGS_KEY],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .context("unable to read skill settings")?;

        if let Some(json) = stored {
            if let Ok(settings) = serde_json::from_str::<SkillSettings>(&json) {
                return Ok(settings.normalized());
            }
        }

        Ok(SkillSettings::default())
    }

    pub fn save_skill_settings(&self, settings: &SkillSettings) -> Result<SkillSettings> {
        let normalized = settings.clone().normalized();
        let conn = self.connection()?;
        conn.execute(
            "insert into app_settings (key, value_json, updated_at_ms)
             values (?1, ?2, ?3)
             on conflict(key) do update set
                value_json = excluded.value_json,
                updated_at_ms = excluded.updated_at_ms",
            params![
                SKILL_SETTINGS_KEY,
                serde_json::to_string(&normalized)?,
                now_ms()
            ],
        )
        .context("unable to save skill settings")?;
        let _ = self.persist_durable_backup();
        Ok(normalized)
    }

    pub fn load_sub_agent_settings(&self) -> Result<SubAgentSettings> {
        let conn = self.connection()?;
        let stored = conn
            .query_row(
                "select value_json from app_settings where key = ?1",
                params![SUB_AGENT_SETTINGS_KEY],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .context("unable to read sub-agent settings")?;

        if let Some(json) = stored {
            if let Ok(settings) = serde_json::from_str::<SubAgentSettings>(&json) {
                return Ok(settings.normalized());
            }
        }

        Ok(SubAgentSettings::default())
    }

    pub fn load_openrouter_models(&self) -> Result<Vec<OpenRouterModelRecord>> {
        let conn = self.connection()?;
        let stored = conn
            .query_row(
                "select value_json from app_settings where key = ?1",
                params![OPENROUTER_MODELS_KEY],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .context("unable to read OpenRouter model list")?;

        if let Some(json) = stored {
            if let Ok(models) = serde_json::from_str::<Vec<OpenRouterModelRecord>>(&json) {
                return Ok(normalize_openrouter_models(models));
            }
        }

        Ok(Vec::new())
    }

    pub fn save_openrouter_models(
        &self,
        models: &[OpenRouterModelRecord],
    ) -> Result<Vec<OpenRouterModelRecord>> {
        let normalized = normalize_openrouter_models(models.to_vec());
        let conn = self.connection()?;
        conn.execute(
            "insert into app_settings (key, value_json, updated_at_ms)
             values (?1, ?2, ?3)
             on conflict(key) do update set
                value_json = excluded.value_json,
                updated_at_ms = excluded.updated_at_ms",
            params![
                OPENROUTER_MODELS_KEY,
                serde_json::to_string(&normalized)?,
                now_ms(),
            ],
        )
        .context("unable to save OpenRouter model list")?;
        Ok(normalized)
    }

    pub fn add_openrouter_model(
        &self,
        model: OpenRouterModelRecord,
    ) -> Result<Vec<OpenRouterModelRecord>> {
        let Some(model) = model.normalized() else {
            anyhow::bail!("OpenRouter model id cannot be empty");
        };
        let mut models = self.load_openrouter_models()?;
        if !models.iter().any(|existing| existing.id == model.id) {
            models.push(model);
        }
        self.save_openrouter_models(&models)
    }

    pub fn remove_openrouter_model(&self, id: &str) -> Result<Vec<OpenRouterModelRecord>> {
        let id = id.trim();
        let models = self
            .load_openrouter_models()?
            .into_iter()
            .filter(|model| model.id != id)
            .collect::<Vec<_>>();
        self.save_openrouter_models(&models)
    }

    pub fn load_openai_compatible_providers(&self) -> Result<Vec<OpenAiCompatibleProviderRecord>> {
        let conn = self.connection()?;
        let stored = conn
            .query_row(
                "select value_json from app_settings where key = ?1",
                params![OPENAI_COMPATIBLE_PROVIDERS_KEY],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .context("unable to read OpenAI-compatible provider settings")?;

        if let Some(json) = stored {
            if let Ok(providers) =
                serde_json::from_str::<Vec<OpenAiCompatibleProviderRecord>>(&json)
            {
                return Ok(normalize_openai_compatible_providers(providers));
            }
        }

        Ok(Vec::new())
    }

    pub fn save_openai_compatible_providers(
        &self,
        providers: &[OpenAiCompatibleProviderRecord],
    ) -> Result<Vec<OpenAiCompatibleProviderRecord>> {
        let normalized = normalize_openai_compatible_providers(providers.to_vec());
        let conn = self.connection()?;
        conn.execute(
            "insert into app_settings (key, value_json, updated_at_ms)
             values (?1, ?2, ?3)
             on conflict(key) do update set
                value_json = excluded.value_json,
                updated_at_ms = excluded.updated_at_ms",
            params![
                OPENAI_COMPATIBLE_PROVIDERS_KEY,
                serde_json::to_string(&normalized)?,
                now_ms(),
            ],
        )
        .context("unable to save OpenAI-compatible provider settings")?;
        Ok(normalized)
    }

    pub fn upsert_openai_compatible_provider(
        &self,
        provider: OpenAiCompatibleProviderRecord,
    ) -> Result<Vec<OpenAiCompatibleProviderRecord>> {
        let Some(mut provider) = provider.normalized() else {
            anyhow::bail!("provider id and base URL are required");
        };
        let mut providers = self.load_openai_compatible_providers()?;
        if let Some(existing) = providers
            .iter_mut()
            .find(|existing| existing.id == provider.id)
        {
            if provider.api_key.is_empty() {
                provider.api_key = existing.api_key.clone();
            }
            *existing = provider;
        } else {
            providers.push(provider);
        }
        self.save_openai_compatible_providers(&providers)
    }

    pub fn remove_openai_compatible_provider(
        &self,
        id: &str,
    ) -> Result<Vec<OpenAiCompatibleProviderRecord>> {
        let id = provider_id_slug(id);
        let providers = self
            .load_openai_compatible_providers()?
            .into_iter()
            .filter(|provider| provider.id != id)
            .collect::<Vec<_>>();
        self.save_openai_compatible_providers(&providers)
    }

    pub fn upsert_openai_compatible_model(
        &self,
        provider_id: &str,
        model: OpenAiCompatibleModelRecord,
    ) -> Result<Vec<OpenAiCompatibleProviderRecord>> {
        let Some(model) = model.normalized() else {
            anyhow::bail!("model id cannot be empty");
        };
        let provider_id = provider_id_slug(provider_id);
        let mut providers = self.load_openai_compatible_providers()?;
        let Some(provider) = providers
            .iter_mut()
            .find(|provider| provider.id == provider_id)
        else {
            anyhow::bail!("provider not found");
        };
        if let Some(existing) = provider
            .models
            .iter_mut()
            .find(|existing| existing.id == model.id)
        {
            *existing = model;
        } else {
            provider.models.push(model);
        }
        provider.models = normalize_openai_compatible_models(std::mem::take(&mut provider.models));
        provider.updated_at_ms = now_ms();
        self.save_openai_compatible_providers(&providers)
    }

    pub fn remove_openai_compatible_model(
        &self,
        provider_id: &str,
        model_id: &str,
    ) -> Result<Vec<OpenAiCompatibleProviderRecord>> {
        let provider_id = provider_id_slug(provider_id);
        let model_id = model_id.trim();
        let mut providers = self.load_openai_compatible_providers()?;
        let Some(provider) = providers
            .iter_mut()
            .find(|provider| provider.id == provider_id)
        else {
            anyhow::bail!("provider not found");
        };
        provider.models.retain(|model| model.id != model_id);
        provider.updated_at_ms = now_ms();
        self.save_openai_compatible_providers(&providers)
    }

    pub fn save_sub_agent_settings(&self, settings: &SubAgentSettings) -> Result<SubAgentSettings> {
        let normalized = settings.clone().normalized();
        let conn = self.connection()?;
        conn.execute(
            "insert into app_settings (key, value_json, updated_at_ms)
             values (?1, ?2, ?3)
             on conflict(key) do update set
                value_json = excluded.value_json,
                updated_at_ms = excluded.updated_at_ms",
            params![
                SUB_AGENT_SETTINGS_KEY,
                serde_json::to_string(&normalized)?,
                now_ms(),
            ],
        )
        .context("unable to save sub-agent settings")?;
        let _ = self.persist_durable_backup();
        Ok(normalized)
    }

    pub fn rename_conversation(&self, workspace_id: &str, id: &str, title: &str) -> Result<()> {
        let conn = self.connection()?;
        conn.execute(
            "update conversations set title = ?3, title_initialized = 1, updated_at_ms = ?4 where workspace_id = ?1 and id = ?2",
            params![workspace_id, id, title.trim(), now_ms()],
        )
        .context("unable to rename conversation")?;
        Ok(())
    }

    pub fn delete_conversation(&self, workspace_id: &str, id: &str) -> Result<()> {
        let conn = self.connection()?;
        conn.execute(
            "delete from conversations where workspace_id = ?1 and id = ?2",
            params![workspace_id, id],
        )
        .context("unable to delete conversation")?;
        Ok(())
    }

    pub fn load_conversation_model_by_id(&self, id: &str) -> Result<Option<ModelRef>> {
        let conn = self.connection()?;
        conn.query_row(
            "select model_json from conversations where id = ?1",
            params![id],
            |row| {
                let model_json: String = row.get(0)?;
                serde_json::from_str::<ModelRef>(&model_json).map_err(|err| {
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        Box::new(err),
                    )
                })
            },
        )
        .optional()
        .context("unable to load conversation model")
    }

    fn migrate(&self) -> Result<()> {
        let conn = self.connection()?;
        let version: i64 = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap_or(0);

        if version >= 10 {
            return Ok(());
        }

        if version < 2 {
            conn.execute_batch(
                "
            create table if not exists conversations (
                id text primary key,
                workspace_id text not null,
                title text not null,
                title_initialized integer not null default 0,
                model_json text not null,
                mode_model_settings_json text,
                system_prompt text not null,
                todo_list_json text not null default '{\"active\":false,\"tasks\":[],\"nextId\":1}',
                plan_workflow_json text not null default '{\"status\":\"idle\"}',
                goal_workflow_json text not null default '{\"status\":\"idle\"}',
                created_at_ms integer not null,
                updated_at_ms integer not null
            );

            create table if not exists messages (
                conversation_id text not null,
                ordinal integer not null,
                message_json text not null,
                primary key (conversation_id, ordinal),
                foreign key (conversation_id) references conversations(id) on delete cascade
            );

            create index if not exists idx_conversations_workspace_updated
                on conversations(workspace_id, updated_at_ms desc);

            create table if not exists app_settings (
                key text primary key,
                value_json text not null,
                updated_at_ms integer not null
            );

            create table if not exists usage_records (
                id integer primary key autoincrement,
                workspace_id text not null,
                conversation_id text not null,
                provider text not null,
                model text not null,
                input_tokens integer not null default 0,
                output_tokens integer not null default 0,
                total_tokens integer not null default 0,
                reasoning_tokens integer not null default 0,
                cache_read_tokens integer not null default 0,
                cache_creation_tokens integer not null default 0,
                duration_ms integer,
                created_at_ms integer not null,
                foreign key (conversation_id) references conversations(id) on delete cascade
            );

            create index if not exists idx_usage_records_workspace_created
                on usage_records(workspace_id, created_at_ms);
            ",
            )
            .context("unable to migrate sqlite schema")?;
        }
        ensure_conversations_todo_column(&conn)?;
        ensure_conversations_plan_workflow_column(&conn)?;
        ensure_conversations_goal_workflow_column(&conn)?;
        ensure_conversations_mode_model_settings_column(&conn)?;
        ensure_conversations_title_initialized_column(&conn)?;
        ensure_app_settings_table(&conn)?;
        ensure_turn_checkpoints_table(&conn)?;
        ensure_usage_records_table(&conn)?;
        ensure_runs_tables(&conn)?;
        ensure_memory_tables(&conn)?;
        if version < 8 {
            conn.execute("delete from turn_checkpoints", [])
                .context("unable to clear legacy turn checkpoints")?;
        }
        conn.pragma_update(None, "user_version", 10)
            .context("unable to set sqlite schema version")?;
        Ok(())
    }

    // --------------- Run methods ---------------

    pub fn create_run(
        &self,
        workspace_id: &str,
        conversation_id: &str,
        mode: RunMode,
        source: RunSource,
        objective: &str,
        workspace_root: &str,
    ) -> Result<Run> {
        let id = Uuid::new_v4().to_string();
        let now = now_ms();
        let run = Run {
            id: id.clone(),
            workspace_id: workspace_id.to_string(),
            conversation_id: conversation_id.to_string(),
            playbook_id: None,
            trigger_id: None,
            parent_run_id: None,
            mode,
            status: RunStatus::Queued,
            source,
            objective: objective.to_string(),
            provider: None,
            model: None,
            started_at_ms: now,
            updated_at_ms: now,
            completed_at_ms: None,
            summary: None,
            error: None,
            workspace_root: workspace_root.to_string(),
            branch: None,
            commit_before: None,
            commit_after: None,
            files_changed: Vec::new(),
            commands_run: Vec::new(),
            token_usage_json: None,
            metadata_json: None,
        };
        let conn = self.connection()?;
        conn.execute(
            "insert into runs (id, workspace_id, conversation_id, playbook_id, trigger_id, parent_run_id, mode, status, source, objective, provider, model, started_at_ms, updated_at_ms, completed_at_ms, summary, error, workspace_root, branch, commit_before, commit_after, files_changed_json, commands_run_json, token_usage_json, metadata_json)
             values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25)",
            params![
                &run.id,
                &run.workspace_id,
                &run.conversation_id,
                &run.playbook_id,
                &run.trigger_id,
                &run.parent_run_id,
                serde_json::to_string(&run.mode)?,
                serde_json::to_string(&run.status)?,
                serde_json::to_string(&run.source)?,
                &run.objective,
                &run.provider,
                &run.model,
                run.started_at_ms,
                run.updated_at_ms,
                run.completed_at_ms,
                &run.summary,
                &run.error,
                &run.workspace_root,
                &run.branch,
                &run.commit_before,
                &run.commit_after,
                serde_json::to_string(&run.files_changed)?,
                serde_json::to_string(&run.commands_run)?,
                &run.token_usage_json,
                &run.metadata_json,
            ],
        )
        .context("unable to insert run")?;

        // Emit a run_created event
        self.add_run_event(
            &run.id,
            RunEventType::RunCreated,
            RunEventActor::System,
            Some("Run created"),
            None,
            false,
            None,
            None,
            None,
        )?;

        Ok(run)
    }

    pub fn update_run_status(
        &self,
        run_id: &str,
        status: RunStatus,
        summary: Option<&str>,
        error: Option<&str>,
    ) -> Result<()> {
        let now = now_ms();
        let conn = self.connection()?;
        let completed_at = match &status {
            RunStatus::Completed | RunStatus::Failed | RunStatus::Cancelled => Some(now),
            _ => None,
        };
        conn.execute(
            "update runs set status = ?1, updated_at_ms = ?2, completed_at_ms = coalesce(?3, completed_at_ms), summary = coalesce(?4, summary), error = coalesce(?5, error) where id = ?6",
            params![
                serde_json::to_string(&status)?,
                now,
                completed_at,
                summary,
                error,
                run_id,
            ],
        )
        .context("unable to update run status")?;

        let event_type = match status {
            RunStatus::Running => RunEventType::RunStarted,
            RunStatus::Completed => RunEventType::RunCompleted,
            RunStatus::Failed => RunEventType::RunFailed,
            RunStatus::Cancelled => RunEventType::RunCancelled,
            _ => return Ok(()),
        };
        let title = match &status {
            RunStatus::Completed => "Run completed",
            RunStatus::Failed => "Run failed",
            RunStatus::Cancelled => "Run cancelled",
            _ => "Status changed",
        };
        self.add_run_event(
            run_id,
            event_type,
            RunEventActor::System,
            Some(title),
            None,
            error.is_some(),
            None,
            None,
            None,
        )?;

        Ok(())
    }

    pub fn update_run_model(
        &self,
        run_id: &str,
        provider: Option<&str>,
        model: Option<&str>,
    ) -> Result<()> {
        let now = now_ms();
        let conn = self.connection()?;
        conn.execute(
            "update runs set provider = ?1, model = ?2, updated_at_ms = ?3 where id = ?4",
            params![provider, model, now, run_id],
        )
        .context("unable to update run model")?;
        Ok(())
    }

    pub fn add_run_file_changed(&self, run_id: &str, file_path: &str) -> Result<()> {
        let conn = self.connection()?;
        let files_json: String = conn
            .query_row(
                "select files_changed_json from runs where id = ?1",
                params![run_id],
                |row| row.get(0),
            )
            .optional()
            .context("unable to load run files")?
            .unwrap_or_else(|| "[]".to_string());
        let mut files: Vec<String> = serde_json::from_str(&files_json).unwrap_or_default();
        if !files.contains(&file_path.to_string()) {
            files.push(file_path.to_string());
            let now = now_ms();
            conn.execute(
                "update runs set files_changed_json = ?1, updated_at_ms = ?2 where id = ?3",
                params![serde_json::to_string(&files)?, now, run_id],
            )
            .context("unable to update run files changed")?;
        }
        Ok(())
    }

    pub fn add_run_command(&self, run_id: &str, command: &str) -> Result<()> {
        let conn = self.connection()?;
        let cmds_json: String = conn
            .query_row(
                "select commands_run_json from runs where id = ?1",
                params![run_id],
                |row| row.get(0),
            )
            .optional()
            .context("unable to load run commands")?
            .unwrap_or_else(|| "[]".to_string());
        let mut cmds: Vec<String> = serde_json::from_str(&cmds_json).unwrap_or_default();
        if !cmds.contains(&command.to_string()) {
            cmds.push(command.to_string());
            let now = now_ms();
            conn.execute(
                "update runs set commands_run_json = ?1, updated_at_ms = ?2 where id = ?3",
                params![serde_json::to_string(&cmds)?, now, run_id],
            )
            .context("unable to update run commands")?;
        }
        Ok(())
    }

    pub fn list_runs(
        &self,
        workspace_id: &str,
        status_filter: Option<&RunStatus>,
        limit: Option<i64>,
    ) -> Result<Vec<RunSummary>> {
        let conn = self.connection()?;
        let limit = limit.unwrap_or(200);
        let status_json = status_filter.map(|s| serde_json::to_string(s).unwrap_or_default());

        let mut stmt = if let Some(ref sj) = status_json {
            let mut stmt = conn.prepare(
                "select id, workspace_id, conversation_id, mode, status, source, objective, provider, model, started_at_ms, updated_at_ms, completed_at_ms, summary, error, files_changed_json, commands_run_json
                 from runs where workspace_id = ?1 and status = ?2 order by updated_at_ms desc limit ?3"
            )?;
            let rows = stmt.query_map(params![workspace_id, sj, limit], |row| {
                let mode_s: String = row.get(3)?;
                let status_s: String = row.get(4)?;
                let source_s: String = row.get(5)?;
                let files_json: String = row.get(14)?;
                let cmds_json: String = row.get(15)?;
                let files: Vec<String> = serde_json::from_str(&files_json).unwrap_or_default();
                let cmds: Vec<String> = serde_json::from_str(&cmds_json).unwrap_or_default();
                Ok(RunSummary {
                    id: row.get(0)?,
                    workspace_id: row.get(1)?,
                    conversation_id: row.get(2)?,
                    mode: serde_json::from_str(&mode_s).unwrap_or_default(),
                    status: serde_json::from_str(&status_s).unwrap_or_default(),
                    source: serde_json::from_str(&source_s).unwrap_or_default(),
                    objective: row.get(6)?,
                    provider: row.get(7)?,
                    model: row.get(8)?,
                    started_at_ms: row.get(9)?,
                    updated_at_ms: row.get(10)?,
                    completed_at_ms: row.get(11)?,
                    summary: row.get(12)?,
                    error: row.get(13)?,
                    files_changed_count: files.len(),
                    commands_run_count: cmds.len(),
                })
            })?.collect::<std::result::Result<Vec<_>, _>>()?;
            return Ok(rows);
        } else {
            conn.prepare(
                "select id, workspace_id, conversation_id, mode, status, source, objective, provider, model, started_at_ms, updated_at_ms, completed_at_ms, summary, error, files_changed_json, commands_run_json
                 from runs where workspace_id = ?1 order by updated_at_ms desc limit ?2"
            )?
        };
        let rows = stmt.query_map(params![workspace_id, limit], |row| {
            let mode_s: String = row.get(3)?;
            let status_s: String = row.get(4)?;
            let source_s: String = row.get(5)?;
            let files_json: String = row.get(14)?;
            let cmds_json: String = row.get(15)?;
            let files: Vec<String> = serde_json::from_str(&files_json).unwrap_or_default();
            let cmds: Vec<String> = serde_json::from_str(&cmds_json).unwrap_or_default();
            Ok(RunSummary {
                id: row.get(0)?,
                workspace_id: row.get(1)?,
                conversation_id: row.get(2)?,
                mode: serde_json::from_str(&mode_s).unwrap_or_default(),
                status: serde_json::from_str(&status_s).unwrap_or_default(),
                source: serde_json::from_str(&source_s).unwrap_or_default(),
                objective: row.get(6)?,
                provider: row.get(7)?,
                model: row.get(8)?,
                started_at_ms: row.get(9)?,
                updated_at_ms: row.get(10)?,
                completed_at_ms: row.get(11)?,
                summary: row.get(12)?,
                error: row.get(13)?,
                files_changed_count: files.len(),
                commands_run_count: cmds.len(),
            })
        })?.collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn get_run(&self, run_id: &str) -> Result<Option<Run>> {
        let conn = self.connection()?;
        conn.query_row(
            "select id, workspace_id, conversation_id, playbook_id, trigger_id, parent_run_id, mode, status, source, objective, provider, model, started_at_ms, updated_at_ms, completed_at_ms, summary, error, workspace_root, branch, commit_before, commit_after, files_changed_json, commands_run_json, token_usage_json, metadata_json
             from runs where id = ?1",
            params![run_id],
            |row| {
                let mode_s: String = row.get(6)?;
                let status_s: String = row.get(7)?;
                let source_s: String = row.get(8)?;
                let files_json: String = row.get(21)?;
                let cmds_json: String = row.get(22)?;
                Ok(Run {
                    id: row.get(0)?,
                    workspace_id: row.get(1)?,
                    conversation_id: row.get(2)?,
                    playbook_id: row.get(3)?,
                    trigger_id: row.get(4)?,
                    parent_run_id: row.get(5)?,
                    mode: serde_json::from_str(&mode_s).unwrap_or_default(),
                    status: serde_json::from_str(&status_s).unwrap_or_default(),
                    source: serde_json::from_str(&source_s).unwrap_or_default(),
                    objective: row.get(9)?,
                    provider: row.get(10)?,
                    model: row.get(11)?,
                    started_at_ms: row.get(12)?,
                    updated_at_ms: row.get(13)?,
                    completed_at_ms: row.get(14)?,
                    summary: row.get(15)?,
                    error: row.get(16)?,
                    workspace_root: row.get(17)?,
                    branch: row.get(18)?,
                    commit_before: row.get(19)?,
                    commit_after: row.get(20)?,
                    files_changed: serde_json::from_str(&files_json).unwrap_or_default(),
                    commands_run: serde_json::from_str(&cmds_json).unwrap_or_default(),
                    token_usage_json: row.get(23)?,
                    metadata_json: row.get(24)?,
                })
            },
        )
        .optional()
        .context("unable to load run")
    }

    pub fn get_run_by_conversation(&self, conversation_id: &str) -> Result<Option<Run>> {
        let conn = self.connection()?;
        conn.query_row(
            "select id, workspace_id, conversation_id, playbook_id, trigger_id, parent_run_id, mode, status, source, objective, provider, model, started_at_ms, updated_at_ms, completed_at_ms, summary, error, workspace_root, branch, commit_before, commit_after, files_changed_json, commands_run_json, token_usage_json, metadata_json
             from runs where conversation_id = ?1 order by started_at_ms desc limit 1",
            params![conversation_id],
            |row| {
                let mode_s: String = row.get(6)?;
                let status_s: String = row.get(7)?;
                let source_s: String = row.get(8)?;
                let files_json: String = row.get(21)?;
                let cmds_json: String = row.get(22)?;
                Ok(Run {
                    id: row.get(0)?,
                    workspace_id: row.get(1)?,
                    conversation_id: row.get(2)?,
                    playbook_id: row.get(3)?,
                    trigger_id: row.get(4)?,
                    parent_run_id: row.get(5)?,
                    mode: serde_json::from_str(&mode_s).unwrap_or_default(),
                    status: serde_json::from_str(&status_s).unwrap_or_default(),
                    source: serde_json::from_str(&source_s).unwrap_or_default(),
                    objective: row.get(9)?,
                    provider: row.get(10)?,
                    model: row.get(11)?,
                    started_at_ms: row.get(12)?,
                    updated_at_ms: row.get(13)?,
                    completed_at_ms: row.get(14)?,
                    summary: row.get(15)?,
                    error: row.get(16)?,
                    workspace_root: row.get(17)?,
                    branch: row.get(18)?,
                    commit_before: row.get(19)?,
                    commit_after: row.get(20)?,
                    files_changed: serde_json::from_str(&files_json).unwrap_or_default(),
                    commands_run: serde_json::from_str(&cmds_json).unwrap_or_default(),
                    token_usage_json: row.get(23)?,
                    metadata_json: row.get(24)?,
                })
            },
        )
        .optional()
        .context("unable to load run by conversation")
    }

    pub fn add_run_event(
        &self,
        run_id: &str,
        event_type: RunEventType,
        actor: RunEventActor,
        title: Option<&str>,
        payload_json: Option<&str>,
        is_error: bool,
        tool_call_id: Option<&str>,
        file_path: Option<&str>,
        command: Option<&str>,
    ) -> Result<RunEvent> {
        let conn = self.connection()?;
        // Get the next sequence number
        let max_seq: i64 = conn
            .query_row(
                "select coalesce(max(sequence), 0) from run_events where run_id = ?1",
                params![run_id],
                |row| row.get(0),
            )
            .unwrap_or(0);

        let id = Uuid::new_v4().to_string();
        let now = now_ms();
        let sequence = max_seq + 1;

        let event = RunEvent {
            id: id.clone(),
            run_id: run_id.to_string(),
            sequence,
            timestamp_ms: now,
            event_type,
            actor,
            title: title.map(|t| t.to_string()),
            payload_json: payload_json.map(|p| p.to_string()),
            is_error,
            tool_call_id: tool_call_id.map(|t| t.to_string()),
            file_path: file_path.map(|f| f.to_string()),
            command: command.map(|c| c.to_string()),
        };

        conn.execute(
            "insert into run_events (id, run_id, sequence, timestamp_ms, event_type, actor, title, payload_json, is_error, tool_call_id, file_path, command)
             values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                &event.id,
                &event.run_id,
                event.sequence,
                event.timestamp_ms,
                serde_json::to_string(&event.event_type)?,
                serde_json::to_string(&event.actor)?,
                &event.title,
                &event.payload_json,
                event.is_error as i32,
                &event.tool_call_id,
                &event.file_path,
                &event.command,
            ],
        )
        .context("unable to insert run event")?;

        // Touch the run's updated_at
        conn.execute(
            "update runs set updated_at_ms = ?1 where id = ?2",
            params![now, run_id],
        )
        .context("unable to touch run timestamp")?;

        Ok(event)
    }

    pub fn list_run_events(&self, run_id: &str, limit: Option<i64>) -> Result<Vec<RunEvent>> {
        let conn = self.connection()?;
        let limit = limit.unwrap_or(500);
        let mut stmt = conn.prepare(
            "select id, run_id, sequence, timestamp_ms, event_type, actor, title, payload_json, is_error, tool_call_id, file_path, command
             from run_events where run_id = ?1 order by sequence asc limit ?2"
        )?;
        let rows = stmt.query_map(params![run_id, limit], |row| {
            let et_s: String = row.get(4)?;
            let actor_s: String = row.get(5)?;
            Ok(RunEvent {
                id: row.get(0)?,
                run_id: row.get(1)?,
                sequence: row.get(2)?,
                timestamp_ms: row.get(3)?,
                event_type: serde_json::from_str(&et_s).unwrap_or(RunEventType::Message),
                actor: serde_json::from_str(&actor_s).unwrap_or_default(),
                title: row.get(6)?,
                payload_json: row.get(7)?,
                is_error: row.get::<_, i32>(8)? != 0,
                tool_call_id: row.get(9)?,
                file_path: row.get(10)?,
                command: row.get(11)?,
            })
        })?.collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    // --------------- Memory methods ---------------

    pub fn create_memory_entry(
        &self,
        workspace_id: &str,
        category: &str,
        content: &str,
        source_run_id: Option<&str>,
        status: &str,
    ) -> Result<MemoryEntry> {
        let id = Uuid::new_v4().to_string();
        let now = now_ms();
        let entry = MemoryEntry {
            id: id.clone(),
            workspace_id: workspace_id.to_string(),
            category: category.to_string(),
            content: content.to_string(),
            source_run_id: source_run_id.map(|s| s.to_string()),
            status: status.to_string(),
            created_at_ms: now,
            updated_at_ms: now,
            last_used_at_ms: None,
        };
        let conn = self.connection()?;
        conn.execute(
            "insert into memory_entries (id, workspace_id, category, content, source_run_id, status, created_at_ms, updated_at_ms, last_used_at_ms)
             values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                &entry.id,
                &entry.workspace_id,
                &entry.category,
                &entry.content,
                &entry.source_run_id,
                &entry.status,
                entry.created_at_ms,
                entry.updated_at_ms,
                entry.last_used_at_ms,
            ],
        )
        .context("unable to insert memory entry")?;
        let _ = self.persist_durable_backup();
        Ok(entry)
    }

    pub fn list_memory_entries(
        &self,
        workspace_id: &str,
        status_filter: Option<&str>,
        category_filter: Option<&str>,
    ) -> Result<Vec<MemoryEntry>> {
        let conn = self.connection()?;
        let mut sql = String::from(
            "select id, workspace_id, category, content, source_run_id, status, created_at_ms, updated_at_ms, last_used_at_ms
             from memory_entries where workspace_id = ?1"
        );
        let mut param_idx = 2;
        if status_filter.is_some() {
            sql.push_str(&format!(" and status = ?{}", param_idx));
            param_idx += 1;
        }
        if category_filter.is_some() {
            sql.push_str(&format!(" and category = ?{}", param_idx));
        }
        sql.push_str(" order by updated_at_ms desc");

        let mut stmt = conn.prepare(&sql)?;
        let entries = if let Some(sf) = status_filter {
            if let Some(cf) = category_filter {
                stmt.query_map(params![workspace_id, sf, cf], |row| {
                    Ok(MemoryEntry {
                        id: row.get(0)?,
                        workspace_id: row.get(1)?,
                        category: row.get(2)?,
                        content: row.get(3)?,
                        source_run_id: row.get(4)?,
                        status: row.get(5)?,
                        created_at_ms: row.get(6)?,
                        updated_at_ms: row.get(7)?,
                        last_used_at_ms: row.get(8)?,
                    })
                })?.collect::<std::result::Result<Vec<_>, _>>()?
            } else {
                stmt.query_map(params![workspace_id, sf], |row| {
                    Ok(MemoryEntry {
                        id: row.get(0)?,
                        workspace_id: row.get(1)?,
                        category: row.get(2)?,
                        content: row.get(3)?,
                        source_run_id: row.get(4)?,
                        status: row.get(5)?,
                        created_at_ms: row.get(6)?,
                        updated_at_ms: row.get(7)?,
                        last_used_at_ms: row.get(8)?,
                    })
                })?.collect::<std::result::Result<Vec<_>, _>>()?
            }
        } else if let Some(cf) = category_filter {
            stmt.query_map(params![workspace_id, cf], |row| {
                Ok(MemoryEntry {
                    id: row.get(0)?,
                    workspace_id: row.get(1)?,
                    category: row.get(2)?,
                    content: row.get(3)?,
                    source_run_id: row.get(4)?,
                    status: row.get(5)?,
                    created_at_ms: row.get(6)?,
                    updated_at_ms: row.get(7)?,
                    last_used_at_ms: row.get(8)?,
                })
            })?.collect::<std::result::Result<Vec<_>, _>>()?
        } else {
            stmt.query_map(params![workspace_id], |row| {
                Ok(MemoryEntry {
                    id: row.get(0)?,
                    workspace_id: row.get(1)?,
                    category: row.get(2)?,
                    content: row.get(3)?,
                    source_run_id: row.get(4)?,
                    status: row.get(5)?,
                    created_at_ms: row.get(6)?,
                    updated_at_ms: row.get(7)?,
                    last_used_at_ms: row.get(8)?,
                })
            })?.collect::<std::result::Result<Vec<_>, _>>()?
        };
        Ok(entries)
    }

    pub fn update_memory_entry(
        &self,
        id: &str,
        content: Option<&str>,
        status: Option<&str>,
        category: Option<&str>,
    ) -> Result<bool> {
        let now = now_ms();
        let conn = self.connection()?;
        let mut updates: Vec<String> = vec!["updated_at_ms = ?1".to_string()];
        let mut param_idx = 2;
        if content.is_some() {
            updates.push(format!("content = ?{}", param_idx));
            param_idx += 1;
        }
        if status.is_some() {
            updates.push(format!("status = ?{}", param_idx));
            param_idx += 1;
        }
        if category.is_some() {
            updates.push(format!("category = ?{}", param_idx));
        }

        // Build params dynamically
        let mut param_values: Vec<Box<dyn rusqlite::types::ToSql>> = vec![Box::new(now)];
        if let Some(c) = content {
            param_values.push(Box::new(c.to_string()));
        }
        if let Some(s) = status {
            param_values.push(Box::new(s.to_string()));
        }
        if let Some(cat) = category {
            param_values.push(Box::new(cat.to_string()));
        }
        param_values.push(Box::new(id.to_string()));

        let sql = format!(
            "update memory_entries set {} where id = ?{}",
            updates.join(", "),
            param_idx
        );

        let params_refs: Vec<&dyn rusqlite::types::ToSql> = param_values.iter().map(|p| p.as_ref()).collect();
        let changed = conn.execute(&sql, params_refs.as_slice())
            .context("unable to update memory entry")?;
        if changed > 0 {
            let _ = self.persist_durable_backup();
        }
        Ok(changed > 0)
    }

    pub fn delete_memory_entry(&self, id: &str) -> Result<bool> {
        let conn = self.connection()?;
        let changed = conn.execute("delete from memory_entries where id = ?1", params![id])
            .context("unable to delete memory entry")?;
        if changed > 0 {
            let _ = self.persist_durable_backup();
        }
        Ok(changed > 0)
    }

    /// Propose a memory entry for a significant discovery.
    /// Only creates proposals for important findings, not routine operations.
    pub fn maybe_propose_significant_memory(
        &self,
        workspace_id: &str,
        category: &str,
        content: &str,
        source_run_id: Option<&str>,
    ) -> Result<Option<MemoryEntry>> {
        // Check if we already have a similar entry
        let conn = self.connection()?;
        let count: i64 = conn
            .query_row(
                "select count(*) from memory_entries
                 where workspace_id = ?1
                   and category = ?2
                   and status in ('approved', 'proposed')
                   and content like ?3",
                params![workspace_id, category, format!("%{}%", &content[..content.len().min(50)])],
                |row| row.get(0),
            )
            .unwrap_or(0);

        if count > 0 {
            return Ok(None);
        }

        // Limit proposals per category to avoid spam
        let total: i64 = conn
            .query_row(
                "select count(*) from memory_entries
                 where workspace_id = ?1
                   and category = ?2
                   and status = 'proposed'",
                params![workspace_id, category],
                |row| row.get(0),
            )
            .unwrap_or(0);

        if total >= 5 {
            return Ok(None);
        }

        let entry = self.create_memory_entry(
            workspace_id,
            category,
            content,
            source_run_id,
            "proposed",
        )?;
        Ok(Some(entry))
    }

    fn connection(&self) -> Result<Connection> {
        let conn = Connection::open(&self.path).context("unable to open sqlite database")?;
        conn.execute_batch("pragma foreign_keys = on;")
            .context("unable to enable foreign keys")?;
        Ok(conn)
    }
}

fn ensure_usage_records_table(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        create table if not exists usage_records (
            id integer primary key autoincrement,
            workspace_id text not null,
            conversation_id text not null,
            provider text not null,
            model text not null,
            input_tokens integer not null default 0,
            output_tokens integer not null default 0,
            total_tokens integer not null default 0,
            reasoning_tokens integer not null default 0,
            cache_read_tokens integer not null default 0,
            cache_creation_tokens integer not null default 0,
            duration_ms integer,
            created_at_ms integer not null,
            foreign key (conversation_id) references conversations(id) on delete cascade
        );

        create index if not exists idx_usage_records_workspace_created
            on usage_records(workspace_id, created_at_ms);
        "#,
    )
    .context("unable to create usage records table")?;
    Ok(())
}

fn ensure_conversations_todo_column(conn: &Connection) -> Result<()> {
    if conversation_has_column(conn, "todo_list_json")? {
        return Ok(());
    }
    conn.execute_batch(
        r#"
        alter table conversations
            add column todo_list_json text not null
            default '{"active":false,"tasks":[],"nextId":1}';
        "#,
    )
    .context("unable to add todo list state column")?;
    Ok(())
}

fn ensure_conversations_plan_workflow_column(conn: &Connection) -> Result<()> {
    if conversation_has_column(conn, "plan_workflow_json")? {
        return Ok(());
    }
    conn.execute_batch(
        r#"
        alter table conversations
            add column plan_workflow_json text not null
            default '{"status":"idle"}';
        "#,
    )
    .context("unable to add plan workflow state column")?;
    Ok(())
}

fn ensure_conversations_goal_workflow_column(conn: &Connection) -> Result<()> {
    if conversation_has_column(conn, "goal_workflow_json")? {
        return Ok(());
    }
    conn.execute_batch(
        r#"
        alter table conversations
            add column goal_workflow_json text not null
            default '{"status":"idle"}';
        "#,
    )
    .context("unable to add goal workflow state column")?;
    Ok(())
}

fn ensure_conversations_mode_model_settings_column(conn: &Connection) -> Result<()> {
    if conversation_has_column(conn, "mode_model_settings_json")? {
        return Ok(());
    }
    conn.execute_batch(
        r#"
        alter table conversations
            add column mode_model_settings_json text;
        "#,
    )
    .context("unable to add mode model settings column")?;
    Ok(())
}

fn ensure_conversations_title_initialized_column(conn: &Connection) -> Result<()> {
    if conversation_has_column(conn, "title_initialized")? {
        return Ok(());
    }
    conn.execute_batch(
        r#"
        alter table conversations
            add column title_initialized integer not null default 1;
        update conversations
            set title_initialized = case
                when trim(title) = 'New conversation' then 0
                else 1
            end;
        "#,
    )
    .context("unable to add conversation title initialization column")?;
    Ok(())
}

// --------------- Runs ---------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunMode {
    Act,
    Plan,
    Goal,
    Team,
    Swarm,
}

impl Default for RunMode {
    fn default() -> Self {
        Self::Act
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    Queued,
    Running,
    Waiting,
    Failed,
    Cancelled,
    Completed,
}

impl Default for RunStatus {
    fn default() -> Self {
        Self::Queued
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunSource {
    User,
    Playbook,
    Trigger,
    Api,
}

impl Default for RunSource {
    fn default() -> Self {
        Self::User
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Run {
    pub id: String,
    pub workspace_id: String,
    pub conversation_id: String,
    pub playbook_id: Option<String>,
    pub trigger_id: Option<String>,
    pub parent_run_id: Option<String>,
    pub mode: RunMode,
    pub status: RunStatus,
    pub source: RunSource,
    pub objective: String,
    pub provider: Option<String>,
    pub model: Option<String>,
    pub started_at_ms: i64,
    pub updated_at_ms: i64,
    pub completed_at_ms: Option<i64>,
    pub summary: Option<String>,
    pub error: Option<String>,
    pub workspace_root: String,
    pub branch: Option<String>,
    pub commit_before: Option<String>,
    pub commit_after: Option<String>,
    pub files_changed: Vec<String>,
    pub commands_run: Vec<String>,
    pub token_usage_json: Option<String>,
    pub metadata_json: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunSummary {
    pub id: String,
    pub workspace_id: String,
    pub conversation_id: String,
    pub mode: RunMode,
    pub status: RunStatus,
    pub source: RunSource,
    pub objective: String,
    pub provider: Option<String>,
    pub model: Option<String>,
    pub started_at_ms: i64,
    pub updated_at_ms: i64,
    pub completed_at_ms: Option<i64>,
    pub summary: Option<String>,
    pub error: Option<String>,
    pub files_changed_count: usize,
    pub commands_run_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunEventType {
    RunCreated,
    RunStarted,
    Message,
    ToolStarted,
    ToolFinished,
    FileChanged,
    CommandStarted,
    CommandFinished,
    PlanUpdated,
    TaskCreated,
    TaskUpdated,
    RunFailed,
    RunCancelled,
    RunCompleted,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunEventActor {
    User,
    Agent,
    SubAgent,
    Team,
    System,
    Trigger,
}

impl Default for RunEventActor {
    fn default() -> Self {
        Self::System
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunEvent {
    pub id: String,
    pub run_id: String,
    pub sequence: i64,
    pub timestamp_ms: i64,
    pub event_type: RunEventType,
    pub actor: RunEventActor,
    pub title: Option<String>,
    pub payload_json: Option<String>,
    pub is_error: bool,
    pub tool_call_id: Option<String>,
    pub file_path: Option<String>,
    pub command: Option<String>,
}

// --------------- Memory ---------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryEntry {
    pub id: String,
    pub workspace_id: String,
    pub category: String,
    pub content: String,
    pub source_run_id: Option<String>,
    pub status: String,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
    pub last_used_at_ms: Option<i64>,
}

fn ensure_runs_tables(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        create table if not exists runs (
            id text primary key,
            workspace_id text not null,
            conversation_id text not null,
            playbook_id text,
            trigger_id text,
            parent_run_id text,
            mode text not null default 'act',
            status text not null default 'queued',
            source text not null default 'user',
            objective text not null default '',
            provider text,
            model text,
            started_at_ms integer not null,
            updated_at_ms integer not null,
            completed_at_ms integer,
            summary text,
            error text,
            workspace_root text not null default '',
            branch text,
            commit_before text,
            commit_after text,
            files_changed_json text not null default '[]',
            commands_run_json text not null default '[]',
            token_usage_json text,
            metadata_json text
        );

        create index if not exists idx_runs_workspace_updated
            on runs(workspace_id, updated_at_ms desc);
        create index if not exists idx_runs_conversation
            on runs(conversation_id);
        create index if not exists idx_runs_status
            on runs(workspace_id, status);

        create table if not exists run_events (
            id text primary key,
            run_id text not null,
            sequence integer not null,
            timestamp_ms integer not null,
            event_type text not null,
            actor text not null default 'system',
            title text,
            payload_json text,
            is_error integer not null default 0,
            tool_call_id text,
            file_path text,
            command text,
            foreign key (run_id) references runs(id) on delete cascade
        );

        create index if not exists idx_run_events_run
            on run_events(run_id, sequence);
        "#,
    )
    .context("unable to create runs tables")?;
    Ok(())
}

fn ensure_memory_tables(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        create table if not exists memory_entries (
            id text primary key,
            workspace_id text not null,
            category text not null default 'conventions',
            content text not null default '',
            source_run_id text,
            status text not null default 'approved',
            created_at_ms integer not null,
            updated_at_ms integer not null,
            last_used_at_ms integer
        );

        create index if not exists idx_memory_workspace
            on memory_entries(workspace_id, status);
        create index if not exists idx_memory_category
            on memory_entries(workspace_id, category);
        "#,
    )
    .context("unable to create memory tables")?;
    Ok(())
}

fn ensure_app_settings_table(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        create table if not exists app_settings (
            key text primary key,
            value_json text not null,
            updated_at_ms integer not null
        );
        "#,
    )
    .context("unable to create app settings table")?;
    Ok(())
}

fn ensure_turn_checkpoints_table(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        create table if not exists turn_checkpoints (
            conversation_id text not null,
            history_index integer not null,
            checkpoint_json text not null,
            primary key (conversation_id, history_index),
            foreign key (conversation_id) references conversations(id) on delete cascade
        );
        "#,
    )
    .context("unable to create turn checkpoint table")?;
    Ok(())
}

fn default_enabled() -> bool {
    true
}

fn is_false(value: &bool) -> bool {
    !*value
}

fn default_tool_enabled(name: &str) -> bool {
    !matches!(name, tool_names::CREATE_IMAGE | tool_names::WEB_SEARCH)
}

fn normalize_openrouter_models(models: Vec<OpenRouterModelRecord>) -> Vec<OpenRouterModelRecord> {
    let mut seen = HashSet::new();
    models
        .into_iter()
        .filter_map(OpenRouterModelRecord::normalized)
        .filter(|model| seen.insert(model.id.clone()))
        .collect()
}

fn normalize_openai_compatible_providers(
    providers: Vec<OpenAiCompatibleProviderRecord>,
) -> Vec<OpenAiCompatibleProviderRecord> {
    let mut seen = HashSet::new();
    providers
        .into_iter()
        .filter_map(OpenAiCompatibleProviderRecord::normalized)
        .filter(|provider| seen.insert(provider.id.clone()))
        .collect()
}

fn normalize_openai_compatible_models(
    models: Vec<OpenAiCompatibleModelRecord>,
) -> Vec<OpenAiCompatibleModelRecord> {
    let mut seen = HashSet::new();
    models
        .into_iter()
        .filter_map(OpenAiCompatibleModelRecord::normalized)
        .filter(|model| seen.insert(model.id.clone()))
        .collect()
}

fn provider_id_slug(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn default_context_window() -> u32 {
    128_000
}

fn default_max_output_tokens() -> u32 {
    16_384
}

fn key_preview(api_key: &str) -> Option<String> {
    let api_key = api_key.trim();
    if api_key.is_empty() {
        return None;
    }
    let chars = api_key.chars().collect::<Vec<_>>();
    if chars.len() <= 12 {
        return Some("••••".to_string());
    }
    let prefix = chars.iter().take(7).collect::<String>();
    let suffix = chars
        .iter()
        .rev()
        .take(4)
        .copied()
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<String>();
    Some(format!("{prefix}…{suffix}"))
}

fn load_mode_model_settings_from_conn(
    conn: &Connection,
    default_model: &ModelRef,
) -> Result<ModeModelSettings> {
    let stored = conn
        .query_row(
            "select value_json from app_settings where key = ?1",
            params![MODE_MODEL_SETTINGS_KEY],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .context("unable to read mode model settings")?;

    if let Some(json) = stored {
        if let Ok(settings) = serde_json::from_str::<ModeModelSettings>(&json) {
            return Ok(settings);
        }
    }

    let latest_conversation_settings = conn
        .query_row(
            "select mode_model_settings_json from conversations
             where mode_model_settings_json is not null
             order by updated_at_ms desc
             limit 1",
            [],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .context("unable to read latest conversation model settings")?;

    if let Some(json) = latest_conversation_settings {
        if let Ok(settings) = serde_json::from_str::<ModeModelSettings>(&json) {
            return Ok(settings);
        }
    }

    Ok(ModeModelSettings::new(default_model))
}

fn conversation_has_column(conn: &Connection, name: &str) -> Result<bool> {
    let mut statement = conn
        .prepare("pragma table_info(conversations)")
        .context("unable to inspect conversations table")?;
    let rows = statement
        .query_map([], |row| row.get::<_, String>(1))
        .context("unable to read conversations columns")?;

    for row in rows {
        if row.context("bad conversations column row")? == name {
            return Ok(true);
        }
    }
    Ok(false)
}

struct ConversationTitleState {
    title: String,
    initialized: bool,
}

fn load_conversation_title_state(
    conn: &Connection,
    workspace_id: &str,
    id: &str,
) -> Result<Option<ConversationTitleState>> {
    conn.query_row(
        "select title, title_initialized from conversations where workspace_id = ?1 and id = ?2",
        params![workspace_id, id],
        |row| {
            let initialized: i64 = row.get(1)?;
            Ok(ConversationTitleState {
                title: row.get(0)?,
                initialized: initialized != 0,
            })
        },
    )
    .optional()
    .context("unable to load conversation title state")
}

fn resolve_title_for_save(
    current_state: Option<&ConversationTitleState>,
    incoming_title: &str,
    history: &[ChatMessage],
) -> ConversationTitleState {
    if let Some(state) = current_state {
        if state.initialized && state.title.trim() != DEFAULT_CONVERSATION_TITLE {
            return ConversationTitleState {
                title: state.title.clone(),
                initialized: true,
            };
        }
    }

    let fallback_title = current_state
        .map(|state| state.title.as_str())
        .unwrap_or(incoming_title);
    match title_from_history(history) {
        Some(title) => ConversationTitleState {
            title,
            initialized: true,
        },
        None => ConversationTitleState {
            title: fallback_title.to_string(),
            initialized: false,
        },
    }
}

fn title_from_history(history: &[ChatMessage]) -> Option<String> {
    history
        .iter()
        .filter(|message| matches!(message.role, Role::User))
        .find_map(|message| {
            message.parts.iter().find_map(|part| match part {
                Part::Text { text, meta }
                    if !title_hidden_text(meta) && !text.trim().is_empty() =>
                {
                    Some(text.trim().to_string())
                }
                _ => None,
            })
        })
        .map(|title| {
            if title.chars().count() <= 48 {
                title
            } else {
                let mut shortened = title.chars().take(45).collect::<String>();
                shortened.push_str("...");
                shortened
            }
        })
}

fn title_hidden_text(meta: &Option<Value>) -> bool {
    let Some(Value::Object(meta)) = meta else {
        return false;
    };
    meta.get("ui_only").and_then(Value::as_bool) == Some(true)
        || meta
            .get("compaction_retained_user")
            .and_then(Value::as_bool)
            == Some(true)
        || meta.get("compaction_summary").and_then(Value::as_bool) == Some(true)
        || meta.get("system_reminder").and_then(Value::as_bool) == Some(true)
        || meta.get("attachment_context").and_then(Value::as_bool) == Some(true)
        || meta.get("plan_control").and_then(Value::as_str).is_some()
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}

fn day_number_from_ymd(day: &str) -> Option<i64> {
    let mut parts = day.split('-');
    let year = parts.next()?.parse::<i64>().ok()?;
    let month = parts.next()?.parse::<i64>().ok()?;
    let day = parts.next()?.parse::<i64>().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    Some(days_from_civil(year, month, day))
}

fn today_number_utc() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| (duration.as_secs() / 86_400) as i64)
        .unwrap_or(0)
}

fn longest_day_streak(daily: &[UsageDailyBucket]) -> u32 {
    let mut longest = 0_u32;
    let mut current = 0_u32;
    let mut previous = None::<i64>;
    for day in daily
        .iter()
        .filter_map(|bucket| day_number_from_ymd(&bucket.day))
    {
        if previous.map(|prev| day == prev + 1).unwrap_or(false) {
            current += 1;
        } else {
            current = 1;
        }
        longest = longest.max(current);
        previous = Some(day);
    }
    longest
}

fn current_day_streak(active_days: &HashSet<String>) -> u32 {
    let active = active_days
        .iter()
        .filter_map(|day| day_number_from_ymd(day))
        .collect::<HashSet<_>>();
    let mut cursor = today_number_utc();
    let mut streak = 0_u32;
    loop {
        if !active.contains(&cursor) {
            break;
        }
        streak += 1;
        cursor -= 1;
    }
    streak
}

// Howard Hinnant's days-from-civil algorithm, returning Unix epoch day numbers.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = year - i64::from(month <= 2);
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let yoe = year - era * 400;
    let month_prime = month + if month > 2 { -3 } else { 9 };
    let doy = (153 * month_prime + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::fs;

    fn message(role: Role, text: &str, meta: Option<Value>) -> ChatMessage {
        ChatMessage {
            role,
            parts: vec![Part::Text {
                text: text.to_string(),
                meta,
            }],
        }
    }

    #[test]
    fn resolve_title_for_save_initializes_uninitialized_title_from_first_visible_user_text() {
        let history = vec![message(Role::User, "First request", None)];
        let current = ConversationTitleState {
            title: DEFAULT_CONVERSATION_TITLE.to_string(),
            initialized: false,
        };

        let resolved = resolve_title_for_save(Some(&current), DEFAULT_CONVERSATION_TITLE, &history);

        assert_eq!(resolved.title, "First request");
        assert!(resolved.initialized);
    }

    #[test]
    fn resolve_title_for_save_recovers_new_conversation_marked_initialized_by_migration_bug() {
        let history = vec![message(Role::User, "First request", None)];
        let current = ConversationTitleState {
            title: DEFAULT_CONVERSATION_TITLE.to_string(),
            initialized: true,
        };

        let resolved = resolve_title_for_save(Some(&current), DEFAULT_CONVERSATION_TITLE, &history);

        assert_eq!(resolved.title, "First request");
        assert!(resolved.initialized);
    }

    #[test]
    fn resolve_title_for_save_preserves_initialized_title() {
        let history = vec![message(Role::User, "A later request", None)];
        let current = ConversationTitleState {
            title: "Original request".to_string(),
            initialized: true,
        };

        let resolved = resolve_title_for_save(Some(&current), "Stale incoming title", &history);

        assert_eq!(resolved.title, "Original request");
        assert!(resolved.initialized);
    }

    #[test]
    fn resolve_title_for_save_preserves_initialized_title_after_compaction() {
        let history = vec![
            message(
                Role::User,
                "Retained compacted request",
                Some(json!({ "compaction_retained_user": true })),
            ),
            message(
                Role::User,
                "Compaction summary",
                Some(json!({ "compaction_summary": true })),
            ),
            message(Role::User, "New post-compaction request", None),
        ];
        let current = ConversationTitleState {
            title: "Original request".to_string(),
            initialized: true,
        };

        let resolved = resolve_title_for_save(Some(&current), "Original request", &history);

        assert_eq!(resolved.title, "Original request");
        assert!(resolved.initialized);
    }

    #[test]
    fn save_conversation_initializes_title_from_first_user_message_and_preserves_it() -> Result<()>
    {
        let path = std::env::temp_dir().join(format!(
            "daedalus-store-title-test-{}.sqlite3",
            Uuid::new_v4()
        ));
        let store = AppStore { path: path.clone() };
        let result = (|| -> Result<()> {
            store.migrate()?;
            let model = ModelRef::new("test", "model");
            let mut conversation = store.create_conversation("workspace", &model, "system")?;
            conversation
                .history
                .push(message(Role::User, "First request", None));

            store.save_conversation(&conversation)?;
            let loaded = store
                .load_conversation("workspace", &conversation.id)?
                .expect("conversation should exist");
            assert_eq!(loaded.title, "First request");
            assert_eq!(
                store.list_conversations("workspace")?[0].title,
                "First request"
            );

            let mut compacted = loaded;
            compacted.history = vec![
                message(
                    Role::User,
                    "Retained compacted request",
                    Some(json!({ "compaction_retained_user": true })),
                ),
                message(
                    Role::User,
                    "Compaction summary",
                    Some(json!({ "compaction_summary": true })),
                ),
                message(Role::User, "New post-compaction request", None),
            ];
            store.save_conversation(&compacted)?;
            let reloaded = store
                .load_conversation("workspace", &conversation.id)?
                .expect("conversation should exist");
            assert_eq!(reloaded.title, "First request");
            Ok(())
        })();
        let _ = fs::remove_file(path);
        result
    }

    #[test]
    fn title_from_history_uses_first_visible_user_text() {
        let history = vec![
            message(Role::Assistant, "Assistant text", None),
            message(
                Role::User,
                "Hidden system reminder",
                Some(json!({ "system_reminder": true })),
            ),
            message(Role::User, "Real user request", None),
        ];

        assert_eq!(
            title_from_history(&history).as_deref(),
            Some("Real user request")
        );
    }

    #[test]
    fn title_from_history_ignores_assistant_when_no_visible_user_text() {
        let history = vec![
            message(
                Role::User,
                "Implement completely this plan",
                Some(json!({ "system_reminder": true })),
            ),
            message(Role::Assistant, "I'll start implementing the plan.", None),
        ];

        assert_eq!(title_from_history(&history), None);
    }

    fn descriptor(name: &str, description: &str) -> ToolDescriptor {
        ToolDescriptor {
            name: name.to_string(),
            description: description.to_string(),
            input_schema: json!({ "type": "object" }),
        }
    }

    #[test]
    fn tool_settings_ignore_legacy_saved_descriptions_without_user_override() {
        let settings = ToolSettings {
            tools: vec![ToolConfig {
                name: "edit_file".to_string(),
                description: "old default from database".to_string(),
                enabled: true,
                description_override: false,
                default_description: String::new(),
            }],
            ..ToolSettings::default()
        }
        .normalized();

        let tools =
            settings.apply_to_descriptors(vec![descriptor("edit_file", "new code default")]);

        assert_eq!(tools[0].description, "new code default");
    }

    #[test]
    fn tool_settings_persist_only_descriptions_that_differ_from_catalog_default() {
        let settings = ToolSettings {
            tools: vec![
                ToolConfig {
                    name: "read".to_string(),
                    description: "read default".to_string(),
                    enabled: true,
                    description_override: false,
                    default_description: "read default".to_string(),
                },
                ToolConfig {
                    name: "edit_file".to_string(),
                    description: "custom edit instructions".to_string(),
                    enabled: true,
                    description_override: false,
                    default_description: "edit default".to_string(),
                },
            ],
            ..ToolSettings::default()
        }
        .normalized_for_catalog(&[
            descriptor("read", "read default"),
            descriptor("edit_file", "edit default"),
        ]);

        assert_eq!(settings.tools[0].description, "");
        assert!(!settings.tools[0].description_override);
        assert_eq!(settings.tools[1].description, "custom edit instructions");
        assert!(settings.tools[1].description_override);
    }

    #[test]
    fn tool_settings_apply_user_description_override() {
        let settings = ToolSettings {
            tools: vec![ToolConfig {
                name: "edit_file".to_string(),
                description: "custom edit instructions".to_string(),
                enabled: true,
                description_override: true,
                default_description: String::new(),
            }],
            ..ToolSettings::default()
        }
        .normalized();

        let tools =
            settings.apply_to_descriptors(vec![descriptor("edit_file", "new code default")]);

        assert_eq!(tools[0].description, "custom edit instructions");
    }

    #[test]
    fn run_lifecycle_records_status_and_events() -> Result<()> {
        let path = std::env::temp_dir().join(format!(
            "daedalus-store-run-test-{}.sqlite3",
            Uuid::new_v4()
        ));
        let store = AppStore { path: path.clone() };
        let result = (|| -> Result<()> {
            store.migrate()?;

            // Create a run the way run_playbook does, then drive it through the
            // Running -> Completed lifecycle and assert the timeline events.
            let run = store.create_run(
                "workspace",
                "conversation-1",
                RunMode::Goal,
                RunSource::Playbook,
                "Fix failing tests",
                "/tmp/workspace",
            )?;
            assert!(matches!(run.status, RunStatus::Queued));

            store.update_run_model(&run.id, Some("anthropic"), Some("claude"))?;
            store.update_run_status(&run.id, RunStatus::Running, None, None)?;
            store.update_run_status(&run.id, RunStatus::Completed, Some("all green"), None)?;

            let loaded = store.get_run(&run.id)?.expect("run should exist");
            assert!(matches!(loaded.status, RunStatus::Completed));
            assert_eq!(loaded.summary.as_deref(), Some("all green"));
            assert_eq!(loaded.provider.as_deref(), Some("anthropic"));
            assert!(loaded.completed_at_ms.is_some());

            // The run shows up when filtering by its terminal status.
            let completed = store.list_runs("workspace", Some(&RunStatus::Completed), None)?;
            assert!(completed.iter().any(|r| r.id == run.id));

            // Status transitions emit timeline events (RunStarted + RunCompleted).
            let events = store.list_run_events(&run.id, None)?;
            assert!(
                events
                    .iter()
                    .any(|e| matches!(e.event_type, RunEventType::RunStarted)),
                "expected a RunStarted event"
            );
            assert!(
                events
                    .iter()
                    .any(|e| matches!(e.event_type, RunEventType::RunCompleted)),
                "expected a RunCompleted event"
            );
            Ok(())
        })();
        let _ = std::fs::remove_file(&path);
        result
    }
}
