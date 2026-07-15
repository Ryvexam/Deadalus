use crate::*;

#[tauri::command]
pub(super) async fn open_workspace(
    state: State<'_, DesktopState>,
    window: tauri::WebviewWindow,
    input: WorkspaceInput,
) -> std::result::Result<WorkspaceBootstrap, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    let mut bootstrap = state
        .store
        .bootstrap_workspace(&workspace_root, &state.default_model, &state.system_prompt)
        .map_err(error_to_string)?;
    let workspace_id = workspace_root.display().to_string();
    let active_conversation_id = state.active_turn_details.lock().ok().and_then(|active| {
        active
            .values()
            .filter(|record| record.workspace_id == workspace_id)
            .max_by_key(|record| record.started_at_ms)
            .map(|record| record.conversation_id.clone())
    });
    if let Some(conversation_id) = active_conversation_id {
        if let Some(active_conversation) = state
            .store
            .load_conversation(&workspace_id, &conversation_id)
            .map_err(error_to_string)?
        {
            bootstrap.active_conversation = active_conversation;
        }
    }
    apply_window_title(&window, &bootstrap.workspace.name);
    update_current_workspace(
        &window.app_handle(),
        window.label().to_string(),
        workspace_id,
    );
    Ok(bootstrap)
}

#[tauri::command]
pub(super) async fn open_new_window(app: AppHandle) -> std::result::Result<(), String> {
    create_new_window(&app).map_err(error_to_string)
}

#[tauri::command]
pub(super) async fn reset_window_title(
    window: tauri::WebviewWindow,
) -> std::result::Result<(), String> {
    apply_window_title(&window, "");
    remove_window_workspace(&window.app_handle(), window.label().to_string());
    Ok(())
}

#[tauri::command]
pub(super) async fn watch_workspace_command(
    app: AppHandle,
    state: State<'_, DesktopState>,
    input: WorkspaceInput,
) -> std::result::Result<(), String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    let workspace_id = workspace_root.display().to_string();
    let mut watchers = state.file_watchers.lock().await;
    if watchers.contains_key(&workspace_id) {
        return Ok(());
    }

    let watcher_root = workspace_root.clone();
    let app_for_watcher = app.clone();
    let workspace_id_for_watcher = workspace_id.clone();
    let mut watcher =
        notify::recommended_watcher(move |event: notify::Result<notify::Event>| match event {
            Ok(event) => {
                if !is_workspace_file_event(&event.kind) {
                    return;
                }
                if event.paths.is_empty() {
                    let _ = app_for_watcher.emit(
                        FILE_CHANGE_EVENT_NAME,
                        WorkspaceFileChangeEvent {
                            workspace_path: workspace_id_for_watcher.clone(),
                            relative_path: String::new(),
                        },
                    );
                    return;
                }
                for path in event.paths {
                    if should_ignore_workspace_event_path(&watcher_root, &path) {
                        continue;
                    }
                    if let Some(relative_path) = event_relative_path(&watcher_root, &path) {
                        let _ = app_for_watcher.emit(
                            FILE_CHANGE_EVENT_NAME,
                            WorkspaceFileChangeEvent {
                                workspace_path: workspace_id_for_watcher.clone(),
                                relative_path,
                            },
                        );
                    }
                }
            }
            Err(err) => tracing::warn!(%err, "workspace watcher error"),
        })
        .map_err(error_to_string)?;
    watcher
        .watch(&workspace_root, RecursiveMode::Recursive)
        .map_err(error_to_string)?;
    watchers.insert(workspace_id, watcher);
    Ok(())
}

#[tauri::command]
pub(super) async fn unwatch_workspace_command(
    state: State<'_, DesktopState>,
    input: WorkspaceInput,
) -> std::result::Result<bool, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    let workspace_id = workspace_root.display().to_string();
    Ok(state
        .file_watchers
        .lock()
        .await
        .remove(&workspace_id)
        .is_some())
}

#[tauri::command]
pub(super) async fn list_workspace_entries_command(
    input: WorkspaceEntriesInput,
) -> std::result::Result<Vec<daedalus_app::WorkspaceEntry>, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    list_workspace_entries(&workspace_root, input.relative_path.as_deref()).map_err(error_to_string)
}

#[tauri::command]
pub(super) async fn list_workspace_files_command(
    input: WorkspaceInput,
) -> std::result::Result<Vec<daedalus_app::WorkspaceEntry>, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    list_workspace_files(&workspace_root).map_err(error_to_string)
}

#[tauri::command]
pub(super) async fn search_workspace_files_command(
    input: WorkspaceSearchInput,
) -> std::result::Result<WorkspaceSearchResult, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    search_workspace_files(&workspace_root, &input.query).map_err(error_to_string)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ImportPathsInput {
    pub(super) workspace_path: String,
    pub(super) target_relative_path: Option<String>,
    pub(super) sources: Vec<String>,
}

#[tauri::command]
pub(super) async fn import_workspace_paths_command(
    app: AppHandle,
    input: ImportPathsInput,
) -> std::result::Result<Vec<ImportedEntry>, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    let imported = import_workspace_paths(
        &workspace_root,
        input.target_relative_path.as_deref(),
        &input.sources,
    )
    .map_err(error_to_string)?;
    for entry in &imported {
        emit_workspace_file_change(&app, &workspace_root, &entry.relative_path);
    }
    Ok(imported)
}

#[tauri::command]
pub(super) async fn read_workspace_file_command(
    input: WorkspaceFileInput,
) -> std::result::Result<daedalus_app::FileDocument, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    read_workspace_file(&workspace_root, &input.relative_path).map_err(error_to_string)
}

#[tauri::command]
pub(super) async fn write_workspace_file_command(
    app: AppHandle,
    input: WriteWorkspaceFileInput,
) -> std::result::Result<daedalus_app::FileDocument, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    let doc = write_workspace_file(&workspace_root, &input.relative_path, &input.content)
        .map_err(error_to_string)?;
    emit_workspace_file_change(&app, &workspace_root, &doc.relative_path);
    Ok(doc)
}

#[tauri::command]
pub(super) async fn create_workspace_file_command(
    app: AppHandle,
    input: CreateWorkspaceEntryInput,
) -> std::result::Result<daedalus_app::WorkspaceEntry, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    let entry = create_workspace_file(
        &workspace_root,
        input.target_relative_path.as_deref(),
        &input.name,
    )
    .map_err(error_to_string)?;
    emit_workspace_file_change(&app, &workspace_root, &entry.relative_path);
    Ok(entry)
}

#[tauri::command]
pub(super) async fn create_workspace_directory_command(
    app: AppHandle,
    input: CreateWorkspaceEntryInput,
) -> std::result::Result<daedalus_app::WorkspaceEntry, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    let entry = create_workspace_directory(
        &workspace_root,
        input.target_relative_path.as_deref(),
        &input.name,
    )
    .map_err(error_to_string)?;
    emit_workspace_file_change(&app, &workspace_root, &entry.relative_path);
    Ok(entry)
}

#[tauri::command]
pub(super) async fn save_clipboard_image_attachment_command(
    input: ClipboardImageInput,
) -> std::result::Result<ClipboardImageAttachment, String> {
    normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    let (_, extension) = clipboard_image_type(&input.media_type, input.name.as_deref())
        .ok_or_else(|| "unsupported pasted image type".to_string())?;
    let raw_data = input
        .data
        .split_once(',')
        .map(|(_, data)| data)
        .unwrap_or(input.data.as_str())
        .trim();
    let bytes = BASE64_STANDARD.decode(raw_data).map_err(error_to_string)?;
    if bytes.is_empty() {
        return Err("pasted image is empty".into());
    }
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err("pasted image is too large".into());
    }

    let display_name = clipboard_image_display_name(input.name.as_deref(), extension);
    let stem = Path::new(&display_name)
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("pasted-image");
    let safe_stem = safe_temp_file_stem(stem);
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let file_name = format!("{safe_stem}-{}-{now_ms}.{extension}", std::process::id());
    let dir = std::env::temp_dir().join("daedalus-clipboard-attachments");
    fs::create_dir_all(&dir).map_err(error_to_string)?;
    let path = dir.join(file_name);
    fs::write(&path, bytes).map_err(error_to_string)?;

    Ok(ClipboardImageAttachment {
        path: path.display().to_string(),
        name: display_name,
    })
}

#[tauri::command]
pub(super) async fn rename_workspace_entry_command(
    app: AppHandle,
    input: RenameWorkspaceEntryInput,
) -> std::result::Result<daedalus_app::WorkspaceEntry, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    let entry = rename_workspace_entry(&workspace_root, &input.relative_path, &input.new_name)
        .map_err(error_to_string)?;
    emit_workspace_file_change(&app, &workspace_root, &input.relative_path);
    emit_workspace_file_change(&app, &workspace_root, &entry.relative_path);
    Ok(entry)
}

#[tauri::command]
pub(super) async fn delete_workspace_entry_command(
    app: AppHandle,
    input: WorkspaceFileInput,
) -> std::result::Result<(), String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    delete_workspace_entry(&workspace_root, &input.relative_path).map_err(error_to_string)?;
    emit_workspace_file_change(&app, &workspace_root, &input.relative_path);
    Ok(())
}

#[tauri::command]
pub(super) async fn trash_workspace_entry_command(
    app: AppHandle,
    input: WorkspaceFileInput,
) -> std::result::Result<WorkspaceDeletedEntry, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    let deleted =
        trash_workspace_entry(&workspace_root, &input.relative_path).map_err(error_to_string)?;
    emit_workspace_file_change(&app, &workspace_root, &deleted.relative_path);
    Ok(deleted)
}

#[tauri::command]
pub(super) async fn restore_workspace_deleted_entries_command(
    app: AppHandle,
    input: RestoreWorkspaceDeletedEntriesInput,
) -> std::result::Result<Vec<daedalus_app::WorkspaceEntry>, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    let entries = restore_workspace_deleted_entries(&workspace_root, &input.entries)
        .map_err(error_to_string)?;
    for entry in &entries {
        emit_workspace_file_change(&app, &workspace_root, &entry.relative_path);
    }
    Ok(entries)
}

#[tauri::command]
pub(super) async fn reveal_workspace_entry_command(
    input: WorkspaceFileInput,
) -> std::result::Result<(), String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    let path =
        daedalus_app::workspace::resolve_workspace_path(&workspace_root, &input.relative_path)
            .map_err(error_to_string)?;
    reveal_path(&path).map_err(error_to_string)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct AbsolutePathInput {
    pub(super) path: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct SkillPathInput {
    pub(super) workspace_path: String,
    pub(super) path: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct UpdateSkillContentInput {
    pub(super) workspace_path: String,
    pub(super) path: String,
    pub(super) content: String,
}

#[tauri::command]
pub(super) async fn reveal_absolute_path_command(
    input: AbsolutePathInput,
) -> std::result::Result<(), String> {
    let path = std::path::PathBuf::from(&input.path);
    reveal_path(&path).map_err(error_to_string)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ResolveTerminalPathInput {
    pub(super) workspace_path: String,
    pub(super) raw_path: String,
}

#[tauri::command]
pub(super) async fn resolve_terminal_path_command(
    input: ResolveTerminalPathInput,
) -> std::result::Result<TerminalPathResolution, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    resolve_terminal_path(&workspace_root, &input.raw_path).map_err(error_to_string)
}

#[tauri::command]
pub(super) async fn read_external_file_command(
    input: AbsolutePathInput,
) -> std::result::Result<daedalus_app::FileDocument, String> {
    let path = std::path::PathBuf::from(&input.path);
    read_external_file(&path).map_err(error_to_string)
}

#[tauri::command]
pub(super) async fn delete_skill_command(
    app: AppHandle,
    input: SkillPathInput,
) -> std::result::Result<(), String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    let skill_md = PathBuf::from(&input.path);
    let folder = delete_installed_skill(&workspace_root, &skill_md).map_err(error_to_string)?;
    if let Ok(relative) = folder.strip_prefix(&workspace_root) {
        let relative_path = relative.to_string_lossy().to_string();
        emit_workspace_file_change(&app, &workspace_root, &relative_path);
    }
    Ok(())
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CreateSkillOutput {
    pub(super) name: String,
    pub(super) skills: Vec<InstalledSkill>,
}

#[tauri::command]
pub(super) async fn create_skill_command(
    state: State<'_, DesktopState>,
    input: WorkspaceInput,
) -> std::result::Result<CreateSkillOutput, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    let (name, _path) = create_installed_skill().map_err(error_to_string)?;
    let settings = state.store.load_skill_settings().map_err(error_to_string)?;
    let skills = list_installed_skills(workspace_root, &settings);
    Ok(CreateSkillOutput { name, skills })
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct GenerateSkillInput {
    pub(super) workspace_path: String,
    pub(super) description: String,
    /// "provider:model" of the orchestrator (planner). Optional effort suffix
    /// is not parsed here; the registry provider applies its own defaults.
    pub(super) orchestrator_model: String,
    /// "provider:model" of the executor (writer). When equal to the
    /// orchestrator, a single model performs both phases.
    pub(super) executor_model: String,
}

fn parse_model_ref(value: &str) -> std::result::Result<ModelRef, String> {
    let value = value.trim();
    let (provider, name) = value
        .split_once(':')
        .ok_or_else(|| format!("invalid model id `{value}` (expected provider:model)"))?;
    if provider.is_empty() || name.is_empty() {
        return Err(format!("invalid model id `{value}`"));
    }
    Ok(ModelRef::new(provider.to_string(), name.to_string()))
}

#[tauri::command]
pub(super) async fn generate_skill_command(
    app: AppHandle,
    state: State<'_, DesktopState>,
    input: GenerateSkillInput,
) -> std::result::Result<CreateSkillOutput, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;

    let orchestrator = parse_model_ref(&input.orchestrator_model)?;
    let executor = parse_model_ref(&input.executor_model)?;

    // Resolve live providers from the registry (must be configured / signed in).
    let orchestrator_provider =
        crate::providers::provider_from_registry(&state, &orchestrator.provider)?;
    let executor_provider =
        crate::providers::provider_from_registry(&state, &executor.provider)?;

    let generated = generate_skill(
        SkillGenerationRequest {
            description: input.description,
            orchestrator,
            executor,
        },
        orchestrator_provider,
        executor_provider,
    )
    .await
    .map_err(error_to_string)?;

    // Persist the generated SKILL.md into a fresh skill folder.
    let (name, path) =
        create_installed_skill_with_content(&generated.name, &generated.content)
            .map_err(error_to_string)?;
    if let Ok(relative) = path.strip_prefix(&workspace_root) {
        let relative_path = relative.to_string_lossy().to_string();
        emit_workspace_file_change(&app, &workspace_root, &relative_path);
    }

    let settings = state.store.load_skill_settings().map_err(error_to_string)?;
    let skills = list_installed_skills(&workspace_root, &settings);
    Ok(CreateSkillOutput { name, skills })
}

#[tauri::command]
pub(super) async fn update_skill_content_command(
    app: AppHandle,
    state: State<'_, DesktopState>,
    input: UpdateSkillContentInput,
) -> std::result::Result<CreateSkillOutput, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    let skill_md = PathBuf::from(&input.path);
    let written = write_installed_skill(&workspace_root, &skill_md, &input.content)
        .map_err(error_to_string)?;
    if let Ok(relative) = written.strip_prefix(&workspace_root) {
        let relative_path = relative.to_string_lossy().to_string();
        emit_workspace_file_change(&app, &workspace_root, &relative_path);
    }
    let settings = state.store.load_skill_settings().map_err(error_to_string)?;
    let skills = list_installed_skills(&workspace_root, &settings);
    let name = skills
        .iter()
        .find(|skill| skill.absolute_path == written.display().to_string())
        .map(|skill| skill.name.clone())
        .unwrap_or_default();
    Ok(CreateSkillOutput { name, skills })
}

#[tauri::command]
pub(super) async fn open_external_url_command(
    input: OpenExternalUrlInput,
) -> std::result::Result<(), String> {
    open_external_url(&input.url).map_err(error_to_string)
}

#[tauri::command]
pub(super) async fn open_path_with_default_app_command(
    input: AbsolutePathInput,
) -> std::result::Result<(), String> {
    let path = std::path::PathBuf::from(&input.path);
    open_with_default_app(&path).map_err(error_to_string)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CopyFileToPathInput {
    pub(super) source_path: String,
    pub(super) destination_path: String,
}

#[tauri::command]
pub(super) async fn copy_file_to_path_command(
    input: CopyFileToPathInput,
) -> std::result::Result<(), String> {
    let source = std::path::PathBuf::from(&input.source_path);
    let destination = std::path::PathBuf::from(&input.destination_path);
    if !source.exists() {
        return Err("source file does not exist".to_string());
    }
    std::fs::copy(&source, &destination)
        .map(|_| ())
        .map_err(|err| format!("unable to copy file: {err}"))
}

#[tauri::command]
pub(super) async fn copy_workspace_entries_command(
    app: AppHandle,
    input: CopyWorkspaceEntriesInput,
) -> std::result::Result<Vec<daedalus_app::WorkspaceEntry>, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;
    let operation = if input.cut {
        WorkspaceCopyOperation::Move
    } else {
        WorkspaceCopyOperation::Copy
    };
    let entries = copy_workspace_entries(
        &workspace_root,
        input.target_relative_path.as_deref(),
        &input.sources,
        operation,
    )
    .map_err(error_to_string)?;
    for source in &input.sources {
        emit_workspace_file_change(&app, &workspace_root, source);
    }
    for entry in &entries {
        emit_workspace_file_change(&app, &workspace_root, &entry.relative_path);
    }
    Ok(entries)
}

#[tauri::command]
pub(super) async fn read_clipboard_file_paths_command() -> std::result::Result<Vec<String>, String>
{
    tauri::async_runtime::spawn_blocking(read_clipboard_file_paths)
        .await
        .map_err(error_to_string)?
        .map_err(error_to_string)
}

// ---- Skills Registry ----------------------------------------------------

/// Curated featured skill packs that are always shown in the registry.
fn featured_skill_entries() -> Vec<SkillRegistryEntry> {
    vec![
        SkillRegistryEntry {
            name: "awesome-design-skills".into(),
            description: "67 curated DESIGN.md and SKILL.md files for agentic tools — frontend, UI/UX, animations, accessibility, and more.".into(),
            author: "bergside".into(),
            repo_url: "https://github.com/bergside/awesome-design-skills".into(),
            download_url: "https://raw.githubusercontent.com/bergside/awesome-design-skills/main/README.md".into(),
            stars: Some(1400),
            tags: vec!["design".into(), "frontend".into(), "ui".into()],
            skill_count: 67,
        },
        SkillRegistryEntry {
            name: "ok-skills".into(),
            description: "Curated AI coding agent skills and AGENTS.md playbooks for Codex, Claude Code, Cursor, and SKILL.md-compatible tools.".into(),
            author: "mxyhi".into(),
            repo_url: "https://github.com/mxyhi/ok-skills".into(),
            download_url: "https://raw.githubusercontent.com/mxyhi/ok-skills/main/README.md".into(),
            stars: Some(438),
            tags: vec!["coding".into(), "playbooks".into()],
            skill_count: 20,
        },
        SkillRegistryEntry {
            name: "robotics-agent-skills".into(),
            description: "Agent skills for production-grade robotics software. ROS1, ROS2, design patterns, SOLID principles.".into(),
            author: "arpitg1304".into(),
            repo_url: "https://github.com/arpitg1304/robotics-agent-skills".into(),
            download_url: "https://raw.githubusercontent.com/arpitg1304/robotics-agent-skills/main/README.md".into(),
            stars: Some(297),
            tags: vec!["robotics".into(), "ros".into()],
            skill_count: 10,
        },
        SkillRegistryEntry {
            name: "venice-skills".into(),
            description: "Agent skills for the Venice.ai API. One folder per surface area, each with a SKILL.md for agent runtimes.".into(),
            author: "veniceai".into(),
            repo_url: "https://github.com/veniceai/skills".into(),
            download_url: "https://raw.githubusercontent.com/veniceai/skills/main/README.md".into(),
            stars: Some(101),
            tags: vec!["api".into(), "venice".into()],
            skill_count: 5,
        },
        SkillRegistryEntry {
            name: "MagicSkills".into(),
            description: "Turns scattered SKILL.md folders into reusable, composable, tool-ready capabilities for agents.".into(),
            author: "Narwhal-Lab".into(),
            repo_url: "https://github.com/Narwhal-Lab/MagicSkills".into(),
            download_url: "https://raw.githubusercontent.com/Narwhal-Lab/MagicSkills/main/README.md".into(),
            stars: Some(303),
            tags: vec!["composable".into(), "tool-ready".into()],
            skill_count: 15,
        },
        SkillRegistryEntry {
            name: "agent-skill-creator".into(),
            description: "Turn any workflow into reusable AI agent skills that install on 17 platforms — Claude Code, Copilot, Cursor, Windsurf, Codex, Gemini.".into(),
            author: "FrancyJGLisboa".into(),
            repo_url: "https://github.com/FrancyJGLisboa/agent-skill-creator".into(),
            download_url: "https://raw.githubusercontent.com/FrancyJGLisboa/agent-skill-creator/main/README.md".into(),
            stars: Some(1600),
            tags: vec!["creator".into(), "multi-platform".into()],
            skill_count: 1,
        },
    ]
}

async fn fetch_url_body(url: &str) -> std::result::Result<String, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .user_agent("Daedalus Skills Registry Browser")
        .build()
        .map_err(error_to_string)?;
    match client.get(url).send().await {
        Ok(response) => {
            let status = response.status();
            let body = response.text().await.map_err(error_to_string)?;
            if status.is_success() {
                Ok(body)
            } else {
                Err(format!("Request returned {status}: {body}"))
            }
        }
        Err(reqwest_err) => {
            let output = std::process::Command::new("curl")
                .args(["-fsSL", "--max-time", "15", url])
                .output()
                .map_err(|curl_err| {
                    format!("Request failed: {reqwest_err}; curl fallback failed: {curl_err}")
                })?;
            if output.status.success() {
                String::from_utf8(output.stdout).map_err(error_to_string)
            } else {
                let stderr = String::from_utf8_lossy(&output.stderr);
                Err(format!(
                    "Request failed: {reqwest_err}; curl fallback exited with {}: {}",
                    output.status,
                    stderr.trim()
                ))
            }
        }
    }
}

#[derive(Debug, Deserialize)]
struct GitHubSearchResponse {
    #[serde(default)]
    items: Vec<GitHubRepoItem>,
}

#[derive(Debug, Deserialize)]
struct GitHubRepoItem {
    #[serde(default)]
    name: String,
    #[serde(default)]
    full_name: String,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    stargazers_count: u64,
    #[serde(default)]
    topics: Vec<String>,
}

#[tauri::command]
pub(super) async fn search_skills_registry(
    input: SkillRegistrySearchInput,
) -> std::result::Result<SkillRegistrySearchResult, String> {
    let featured = featured_skill_entries();
    let query = input.query.trim();

    if query.is_empty() {
        return Ok(SkillRegistrySearchResult { entries: featured });
    }

    // Try GitHub search for repos with agent-skills related topics
    let limit = input.limit.unwrap_or(24).clamp(1, 50);
    let github_query = format!(
        "{} topic:agent-skills OR topic:claude-skills OR topic:ai-skills",
        query
    );
    let mut url = reqwest::Url::parse("https://api.github.com/search/repositories")
        .map_err(error_to_string)?;
    {
        let mut pairs = url.query_pairs_mut();
        pairs.append_pair("q", &github_query);
        pairs.append_pair("sort", "stars");
        pairs.append_pair("order", "desc");
        pairs.append_pair("per_page", &limit.to_string());
    }

    let mut entries = featured
        .iter()
        .filter(|entry| {
            let q = query.to_lowercase();
            entry.name.to_lowercase().contains(&q)
                || entry.description.to_lowercase().contains(&q)
                || entry.tags.iter().any(|tag| tag.to_lowercase().contains(&q))
                || entry.author.to_lowercase().contains(&q)
        })
        .cloned()
        .collect::<Vec<_>>();

    match fetch_url_body(url.as_str()).await {
        Ok(body) => {
            if let Ok(search) = serde_json::from_str::<GitHubSearchResponse>(&body) {
                let featured_names: std::collections::HashSet<String> =
                    entries.iter().map(|e| e.repo_url.clone()).collect();
                for item in search.items {
                    if featured_names.contains(&item.html_url) {
                        continue;
                    }
                    let author = item
                        .full_name
                        .split('/')
                        .next()
                        .unwrap_or("unknown")
                        .to_string();
                    entries.push(SkillRegistryEntry {
                        name: item.name.clone(),
                        description: item
                            .description
                            .unwrap_or_else(|| "A collection of agent skills.".into()),
                        author,
                        repo_url: item.html_url,
                        download_url: format!(
                            "https://raw.githubusercontent.com/{}/HEAD/README.md",
                            item.full_name
                        ),
                        stars: Some(item.stargazers_count),
                        tags: item.topics,
                        skill_count: 1,
                    });
                }
            }
        }
        Err(_) => {
            // Graceful degradation: just return featured matches
        }
    }

    Ok(SkillRegistrySearchResult { entries })
}

#[tauri::command]
pub(super) async fn install_skill_from_registry(
    state: State<'_, DesktopState>,
    input: InstallSkillFromRegistryInput,
) -> std::result::Result<CreateSkillOutput, String> {
    let workspace_root =
        normalize_workspace_root(&input.workspace_path).map_err(error_to_string)?;

    // Fetch the SKILL.md content from the download URL
    let content = fetch_url_body(&input.download_url).await?;

    // Sanitize the skill name for use as a folder name
    let safe_name = input
        .name
        .trim()
        .to_lowercase()
        .replace(|c: char| !c.is_alphanumeric() && c != '-', "-")
        .chars()
        .take(64)
        .collect::<String>();
    let safe_name = if safe_name.is_empty() {
        "imported-skill".to_string()
    } else {
        safe_name
    };

    // Install to ~/.agents/skills/<name>/SKILL.md
    let base = home_dir()
        .ok_or_else(|| "unable to locate home directory".to_string())?
        .join(".agents/skills");
    let skill_folder = base.join(&safe_name);
    fs::create_dir_all(&skill_folder)
        .map_err(|err| format!("unable to create skill folder: {err}"))?;

    // Build a proper SKILL.md with frontmatter
    let skill_content = if content.contains("---") {
        // Already has frontmatter or is a markdown doc — use as-is
        content
    } else {
        format!(
            "---\nname: {}\ndescription: Installed from {}\n---\n\n{}",
            safe_name, input.download_url, content
        )
    };

    let skill_path = skill_folder.join("SKILL.md");
    fs::write(&skill_path, &skill_content)
        .map_err(|err| format!("unable to write SKILL.md: {err}"))?;

    // Return refreshed skills list
    let settings = state.store.load_skill_settings().map_err(error_to_string)?;
    let skills = list_installed_skills(workspace_root, &settings);
    Ok(CreateSkillOutput {
        name: safe_name,
        skills,
    })
}
