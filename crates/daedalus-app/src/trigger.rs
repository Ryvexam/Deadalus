use std::{
    fs,
    path::Path,
    sync::Arc,
    time::Duration,
};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use tokio::sync::{Mutex, Notify};

const TRIGGERS_FILE: &str = ".daedalus/triggers.json";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum TriggerType {
    Schedule,
    Filesystem,
    Git,
    Github,
    Webhook,
    App,
}

impl Default for TriggerType {
    fn default() -> Self {
        Self::Schedule
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleConfig {
    /// Cron expression (e.g. "0 9 * * 1-5" for weekdays at 9am)
    pub cron: String,
    /// Timezone (e.g. "UTC", "America/New_York") — defaults to local
    #[serde(default)]
    pub timezone: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FilesystemEventType {
    Created,
    Modified,
    Deleted,
    Any,
}

impl Default for FilesystemEventType {
    fn default() -> Self {
        Self::Any
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilesystemConfig {
    /// Glob pattern for files to watch (e.g. "src/**/*.ts")
    pub pattern: String,
    /// Which event types to react to
    #[serde(default)]
    pub event_types: Vec<FilesystemEventType>,
    /// Debounce period in milliseconds
    #[serde(default = "default_debounce_ms")]
    pub debounce_ms: u64,
}

fn default_debounce_ms() -> u64 {
    5000
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "config")]
#[serde(rename_all = "snake_case")]
pub enum TriggerConfig {
    Schedule(ScheduleConfig),
    Filesystem(FilesystemConfig),
    /// Placeholder for future trigger types
    Git {},
    Github {},
    Webhook {},
    App {},
}

impl Default for TriggerConfig {
    fn default() -> Self {
        Self::Schedule(ScheduleConfig {
            cron: "0 9 * * 1-5".to_string(),
            timezone: String::new(),
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trigger {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub enabled: bool,
    pub trigger_type: TriggerType,
    pub playbook_slug: String,
    pub config: TriggerConfig,
    #[serde(default)]
    pub last_run_id: Option<String>,
    #[serde(default)]
    pub last_run_at_ms: Option<i64>,
    #[serde(default)]
    pub last_error: Option<String>,
    #[serde(default)]
    pub created_at_ms: i64,
    #[serde(default)]
    pub updated_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TriggersFile {
    #[serde(default)]
    pub triggers: Vec<Trigger>,
    #[serde(default)]
    pub all_paused: bool,
}

/// Load triggers from the workspace `.daedalus/triggers.json`.
pub fn load_triggers(workspace_root: &Path) -> Result<TriggersFile> {
    let path = workspace_root.join(TRIGGERS_FILE);
    if !path.exists() {
        return Ok(TriggersFile::default());
    }
    let content = fs::read_to_string(&path)
        .with_context(|| format!("unable to read triggers file: {}", path.display()))?;
    let triggers: TriggersFile = serde_json::from_str(&content)
        .with_context(|| format!("unable to parse triggers file: {}", path.display()))?;
    Ok(triggers)
}

/// Save triggers to the workspace.
pub fn save_triggers(workspace_root: &Path, triggers: &TriggersFile) -> Result<()> {
    let daedalus_dir = workspace_root.join(".daedalus");
    fs::create_dir_all(&daedalus_dir)
        .with_context(|| format!("unable to create .daedalus dir: {}", daedalus_dir.display()))?;

    let path = workspace_root.join(TRIGGERS_FILE);
    let json = serde_json::to_string_pretty(triggers)
        .context("unable to serialize triggers")?;
    fs::write(&path, json)
        .with_context(|| format!("unable to write triggers file: {}", path.display()))?;
    Ok(())
}

/// Add or update a trigger.
pub fn upsert_trigger(workspace_root: &Path, trigger: Trigger) -> Result<Trigger> {
    let mut tf = load_triggers(workspace_root)?;
    let now = now_ms();

    let trigger = if trigger.created_at_ms == 0 {
        Trigger {
            created_at_ms: now,
            updated_at_ms: now,
            ..trigger
        }
    } else {
        Trigger {
            updated_at_ms: now,
            ..trigger
        }
    };

    if let Some(existing) = tf.triggers.iter_mut().find(|t| t.id == trigger.id) {
        *existing = trigger.clone();
    } else {
        tf.triggers.push(trigger.clone());
    }

    save_triggers(workspace_root, &tf)?;
    Ok(trigger)
}

/// Delete a trigger by ID.
pub fn delete_trigger(workspace_root: &Path, trigger_id: &str) -> Result<bool> {
    let mut tf = load_triggers(workspace_root)?;
    let len_before = tf.triggers.len();
    tf.triggers.retain(|t| t.id != trigger_id);
    if tf.triggers.len() == len_before {
        return Ok(false);
    }
    save_triggers(workspace_root, &tf)?;
    Ok(true)
}

/// Set the enabled state of a trigger.
pub fn set_trigger_enabled(workspace_root: &Path, trigger_id: &str, enabled: bool) -> Result<bool> {
    let mut tf = load_triggers(workspace_root)?;
    if let Some(trigger) = tf.triggers.iter_mut().find(|t| t.id == trigger_id) {
        trigger.enabled = enabled;
        trigger.updated_at_ms = now_ms();
        save_triggers(workspace_root, &tf)?;
        return Ok(true);
    }
    Ok(false)
}

/// Pause or unpause all triggers.
pub fn set_all_paused(workspace_root: &Path, paused: bool) -> Result<()> {
    let mut tf = load_triggers(workspace_root)?;
    tf.all_paused = paused;
    save_triggers(workspace_root, &tf)?;
    Ok(())
}

/// Update trigger runtime state after a run.
pub fn update_trigger_run_state(
    workspace_root: &Path,
    trigger_id: &str,
    run_id: &str,
    error: Option<&str>,
) -> Result<()> {
    let mut tf = load_triggers(workspace_root)?;
    if let Some(trigger) = tf.triggers.iter_mut().find(|t| t.id == trigger_id) {
        trigger.last_run_id = Some(run_id.to_string());
        trigger.last_run_at_ms = Some(now_ms());
        trigger.last_error = error.map(|e| e.to_string());
        trigger.updated_at_ms = now_ms();
        save_triggers(workspace_root, &tf)?;
    }
    Ok(())
}

/// Find all enabled schedule triggers that are not paused.
pub fn active_schedule_triggers(workspace_root: &Path) -> Result<Vec<Trigger>> {
    let tf = load_triggers(workspace_root)?;
    if tf.all_paused {
        return Ok(Vec::new());
    }
    Ok(tf
        .triggers
        .into_iter()
        .filter(|t| t.enabled && matches!(t.config, TriggerConfig::Schedule(_)))
        .collect())
}

/// Find all enabled filesystem triggers that are not paused.
pub fn active_filesystem_triggers(workspace_root: &Path) -> Result<Vec<Trigger>> {
    let tf = load_triggers(workspace_root)?;
    if tf.all_paused {
        return Ok(Vec::new());
    }
    Ok(tf
        .triggers
        .into_iter()
        .filter(|t| t.enabled && matches!(t.config, TriggerConfig::Filesystem(_)))
        .collect())
}

/// Generate a new trigger ID.
pub fn new_trigger_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

// --------------- Schedule Runtime ---------------

/// A lightweight cron scheduler that checks every minute if any schedule triggers
/// should fire. Runs as a background task.
pub struct ScheduleRuntime {
    state: Arc<ScheduleRuntimeState>,
}

struct ScheduleRuntimeState {
    // Reserved for waking the scheduler on config changes; not wired yet.
    #[allow(dead_code)]
    notify: Notify,
    paused: Mutex<bool>,
}

impl ScheduleRuntime {
    pub fn new() -> Self {
        Self {
            state: Arc::new(ScheduleRuntimeState {
                notify: Notify::new(),
                paused: Mutex::new(false),
            }),
        }
    }

    /// Start the schedule checker. Calls `on_fire` when a trigger should run.
    pub fn start<F>(&self, workspace_root: std::path::PathBuf, on_fire: F)
    where
        F: Fn(Trigger) + Send + Sync + 'static,
    {
        let state = self.state.clone();
        let workspace_root = workspace_root.clone();

        tokio::spawn(async move {
            let mut last_check_minute: Option<String> = None;

            loop {
                // Check every 10 seconds
                tokio::time::sleep(Duration::from_secs(10)).await;

                let paused = *state.paused.lock().await;
                if paused {
                    continue;
                }

                // Only check once per minute
                let now = chrono_minute_key();
                if last_check_minute.as_deref() == Some(&now) {
                    continue;
                }
                last_check_minute = Some(now.clone());

                // Load triggers and check which ones should fire
                let triggers = match active_schedule_triggers(&workspace_root) {
                    Ok(t) => t,
                    Err(_) => continue,
                };

                for trigger in triggers {
                    if let TriggerConfig::Schedule(ref config) = trigger.config {
                        if should_fire_cron(&config.cron) {
                            on_fire(trigger);
                        }
                    }
                }
            }
        });
    }

    pub async fn set_paused(&self, paused: bool) {
        *self.state.paused.lock().await = paused;
    }
}

/// Get a minute-resolution key for deduplication.
fn chrono_minute_key() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let total_secs = now.as_secs();
    let mins = total_secs / 60;
    format!("{}", mins)
}

/// Simplified cron matcher. Supports:
/// - Specific values: "9", "30"
/// - Wildcards: "*"
/// - Ranges: "1-5"
/// - Lists: "1,3,5"
/// - Step: "*/5"
/// Fields: minute hour day-of-month month day-of-week
fn should_fire_cron(cron: &str) -> bool {
    let fields: Vec<&str> = cron.split_whitespace().collect();
    if fields.len() != 5 {
        return false;
    }

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let total_secs = now.as_secs();

    // Approximate current time fields
    let secs_today = total_secs % 86400;
    let minute = (secs_today / 60) % 60;
    let hour = (secs_today / 3600) % 24;

    // Day of week (0=Sun, based on epoch starting on Thursday)
    let days_since_epoch = total_secs / 86400;
    let day_of_week = (days_since_epoch + 4) % 7; // epoch was Thursday

    // Simplified: we skip month/day-of-month matching for now
    // Just check minute, hour, day-of-week
    cron_field_matches(fields[0], minute as u32)
        && cron_field_matches(fields[1], hour as u32)
        && cron_field_matches(fields[4], day_of_week as u32)
}

fn cron_field_matches(field: &str, value: u32) -> bool {
    if field == "*" {
        return true;
    }

    // Step: */N
    if let Some(step_str) = field.strip_prefix("*/") {
        if let Ok(step) = step_str.parse::<u32>() {
            return step > 0 && value % step == 0;
        }
        return false;
    }

    // Range: N-M
    if field.contains('-') {
        let parts: Vec<&str> = field.split('-').collect();
        if parts.len() == 2 {
            if let (Ok(start), Ok(end)) = (parts[0].parse::<u32>(), parts[1].parse::<u32>()) {
                return value >= start && value <= end;
            }
        }
        return false;
    }

    // List: N,M,P
    if field.contains(',') {
        return field
            .split(',')
            .filter_map(|s| s.parse::<u32>().ok())
            .any(|n| n == value);
    }

    // Exact value
    field.parse::<u32>().map_or(false, |n| n == value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cron_field_wildcard() {
        assert!(cron_field_matches("*", 0));
        assert!(cron_field_matches("*", 59));
    }

    #[test]
    fn cron_field_exact() {
        assert!(cron_field_matches("9", 9));
        assert!(!cron_field_matches("9", 10));
    }

    #[test]
    fn cron_field_range() {
        assert!(cron_field_matches("1-5", 3));
        assert!(!cron_field_matches("1-5", 6));
    }

    #[test]
    fn cron_field_step() {
        assert!(cron_field_matches("*/5", 0));
        assert!(cron_field_matches("*/5", 15));
        assert!(!cron_field_matches("*/5", 7));
    }

    #[test]
    fn cron_field_list() {
        assert!(cron_field_matches("1,3,5", 3));
        assert!(!cron_field_matches("1,3,5", 4));
    }

    #[test]
    fn triggers_roundtrip() {
        let tf = TriggersFile {
            triggers: vec![Trigger {
                id: "test-1".to_string(),
                name: "Daily review".to_string(),
                enabled: true,
                trigger_type: TriggerType::Schedule,
                playbook_slug: "review-pr".to_string(),
                config: TriggerConfig::Schedule(ScheduleConfig {
                    cron: "0 9 * * 1-5".to_string(),
                    timezone: "UTC".to_string(),
                }),
                last_run_id: None,
                last_run_at_ms: None,
                last_error: None,
                created_at_ms: 1000,
                updated_at_ms: 1000,
            }],
            all_paused: false,
        };
        let json = serde_json::to_string_pretty(&tf).unwrap();
        let parsed: TriggersFile = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.triggers.len(), 1);
        assert_eq!(parsed.triggers[0].name, "Daily review");
        assert!(!parsed.all_paused);
    }
}
