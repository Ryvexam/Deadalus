use crate::*;
use daedalus_app::{
    Playbook, PlaybookApprovalPolicy, PlaybookFrontmatter, PlaybookMemoryPolicy, PlaybookScope,
    PlaybookSummary, PlaybookToolPolicy, PlaybookVerification, delete_playbook,
    list_workspace_playbooks, load_playbook, playbook_from_run, save_playbook,
};

#[derive(Deserialize)]
pub(super) struct ListPlaybooksInput {
    pub workspace_path: String,
}

#[derive(Serialize)]
pub(super) struct ListPlaybooksOutput {
    pub playbooks: Vec<PlaybookSummary>,
}

#[tauri::command]
pub(super) async fn list_playbooks(
    input: ListPlaybooksInput,
) -> std::result::Result<ListPlaybooksOutput, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    let playbooks = list_workspace_playbooks(&workspace_root).map_err(error_to_string)?;
    let summaries = playbooks.iter().map(|pb| pb.summary()).collect();
    Ok(ListPlaybooksOutput {
        playbooks: summaries,
    })
}

#[derive(Deserialize)]
pub(super) struct GetPlaybookInput {
    pub workspace_path: String,
    pub slug: String,
}

#[derive(Serialize)]
pub(super) struct GetPlaybookOutput {
    pub playbook: Option<Playbook>,
}

#[tauri::command]
pub(super) async fn get_playbook(
    input: GetPlaybookInput,
) -> std::result::Result<GetPlaybookOutput, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    let playbook = load_playbook(&workspace_root, &input.slug).map_err(error_to_string)?;
    Ok(GetPlaybookOutput { playbook })
}

#[derive(Deserialize)]
pub(super) struct SavePlaybookInput {
    pub workspace_path: String,
    pub slug: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_playbook_mode")]
    pub mode: String,
    #[serde(default)]
    pub model_policy: String,
    #[serde(default)]
    pub tools: PlaybookToolPolicy,
    #[serde(default)]
    pub approval: PlaybookApprovalPolicy,
    #[serde(default)]
    pub verification: PlaybookVerification,
    #[serde(default)]
    pub memory: PlaybookMemoryPolicy,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub created_from_run_id: Option<String>,
}

fn default_playbook_mode() -> String {
    "goal".to_string()
}

#[tauri::command]
pub(super) async fn save_playbook_command(
    input: SavePlaybookInput,
) -> std::result::Result<PlaybookSummary, String> {
    tracing::info!(slug = %input.slug, name = %input.name, "save_playbook_command called");
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    tracing::info!(workspace = %workspace_root.display(), "workspace root resolved");

    let playbook = Playbook {
        slug: input.slug.clone(),
        path: workspace_root
            .join(".daedalus/playbooks")
            .join(format!("{}.md", input.slug))
            .display()
            .to_string(),
        scope: PlaybookScope::Workspace,
        frontmatter: PlaybookFrontmatter {
            name: input.name,
            description: input.description,
            mode: input.mode,
            model_policy: input.model_policy,
            tools: input.tools,
            approval: input.approval,
            verification: input.verification,
            memory: input.memory,
            inputs: Vec::new(),
            created_from_run_id: input.created_from_run_id,
            version: 1,
        },
        body: input.body,
        updated_at_ms: 0,
    };

    // Run filesystem I/O on a blocking thread to avoid stalling the tokio runtime
    let result = tokio::task::spawn_blocking(move || {
        save_playbook(&workspace_root, &playbook).map_err(|e| {
            tracing::error!(error = %e, "save_playbook failed");
            error_to_string(e)
        })?;
        Ok(playbook.summary())
    })
    .await
    .map_err(|e| format!("task join error: {}", e))?;

    result
}

#[derive(Deserialize)]
pub(super) struct DeletePlaybookInput {
    pub workspace_path: String,
    pub slug: String,
}

#[tauri::command]
pub(super) async fn delete_playbook_command(
    input: DeletePlaybookInput,
) -> std::result::Result<bool, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    let deleted = delete_playbook(&workspace_root, &input.slug).map_err(error_to_string)?;
    Ok(deleted)
}

#[derive(Deserialize)]
pub(super) struct RunPlaybookInput {
    pub workspace_path: String,
    pub slug: String,
}

#[tauri::command]
pub(super) async fn run_playbook(
    app: AppHandle,
    state: State<'_, DesktopState>,
    input: RunPlaybookInput,
) -> std::result::Result<(), String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    let playbook =
        load_playbook(&workspace_root, &input.slug).map_err(error_to_string)?
            .ok_or_else(|| format!("playbook '{}' not found", input.slug))?;

    // Create a fresh conversation to host the run.
    let workspace_id = workspace_root.display().to_string();
    let conversation = state
        .store
        .create_conversation(&workspace_id, &state.default_model, &state.system_prompt)
        .map_err(error_to_string)?;

    // Create the run record so it shows up in the Runs view.
    let run_mode = match playbook.frontmatter.mode.as_str() {
        "plan" => daedalus_app::RunMode::Plan,
        "act" => daedalus_app::RunMode::Act,
        "goal" => daedalus_app::RunMode::Goal,
        "team" => daedalus_app::RunMode::Team,
        "swarm" => daedalus_app::RunMode::Swarm,
        _ => daedalus_app::RunMode::Goal,
    };
    let run = state
        .store
        .create_run(
            &workspace_id,
            &conversation.id,
            run_mode,
            daedalus_app::RunSource::Playbook,
            &playbook.frontmatter.name,
            &workspace_root.display().to_string(),
        )
        .map_err(error_to_string)?;
    state
        .store
        .update_run_model(
            &run.id,
            Some(&conversation.model.provider),
            Some(&conversation.model.name),
        )
        .map_err(error_to_string)?;

    // Build the prompt from the playbook body (falling back to its name).
    let prompt = if playbook.body.trim().is_empty() {
        playbook.frontmatter.name.clone()
    } else {
        playbook.body.clone()
    };

    // Map the playbook mode onto an agent turn mode. team / swarm playbooks
    // drive themselves autonomously, so they run in Goal mode.
    let agent_mode = match playbook.frontmatter.mode.as_str() {
        "plan" => AgentModeInput::Plan,
        "act" => AgentModeInput::Act,
        _ => AgentModeInput::Goal,
    };

    // Mark the run as running (emits a RunStarted event for the timeline).
    state
        .store
        .update_run_status(&run.id, daedalus_app::RunStatus::Running, None, None)
        .map_err(error_to_string)?;

    // Let the UI open the run's conversation so the user can watch it work.
    let _ = app.emit(
        "playbook-run-started",
        serde_json::json!({
            "run_id": run.id,
            "conversation_id": conversation.id,
            "workspace_path": workspace_id,
            "mode": playbook.frontmatter.mode,
        }),
    );

    // Register the conversation -> run mapping so the turn loop can finalize
    // the run's lifecycle when the turn finishes (TurnFinished), without
    // polling. Capture the handles we need on the error path before handing
    // `state` to send_message.
    let store = state.store.clone();
    let run_registry = state.run_by_conversation.clone();
    let run_id = run.id.clone();
    run_registry
        .lock()
        .await
        .insert(conversation.id.clone(), run.id.clone());

    // Actually start the agent turn, reusing the exact same pipeline as a
    // user-initiated message.
    let send_input = SendMessageInput {
        workspace_path: input.workspace_path.clone(),
        conversation_id: conversation.id.clone(),
        text: prompt,
        attachments: Vec::new(),
        model: None,
        thinking: None,
        mode: Some(agent_mode),
        service_tier: None,
        plan_control: None,
        message_visibility: None,
        rewrite_from_history_index: None,
        revert_workspace_changes: false,
    };
    if let Err(err) = send_message(app.clone(), state, send_input).await {
        // The turn never started, so the turn loop won't finalize it: clean up
        // the mapping and mark the run failed here.
        run_registry.lock().await.remove(&conversation.id);
        let _ =
            store.update_run_status(&run_id, daedalus_app::RunStatus::Failed, None, Some(&err));
        return Err(err);
    }

    Ok(())
}

#[derive(Deserialize)]
pub(super) struct SaveRunAsPlaybookInput {
    pub workspace_path: String,
    pub run_id: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub body: Option<String>,
}

#[tauri::command]
pub(super) async fn save_run_as_playbook(
    state: State<'_, DesktopState>,
    input: SaveRunAsPlaybookInput,
) -> std::result::Result<PlaybookSummary, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;

    let run = state
        .store
        .get_run(&input.run_id)
        .map_err(error_to_string)?
        .ok_or_else(|| "run not found".to_string())?;

    let body = input
        .body
        .unwrap_or_else(|| run.summary.clone().unwrap_or_else(|| run.objective.clone()));

    let mut playbook = playbook_from_run(&run, &body);

    // Override name if provided
    if let Some(name) = input.name {
        playbook.frontmatter.name = name;
        playbook.slug = daedalus_app::playbook_slugify(&playbook.frontmatter.name);
    }

    save_playbook(&workspace_root, &playbook).map_err(error_to_string)?;

    // Update the path after save
    playbook.path = workspace_root
        .join(".daedalus/playbooks")
        .join(format!("{}.md", playbook.slug))
        .display()
        .to_string();

    Ok(playbook.summary())
}
