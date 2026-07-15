use crate::*;
use daedalus_app::{
    FilesystemConfig, FilesystemEventType, ScheduleConfig, Trigger, TriggerConfig, TriggerType,
    delete_trigger, load_triggers, new_trigger_id, set_all_paused, set_trigger_enabled,
    upsert_trigger,
};

#[derive(Deserialize)]
pub(super) struct ListTriggersInput {
    pub workspace_path: String,
}

#[derive(Serialize)]
pub(super) struct ListTriggersOutput {
    pub triggers: Vec<Trigger>,
    pub all_paused: bool,
}

#[tauri::command]
pub(super) async fn list_triggers(
    input: ListTriggersInput,
) -> std::result::Result<ListTriggersOutput, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    let tf = load_triggers(&workspace_root).map_err(error_to_string)?;
    Ok(ListTriggersOutput {
        triggers: tf.triggers,
        all_paused: tf.all_paused,
    })
}

#[derive(Deserialize)]
pub(super) struct SaveTriggerInput {
    pub workspace_path: String,
    #[serde(default)]
    pub id: Option<String>,
    pub name: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub trigger_type: String,
    pub playbook_slug: String,
    pub config: TriggerConfigInput,
}

#[derive(Deserialize)]
pub(super) struct TriggerConfigInput {
    #[serde(default)]
    pub cron: Option<String>,
    #[serde(default)]
    pub timezone: Option<String>,
    #[serde(default)]
    pub pattern: Option<String>,
    #[serde(default)]
    pub event_types: Option<Vec<String>>,
    #[serde(default)]
    pub debounce_ms: Option<u64>,
}

fn default_true() -> bool {
    true
}

#[tauri::command]
pub(super) async fn save_trigger(
    input: SaveTriggerInput,
) -> std::result::Result<Trigger, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;

    let trigger_type = match input.trigger_type.as_str() {
        "filesystem" => TriggerType::Filesystem,
        _ => TriggerType::Schedule,
    };

    let config = match trigger_type {
        TriggerType::Schedule => TriggerConfig::Schedule(ScheduleConfig {
            cron: input.config.cron.unwrap_or_default(),
            timezone: input.config.timezone.unwrap_or_default(),
        }),
        TriggerType::Filesystem => TriggerConfig::Filesystem(FilesystemConfig {
            pattern: input.config.pattern.unwrap_or_default(),
            event_types: input
                .config
                .event_types
                .unwrap_or_default()
                .iter()
                .map(|s| match s.as_str() {
                    "created" => FilesystemEventType::Created,
                    "modified" => FilesystemEventType::Modified,
                    "deleted" => FilesystemEventType::Deleted,
                    _ => FilesystemEventType::Any,
                })
                .collect(),
            debounce_ms: input.config.debounce_ms.unwrap_or(5000),
        }),
        _ => TriggerConfig::Schedule(ScheduleConfig {
            cron: input.config.cron.unwrap_or_default(),
            timezone: input.config.timezone.unwrap_or_default(),
        }),
    };

    let id = input.id.unwrap_or_else(new_trigger_id);
    let trigger = Trigger {
        id,
        name: input.name,
        enabled: input.enabled,
        trigger_type,
        playbook_slug: input.playbook_slug,
        config,
        last_run_id: None,
        last_run_at_ms: None,
        last_error: None,
        created_at_ms: 0,
        updated_at_ms: 0,
    };

    let saved = upsert_trigger(&workspace_root, trigger).map_err(error_to_string)?;
    Ok(saved)
}

#[derive(Deserialize)]
pub(super) struct DeleteTriggerInput {
    pub workspace_path: String,
    pub trigger_id: String,
}

#[tauri::command]
pub(super) async fn delete_trigger_command(
    input: DeleteTriggerInput,
) -> std::result::Result<bool, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    let deleted = delete_trigger(&workspace_root, &input.trigger_id).map_err(error_to_string)?;
    Ok(deleted)
}

#[derive(Deserialize)]
pub(super) struct SetTriggerEnabledInput {
    pub workspace_path: String,
    pub trigger_id: String,
    pub enabled: bool,
}

#[tauri::command]
pub(super) async fn set_trigger_enabled_command(
    input: SetTriggerEnabledInput,
) -> std::result::Result<bool, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    let ok = set_trigger_enabled(&workspace_root, &input.trigger_id, input.enabled)
        .map_err(error_to_string)?;
    Ok(ok)
}

#[derive(Deserialize)]
pub(super) struct SetAllPausedInput {
    pub workspace_path: String,
    pub paused: bool,
}

#[tauri::command]
pub(super) async fn set_all_triggers_paused(
    input: SetAllPausedInput,
) -> std::result::Result<(), String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    set_all_paused(&workspace_root, input.paused).map_err(error_to_string)?;
    Ok(())
}
