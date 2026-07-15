use crate::*;
use daedalus_app::{Run, RunEvent, RunMode, RunSource, RunStatus, RunSummary};

#[derive(Deserialize)]
pub(super) struct ListRunsInput {
    pub workspace_path: String,
    pub status: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Serialize)]
pub(super) struct ListRunsOutput {
    pub runs: Vec<RunSummary>,
}

#[tauri::command]
pub(super) async fn list_runs(
    state: State<'_, DesktopState>,
    input: ListRunsInput,
) -> std::result::Result<ListRunsOutput, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    let workspace_id = workspace_root.display().to_string();
    let status_filter = input
        .status
        .as_deref()
        .and_then(parse_run_status);
    let runs = state
        .store
        .list_runs(&workspace_id, status_filter.as_ref(), input.limit)
        .map_err(error_to_string)?;
    Ok(ListRunsOutput { runs })
}

#[derive(Deserialize)]
pub(super) struct GetRunInput {
    pub run_id: String,
}

#[derive(Serialize)]
pub(super) struct GetRunOutput {
    pub run: Option<Run>,
}

#[tauri::command]
pub(super) async fn get_run(
    state: State<'_, DesktopState>,
    input: GetRunInput,
) -> std::result::Result<GetRunOutput, String> {
    let run = state
        .store
        .get_run(&input.run_id)
        .map_err(error_to_string)?;
    Ok(GetRunOutput { run })
}

#[derive(Deserialize)]
pub(super) struct GetRunEventsInput {
    pub run_id: String,
    pub limit: Option<i64>,
}

#[derive(Serialize)]
pub(super) struct GetRunEventsOutput {
    pub events: Vec<RunEvent>,
}

#[tauri::command]
pub(super) async fn get_run_events(
    state: State<'_, DesktopState>,
    input: GetRunEventsInput,
) -> std::result::Result<GetRunEventsOutput, String> {
    let events = state
        .store
        .list_run_events(&input.run_id, input.limit)
        .map_err(error_to_string)?;
    Ok(GetRunEventsOutput { events })
}

#[derive(Deserialize)]
pub(super) struct CancelRunInput {
    pub run_id: String,
}

#[tauri::command]
pub(super) async fn cancel_run(
    state: State<'_, DesktopState>,
    input: CancelRunInput,
) -> std::result::Result<(), String> {
    // First, load the run to find its conversation
    let run = state
        .store
        .get_run(&input.run_id)
        .map_err(error_to_string)?
        .ok_or_else(|| "run not found".to_string())?;

    // Cancel the active turn if one is running
    let cancel_guard = state.active_turns.lock().await;
    if let Some(turn) = cancel_guard.get(&run.conversation_id) {
        turn.cancel_all();
    }
    drop(cancel_guard);

    // Update the run status
    state
        .store
        .update_run_status(
            &input.run_id,
            RunStatus::Cancelled,
            None,
            Some("Cancelled by user"),
        )
        .map_err(error_to_string)?;

    Ok(())
}

#[derive(Deserialize)]
pub(super) struct CreateRunInput {
    pub workspace_path: String,
    pub conversation_id: String,
    pub mode: Option<String>,
    pub source: Option<String>,
    pub objective: String,
}

#[derive(Serialize)]
pub(super) struct CreateRunOutput {
    pub run: Run,
}

#[tauri::command]
pub(super) async fn create_run(
    state: State<'_, DesktopState>,
    input: CreateRunInput,
) -> std::result::Result<CreateRunOutput, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    let workspace_id = workspace_root.display().to_string();
    let mode = input
        .mode
        .as_deref()
        .map(parse_run_mode)
        .unwrap_or_default();
    let source = input
        .source
        .as_deref()
        .map(parse_run_source)
        .unwrap_or_default();

    let run = state
        .store
        .create_run(
            &workspace_id,
            &input.conversation_id,
            mode,
            source,
            &input.objective,
            &workspace_root.display().to_string(),
        )
        .map_err(error_to_string)?;

    Ok(CreateRunOutput { run })
}

fn parse_run_status(s: &str) -> Option<RunStatus> {
    match s {
        "queued" => Some(RunStatus::Queued),
        "running" => Some(RunStatus::Running),
        "waiting" => Some(RunStatus::Waiting),
        "failed" => Some(RunStatus::Failed),
        "cancelled" => Some(RunStatus::Cancelled),
        "completed" => Some(RunStatus::Completed),
        _ => None,
    }
}

fn parse_run_mode(s: &str) -> RunMode {
    match s {
        "plan" => RunMode::Plan,
        "goal" => RunMode::Goal,
        "team" => RunMode::Team,
        "swarm" => RunMode::Swarm,
        _ => RunMode::Act,
    }
}

fn parse_run_source(s: &str) -> RunSource {
    match s {
        "playbook" => RunSource::Playbook,
        "trigger" => RunSource::Trigger,
        "api" => RunSource::Api,
        _ => RunSource::User,
    }
}
