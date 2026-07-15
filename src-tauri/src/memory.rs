use crate::*;
use daedalus_app::MemoryEntry;

#[derive(Deserialize)]
pub(super) struct ListMemoryInput {
    pub workspace_path: String,
    pub status: Option<String>,
    pub category: Option<String>,
}

#[derive(Serialize)]
pub(super) struct ListMemoryOutput {
    pub entries: Vec<MemoryEntry>,
}

#[tauri::command]
pub(super) async fn list_memory(
    state: State<'_, DesktopState>,
    input: ListMemoryInput,
) -> std::result::Result<ListMemoryOutput, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    let workspace_id = workspace_root.display().to_string();
    let entries = state
        .store
        .list_memory_entries(
            &workspace_id,
            input.status.as_deref(),
            input.category.as_deref(),
        )
        .map_err(error_to_string)?;
    Ok(ListMemoryOutput { entries })
}

#[derive(Deserialize)]
pub(super) struct AddMemoryInput {
    pub workspace_path: String,
    pub category: String,
    pub content: String,
    #[serde(default)]
    pub source_run_id: Option<String>,
    #[serde(default = "default_approved")]
    pub status: String,
}

fn default_approved() -> String {
    "approved".to_string()
}

#[tauri::command]
pub(super) async fn add_memory(
    state: State<'_, DesktopState>,
    input: AddMemoryInput,
) -> std::result::Result<MemoryEntry, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    let workspace_id = workspace_root.display().to_string();
    let entry = state
        .store
        .create_memory_entry(
            &workspace_id,
            &input.category,
            &input.content,
            input.source_run_id.as_deref(),
            &input.status,
        )
        .map_err(error_to_string)?;
    Ok(entry)
}

#[derive(Deserialize)]
pub(super) struct UpdateMemoryInput {
    pub id: String,
    #[serde(default)]
    pub content: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
}

#[tauri::command]
pub(super) async fn update_memory(
    state: State<'_, DesktopState>,
    input: UpdateMemoryInput,
) -> std::result::Result<bool, String> {
    let ok = state
        .store
        .update_memory_entry(
            &input.id,
            input.content.as_deref(),
            input.status.as_deref(),
            input.category.as_deref(),
        )
        .map_err(error_to_string)?;
    Ok(ok)
}

#[derive(Deserialize)]
pub(super) struct DeleteMemoryInput {
    pub id: String,
}

#[tauri::command]
pub(super) async fn delete_memory(
    state: State<'_, DesktopState>,
    input: DeleteMemoryInput,
) -> std::result::Result<bool, String> {
    let ok = state
        .store
        .delete_memory_entry(&input.id)
        .map_err(error_to_string)?;
    Ok(ok)
}
