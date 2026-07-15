use crate::*;

pub(super) fn model_with_optional_selection(
    current: &ModelRef,
    model: Option<ModelInput>,
    thinking: Option<ThinkingLevelInput>,
) -> ModelRef {
    let mut selected = match model {
        Some(model) => ModelRef::new(model.provider, model.name),
        None => current.clone(),
    };
    if let Some(thinking) = thinking {
        selected.effort = Some(thinking.into_effort());
    }
    selected
}

pub(super) fn provider_registry_snapshot(
    state: &DesktopState,
) -> std::result::Result<HashMap<String, Arc<dyn Provider>>, String> {
    state
        .providers
        .lock()
        .map_err(|_| "provider registry is unavailable".to_string())
        .map(|providers| providers.clone())
}

pub(super) fn provider_from_registry(
    state: &DesktopState,
    provider_id: &str,
) -> std::result::Result<Arc<dyn Provider>, String> {
    state
        .providers
        .lock()
        .map_err(|_| "provider registry is unavailable".to_string())?
        .get(provider_id)
        .cloned()
        .ok_or_else(|| format!("provider `{provider_id}` is not configured or missing credentials"))
}

#[tauri::command]
pub(super) fn list_configured_model_providers(
    state: State<'_, DesktopState>,
) -> std::result::Result<Vec<String>, String> {
    let mut providers = state
        .providers
        .lock()
        .map_err(|_| "provider registry is unavailable".to_string())?
        .keys()
        .cloned()
        .collect::<Vec<_>>();
    providers.sort();
    Ok(providers)
}

pub(super) fn install_openai_provider(
    providers: &Arc<StdMutex<HashMap<String, Arc<dyn Provider>>>>,
) -> std::result::Result<(), String> {
    let provider = OpenAiProvider::from_default_sources().map_err(error_to_string)?;
    providers
        .lock()
        .map_err(|_| "provider registry is unavailable".to_string())?
        .insert("openai".into(), Arc::new(provider) as Arc<dyn Provider>);
    Ok(())
}

pub(super) fn install_anthropic_provider(
    providers: &Arc<StdMutex<HashMap<String, Arc<dyn Provider>>>>,
) -> std::result::Result<(), String> {
    let provider = AnthropicProvider::from_default_sources().map_err(error_to_string)?;
    providers
        .lock()
        .map_err(|_| "provider registry is unavailable".to_string())?
        .insert("anthropic".into(), Arc::new(provider) as Arc<dyn Provider>);
    Ok(())
}

pub(super) fn install_google_provider(
    providers: &Arc<StdMutex<HashMap<String, Arc<dyn Provider>>>>,
) -> std::result::Result<(), String> {
    let provider = GoogleProvider::from_default_sources().map_err(error_to_string)?;
    providers
        .lock()
        .map_err(|_| "provider registry is unavailable".to_string())?
        .insert("google".into(), Arc::new(provider) as Arc<dyn Provider>);
    Ok(())
}

pub(super) fn install_kimi_provider(
    providers: &Arc<StdMutex<HashMap<String, Arc<dyn Provider>>>>,
) -> std::result::Result<(), String> {
    let provider = KimiProvider::from_default_sources().map_err(error_to_string)?;
    providers
        .lock()
        .map_err(|_| "provider registry is unavailable".to_string())?
        .insert("kimi".into(), Arc::new(provider) as Arc<dyn Provider>);
    Ok(())
}

pub(super) fn install_openrouter_provider(
    providers: &Arc<StdMutex<HashMap<String, Arc<dyn Provider>>>>,
    models: &[OpenRouterModelRecord],
) -> std::result::Result<(), String> {
    let provider = OpenRouterProvider::from_default_sources(openrouter_capabilities(models))
        .map_err(error_to_string)?;
    providers
        .lock()
        .map_err(|_| "provider registry is unavailable".to_string())?
        .insert(
            OPENROUTER_PROVIDER_ID.into(),
            Arc::new(provider) as Arc<dyn Provider>,
        );
    Ok(())
}

pub(super) fn openrouter_capabilities(models: &[OpenRouterModelRecord]) -> Vec<ModelCapabilities> {
    models
        .iter()
        .map(|model| {
            daedalus_openrouter::capabilities_from_parts(
                &model.id,
                model.context_window,
                model.max_output_tokens,
                model.supports_images,
                model.supports_thinking,
                model.supports_tools,
            )
        })
        .collect()
}

pub(super) fn default_openrouter_model_ref(model: &OpenRouterModelRecord) -> ModelRef {
    let mut model_ref = ModelRef::new(OPENROUTER_PROVIDER_ID, model.id.clone());
    model_ref.effort = Some(if model.supports_thinking {
        Effort::Medium
    } else {
        Effort::None
    });
    model_ref
}
pub(super) fn openai_compatible_capabilities(
    provider: &OpenAiCompatibleProviderRecord,
) -> Vec<ModelCapabilities> {
    provider
        .models
        .iter()
        .map(|model| {
            openai_compatible_capabilities_from_parts(
                &provider.id,
                &model.id,
                model.context_window,
                model.max_output_tokens,
                model.supports_images,
                model.supports_thinking,
                model.supports_tools,
            )
        })
        .collect()
}

pub(super) fn openai_compatible_capabilities_from_parts(
    provider_id: &str,
    model_id: &str,
    context_window: u32,
    max_output_tokens: u32,
    supports_images: bool,
    supports_thinking: bool,
    supports_tools: bool,
) -> ModelCapabilities {
    let context_window = context_window.max(1);
    let max_output_tokens = max_output_tokens.max(1).min(context_window);
    ModelCapabilities {
        model: ModelRef::new(provider_id, model_id),
        context_window,
        preferred_window: ((context_window as u64 * 9) / 10)
            .max(1)
            .min(u32::MAX as u64) as u32,
        max_output_tokens,
        supports_thinking,
        visible_thinking: supports_thinking,
        supports_tools,
        supports_images,
        effort_mode: if supports_thinking {
            daedalus_core::EffortMode::Tier
        } else {
            daedalus_core::EffortMode::None
        },
    }
}

pub(super) fn install_openai_compatible_provider(
    providers: &Arc<StdMutex<HashMap<String, Arc<dyn Provider>>>>,
    provider: &OpenAiCompatibleProviderRecord,
) -> std::result::Result<(), String> {
    let Some(provider) = provider.clone().normalized() else {
        return Err("invalid OpenAI-compatible provider".to_string());
    };
    if !provider.enabled || provider.models.is_empty() {
        return remove_openai_compatible_provider(providers, &provider.id);
    }
    let config = OpenRouterConfig::openai_compatible(
        provider.id.clone(),
        OpenRouterCredential::from_api_key(provider.api_key.clone()),
        provider.base_url.clone(),
        openai_compatible_capabilities(&provider),
    );
    let provider_id = provider.id.clone();
    let provider = OpenRouterProvider::new(config).map_err(error_to_string)?;
    providers
        .lock()
        .map_err(|_| "provider registry is unavailable".to_string())?
        .insert(provider_id, Arc::new(provider) as Arc<dyn Provider>);
    Ok(())
}

#[allow(dead_code)]
pub(super) fn install_openai_compatible_providers(
    providers: &Arc<StdMutex<HashMap<String, Arc<dyn Provider>>>>,
    configured: &[OpenAiCompatibleProviderRecord],
) -> std::result::Result<(), String> {
    for provider in configured {
        install_openai_compatible_provider(providers, provider)?;
    }
    Ok(())
}

pub(super) fn remove_openai_provider(
    providers: &Arc<StdMutex<HashMap<String, Arc<dyn Provider>>>>,
) -> std::result::Result<(), String> {
    providers
        .lock()
        .map_err(|_| "provider registry is unavailable".to_string())?
        .remove("openai");
    Ok(())
}

pub(super) fn remove_anthropic_provider(
    providers: &Arc<StdMutex<HashMap<String, Arc<dyn Provider>>>>,
) -> std::result::Result<(), String> {
    providers
        .lock()
        .map_err(|_| "provider registry is unavailable".to_string())?
        .remove("anthropic");
    Ok(())
}

pub(super) fn remove_google_provider(
    providers: &Arc<StdMutex<HashMap<String, Arc<dyn Provider>>>>,
) -> std::result::Result<(), String> {
    providers
        .lock()
        .map_err(|_| "provider registry is unavailable".to_string())?
        .remove("google");
    Ok(())
}

pub(super) fn remove_kimi_provider(
    providers: &Arc<StdMutex<HashMap<String, Arc<dyn Provider>>>>,
) -> std::result::Result<(), String> {
    providers
        .lock()
        .map_err(|_| "provider registry is unavailable".to_string())?
        .remove("kimi");
    Ok(())
}

pub(super) fn remove_openrouter_provider(
    providers: &Arc<StdMutex<HashMap<String, Arc<dyn Provider>>>>,
) -> std::result::Result<(), String> {
    providers
        .lock()
        .map_err(|_| "provider registry is unavailable".to_string())?
        .remove(OPENROUTER_PROVIDER_ID);
    Ok(())
}

pub(super) fn remove_openai_compatible_provider(
    providers: &Arc<StdMutex<HashMap<String, Arc<dyn Provider>>>>,
    provider_id: &str,
) -> std::result::Result<(), String> {
    providers
        .lock()
        .map_err(|_| "provider registry is unavailable".to_string())?
        .remove(provider_id);
    Ok(())
}

pub(super) fn openai_provider_status_from_auth(
    auth: OpenAiAuthStatus,
    connection_state: &str,
    login_id: Option<String>,
    error: Option<String>,
) -> OpenAiProviderStatus {
    OpenAiProviderStatus {
        connected: auth.connected,
        connection_state: connection_state.to_string(),
        email: auth.email,
        account_id: auth.account_id,
        plan_type: auth.plan_type,
        expires_at_ms: auth.expires_at_ms,
        last_refresh_ms: auth.last_refresh_ms,
        login_id,
        error,
    }
}

pub(super) fn anthropic_provider_status_from_auth(
    auth: AnthropicAuthStatus,
    connection_state: &str,
    login_id: Option<String>,
    error: Option<String>,
) -> AnthropicProviderStatus {
    AnthropicProviderStatus {
        connected: auth.connected,
        connection_state: connection_state.to_string(),
        expires_at_ms: auth.expires_at_ms,
        last_refresh_ms: auth.last_refresh_ms,
        login_id,
        error,
    }
}

pub(super) fn google_provider_status_from_auth(
    auth: GoogleAuthStatus,
    connection_state: &str,
    login_id: Option<String>,
    error: Option<String>,
) -> GoogleProviderStatus {
    GoogleProviderStatus {
        connected: auth.connected,
        connection_state: connection_state.to_string(),
        email: auth.email,
        project_id: auth.project_id,
        user_tier: auth.user_tier,
        expires_at_ms: auth.expires_at_ms,
        last_refresh_ms: auth.last_refresh_ms,
        login_id,
        error,
    }
}

pub(super) fn kimi_provider_status_from_auth(
    auth: KimiAuthStatus,
    connection_state: &str,
    login_id: Option<String>,
    error: Option<String>,
) -> KimiProviderStatus {
    KimiProviderStatus {
        connected: auth.connected,
        connection_state: connection_state.to_string(),
        expires_at_ms: auth.expires_at_ms,
        last_refresh_ms: auth.last_refresh_ms,
        login_id,
        error,
    }
}

pub(super) fn openai_compatible_provider_view(
    provider: &OpenAiCompatibleProviderRecord,
) -> OpenAiCompatibleProviderView {
    OpenAiCompatibleProviderView {
        id: provider.id.clone(),
        label: provider.label.clone(),
        base_url: provider.base_url.clone(),
        enabled: provider.enabled,
        key_preview: provider.key_preview(),
        model_count: provider.models.len(),
        models: provider.models.clone(),
    }
}

pub(super) fn openai_compatible_provider_views(
    providers: &[OpenAiCompatibleProviderRecord],
) -> Vec<OpenAiCompatibleProviderView> {
    providers
        .iter()
        .map(openai_compatible_provider_view)
        .collect()
}

#[allow(dead_code)]
pub(super) fn openai_compatible_model_ref(
    provider: &OpenAiCompatibleProviderRecord,
    model: &OpenAiCompatibleModelRecord,
) -> ModelRef {
    ModelRef::new(provider.id.clone(), model.id.clone()).with_effort(if model.supports_thinking {
        Effort::Medium
    } else {
        Effort::None
    })
}

pub(super) fn openai_compatible_provider_from_input(
    input: SaveOpenAiCompatibleProviderInput,
    existing: Option<OpenAiCompatibleProviderRecord>,
) -> OpenAiCompatibleProviderRecord {
    OpenAiCompatibleProviderRecord {
        id: input.id,
        label: input.label,
        base_url: input.base_url,
        api_key: if input.api_key.trim().is_empty() {
            existing
                .as_ref()
                .map(|provider| provider.api_key.clone())
                .unwrap_or_default()
        } else {
            input.api_key
        },
        enabled: input.enabled,
        models: existing.map(|provider| provider.models).unwrap_or_default(),
        updated_at_ms: now_ms(),
    }
}

pub(super) fn openai_compatible_model_from_input(
    input: OpenAiCompatibleModelCandidateInput,
) -> OpenAiCompatibleModelRecord {
    OpenAiCompatibleModelRecord {
        id: input.id,
        name: input.name,
        context_window: input.context_window,
        max_output_tokens: input.max_output_tokens,
        supports_images: input.supports_images,
        supports_thinking: input.supports_thinking,
        supports_tools: input.supports_tools,
        added_at_ms: now_ms(),
    }
}

pub(super) fn refresh_openai_compatible_provider(
    state: &DesktopState,
    provider: &OpenAiCompatibleProviderRecord,
) -> std::result::Result<(), String> {
    if provider.enabled && !provider.models.is_empty() {
        install_openai_compatible_provider(&state.providers, provider)
    } else {
        remove_openai_compatible_provider(&state.providers, &provider.id)
    }
}
pub(super) fn openrouter_provider_status_from_auth(
    auth: OpenRouterAuthStatus,
    connection_state: &str,
    model_count: usize,
    error: Option<String>,
) -> OpenRouterProviderStatus {
    OpenRouterProviderStatus {
        connected: auth.connected && connection_state == "connected",
        connection_state: connection_state.to_string(),
        key_preview: auth.key_preview,
        last_validated_ms: auth.last_validated_ms,
        model_count,
        error,
    }
}

pub(super) fn install_mimo_provider(
    providers: &Arc<StdMutex<HashMap<String, Arc<dyn Provider>>>>,
) -> std::result::Result<(), String> {
    let provider = MimoProvider::from_default_sources().map_err(error_to_string)?;
    providers
        .lock()
        .map_err(|_| "provider registry is unavailable".to_string())?
        .insert("mimo".into(), Arc::new(provider) as Arc<dyn Provider>);
    Ok(())
}

pub(super) fn remove_mimo_provider(
    providers: &Arc<StdMutex<HashMap<String, Arc<dyn Provider>>>>,
) -> std::result::Result<(), String> {
    providers
        .lock()
        .map_err(|_| "provider registry is unavailable".to_string())?
        .remove("mimo");
    Ok(())
}

pub(super) fn mimo_provider_status_from_auth(
    auth: MimoAuthStatus,
    connection_state: &str,
    error: Option<String>,
) -> MimoProviderStatus {
    MimoProviderStatus {
        connected: auth.connected && connection_state == "connected",
        connection_state: connection_state.to_string(),
        key_preview: auth.key_preview,
        last_validated_ms: auth.last_validated_ms,
        model_count: MIMO_MODEL_IDS.len(),
        error,
    }
}

#[tauri::command]
pub(super) async fn get_mimo_provider_status(
    state: State<'_, DesktopState>,
) -> std::result::Result<MimoProviderStatus, String> {
    let auth = load_default_mimo_auth_status().map_err(error_to_string)?;
    let Some(api_key) = load_default_mimo_api_key().map_err(error_to_string)? else {
        remove_mimo_provider(&state.providers)?;
        return Ok(mimo_provider_status_from_auth(auth, "disconnected", None));
    };

    match validate_mimo_api_key_remote(&api_key).await {
        Ok(()) => {
            let auth = touch_default_mimo_auth_validation().map_err(error_to_string)?;
            install_mimo_provider(&state.providers)?;
            Ok(mimo_provider_status_from_auth(auth, "connected", None))
        }
        Err(err) => {
            remove_mimo_provider(&state.providers)?;
            Ok(mimo_provider_status_from_auth(
                auth,
                "error",
                Some(err.to_string()),
            ))
        }
    }
}

#[tauri::command]
pub(super) async fn validate_mimo_api_key(
    state: State<'_, DesktopState>,
    input: ValidateMimoApiKeyInput,
) -> std::result::Result<MimoProviderStatus, String> {
    let api_key = input.api_key.trim().to_string();
    if api_key.is_empty() {
        return Ok(mimo_provider_status_from_auth(
            MimoAuthStatus::disconnected(),
            "disconnected",
            None,
        ));
    }

    validate_mimo_api_key_remote(&api_key)
        .await
        .map_err(error_to_string)?;
    let auth = save_default_mimo_api_key(&api_key).map_err(error_to_string)?;
    install_mimo_provider(&state.providers)?;
    Ok(mimo_provider_status_from_auth(auth, "connected", None))
}

#[tauri::command]
pub(super) async fn disconnect_mimo_provider(
    state: State<'_, DesktopState>,
) -> std::result::Result<MimoProviderStatus, String> {
    cancel_active_turns_for_provider(&state, "mimo").await;
    delete_default_mimo_auth().map_err(error_to_string)?;
    remove_mimo_provider(&state.providers)?;
    Ok(mimo_provider_status_from_auth(
        MimoAuthStatus::disconnected(),
        "disconnected",
        None,
    ))
}

pub(super) async fn bind_openai_oauth_listener() -> Result<tokio::net::TcpListener> {
    const DEFAULT_PORT: u16 = 1455;
    const FALLBACK_PORT: u16 = 1457;

    match tokio::net::TcpListener::bind(("127.0.0.1", DEFAULT_PORT)).await {
        Ok(listener) => Ok(listener),
        Err(default_err) => {
            tokio::net::TcpListener::bind(("127.0.0.1", FALLBACK_PORT))
                .await
                .with_context(|| {
                    format!(
                        "unable to bind OAuth callback ports {DEFAULT_PORT} or {FALLBACK_PORT}: {default_err}"
                    )
                })
        }
    }
}

pub(super) async fn run_openai_oauth_server(
    listener: tokio::net::TcpListener,
    redirect_uri: String,
    expected_state: String,
    pkce: PkceCodes,
    cancel: Arc<Notify>,
) -> Result<()> {
    let http = reqwest::Client::builder()
        .user_agent("daedalus/0.1")
        .build()
        .context("unable to build OAuth client")?;

    loop {
        tokio::select! {
            _ = cancel.notified() => {
                anyhow::bail!("Login canceled");
            }
            accepted = listener.accept() => {
                let (mut stream, _) = accepted.context("OAuth callback accept failed")?;
                if let Some(result) = handle_openai_oauth_request(
                    &http,
                    &mut stream,
                    &redirect_uri,
                    &expected_state,
                    &pkce,
                ).await? {
                    return result;
                }
            }
        }
    }
}

pub(super) async fn handle_openai_oauth_request(
    http: &reqwest::Client,
    stream: &mut tokio::net::TcpStream,
    redirect_uri: &str,
    expected_state: &str,
    pkce: &PkceCodes,
) -> Result<Option<Result<()>>> {
    let mut buffer = [0u8; 8192];
    let read = stream
        .read(&mut buffer)
        .await
        .context("OAuth callback read failed")?;
    if read == 0 {
        return Ok(None);
    }

    let request = String::from_utf8_lossy(&buffer[..read]);
    let Some(first_line) = request.lines().next() else {
        write_http_response(stream, 400, "Bad Request", "Bad Request").await?;
        return Ok(None);
    };
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or_default();
    let target = parts.next().unwrap_or_default();
    if method != "GET" {
        write_http_response(stream, 405, "Method Not Allowed", "Method Not Allowed").await?;
        return Ok(None);
    }

    let parsed = parse_local_oauth_url(target)?;
    match parsed.path() {
        "/auth/callback" => {
            let params = parsed
                .query_pairs()
                .into_owned()
                .collect::<HashMap<String, String>>();
            if params.get("state").map(String::as_str) != Some(expected_state) {
                write_html_response(stream, 400, openai_login_error_html("State mismatch")).await?;
                return Ok(Some(Err(anyhow::anyhow!("State mismatch"))));
            }
            if let Some(error) = params.get("error") {
                let message = params
                    .get("error_description")
                    .filter(|value| !value.trim().is_empty())
                    .cloned()
                    .unwrap_or_else(|| error.clone());
                write_html_response(stream, 400, openai_login_error_html(&message)).await?;
                return Ok(Some(Err(anyhow::anyhow!(message))));
            }
            let Some(code) = params.get("code").filter(|value| !value.is_empty()) else {
                write_html_response(
                    stream,
                    400,
                    openai_login_error_html("Missing authorization code"),
                )
                .await?;
                return Ok(Some(Err(anyhow::anyhow!("Missing authorization code"))));
            };

            match exchange_oauth_code(http, code, redirect_uri, pkce).await {
                Ok(_) => {
                    write_html_response(stream, 200, openai_login_success_html()).await?;
                    Ok(Some(Ok(())))
                }
                Err(err) => {
                    let message = err.to_string();
                    write_html_response(stream, 500, openai_login_error_html(&message)).await?;
                    Ok(Some(Err(anyhow::anyhow!(message))))
                }
            }
        }
        "/cancel" => {
            write_http_response(stream, 200, "OK", "Login canceled").await?;
            Ok(Some(Err(anyhow::anyhow!("Login canceled"))))
        }
        _ => {
            write_http_response(stream, 404, "Not Found", "Not Found").await?;
            Ok(None)
        }
    }
}

pub(super) async fn bind_anthropic_oauth_listener() -> Result<tokio::net::TcpListener> {
    const CALLBACK_PORT: u16 = 53692;
    tokio::net::TcpListener::bind(("127.0.0.1", CALLBACK_PORT))
        .await
        .context("unable to bind Anthropic OAuth callback port 53692")
}

pub(super) async fn run_anthropic_oauth_server(
    listener: tokio::net::TcpListener,
    redirect_uri: String,
    expected_state: String,
    pkce: AnthropicPkceCodes,
    cancel: Arc<Notify>,
) -> Result<()> {
    let http = reqwest::Client::builder()
        .user_agent("daedalus/0.1")
        .build()
        .context("unable to build OAuth client")?;

    loop {
        tokio::select! {
            _ = cancel.notified() => {
                anyhow::bail!("Login canceled");
            }
            accepted = listener.accept() => {
                let (mut stream, _) = accepted.context("OAuth callback accept failed")?;
                if let Some(result) = handle_anthropic_oauth_request(
                    &http,
                    &mut stream,
                    &redirect_uri,
                    &expected_state,
                    &pkce,
                ).await? {
                    return result;
                }
            }
        }
    }
}

pub(super) async fn handle_anthropic_oauth_request(
    http: &reqwest::Client,
    stream: &mut tokio::net::TcpStream,
    redirect_uri: &str,
    expected_state: &str,
    pkce: &AnthropicPkceCodes,
) -> Result<Option<Result<()>>> {
    let mut buffer = [0u8; 8192];
    let read = stream
        .read(&mut buffer)
        .await
        .context("OAuth callback read failed")?;
    if read == 0 {
        return Ok(None);
    }

    let request = String::from_utf8_lossy(&buffer[..read]);
    let Some(first_line) = request.lines().next() else {
        write_http_response(stream, 400, "Bad Request", "Bad Request").await?;
        return Ok(None);
    };
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or_default();
    let target = parts.next().unwrap_or_default();
    if method != "GET" {
        write_http_response(stream, 405, "Method Not Allowed", "Method Not Allowed").await?;
        return Ok(None);
    }

    let parsed = parse_local_oauth_url(target)?;
    match parsed.path() {
        "/callback" => {
            let params = parsed
                .query_pairs()
                .into_owned()
                .collect::<HashMap<String, String>>();
            if let Some(error) = params.get("error") {
                let message = params
                    .get("error_description")
                    .filter(|value| !value.trim().is_empty())
                    .cloned()
                    .unwrap_or_else(|| error.clone());
                write_html_response(stream, 400, openai_login_error_html(&message)).await?;
                return Ok(Some(Err(anyhow::anyhow!(message))));
            }
            if params.get("state").map(String::as_str) != Some(expected_state) {
                write_html_response(stream, 400, openai_login_error_html("State mismatch")).await?;
                return Ok(Some(Err(anyhow::anyhow!("State mismatch"))));
            }
            let Some(code) = params.get("code").filter(|value| !value.is_empty()) else {
                write_html_response(
                    stream,
                    400,
                    openai_login_error_html("Missing authorization code"),
                )
                .await?;
                return Ok(Some(Err(anyhow::anyhow!("Missing authorization code"))));
            };

            match exchange_anthropic_oauth_code(http, code, expected_state, redirect_uri, pkce)
                .await
            {
                Ok(_) => {
                    write_html_response(stream, 200, anthropic_login_success_html()).await?;
                    Ok(Some(Ok(())))
                }
                Err(err) => {
                    let message = err.to_string();
                    write_html_response(stream, 500, openai_login_error_html(&message)).await?;
                    Ok(Some(Err(anyhow::anyhow!(message))))
                }
            }
        }
        "/cancel" => {
            write_http_response(stream, 200, "OK", "Login canceled").await?;
            Ok(Some(Err(anyhow::anyhow!("Login canceled"))))
        }
        _ => {
            write_http_response(stream, 404, "Not Found", "Not Found").await?;
            Ok(None)
        }
    }
}

pub(super) async fn bind_google_oauth_listener() -> Result<tokio::net::TcpListener> {
    // Antigravity expects the redirect URI http://localhost:51121/oauth-callback,
    // so we must bind that exact port (not a random one).
    tokio::net::TcpListener::bind(("127.0.0.1", 51121))
        .await
        .context("unable to bind Google OAuth callback port")
}

pub(super) async fn run_google_oauth_server(
    listener: tokio::net::TcpListener,
    redirect_uri: String,
    expected_state: String,
    pkce: GooglePkceCodes,
    cancel: Arc<Notify>,
) -> Result<()> {
    let http = reqwest::Client::builder()
        .user_agent("daedalus/0.1")
        .build()
        .context("unable to build OAuth client")?;

    loop {
        tokio::select! {
            _ = cancel.notified() => {
                anyhow::bail!("Login canceled");
            }
            accepted = listener.accept() => {
                let (mut stream, _) = accepted.context("OAuth callback accept failed")?;
                if let Some(result) = handle_google_oauth_request(
                    &http,
                    &mut stream,
                    &redirect_uri,
                    &expected_state,
                    &pkce,
                ).await? {
                    return result;
                }
            }
        }
    }
}

pub(super) async fn handle_google_oauth_request(
    http: &reqwest::Client,
    stream: &mut tokio::net::TcpStream,
    redirect_uri: &str,
    expected_state: &str,
    pkce: &GooglePkceCodes,
) -> Result<Option<Result<()>>> {
    let mut buffer = [0u8; 8192];
    let read = stream
        .read(&mut buffer)
        .await
        .context("OAuth callback read failed")?;
    if read == 0 {
        return Ok(None);
    }

    let request = String::from_utf8_lossy(&buffer[..read]);
    let Some(first_line) = request.lines().next() else {
        write_http_response(stream, 400, "Bad Request", "Bad Request").await?;
        return Ok(None);
    };
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or_default();
    let target = parts.next().unwrap_or_default();
    if method != "GET" {
        write_http_response(stream, 405, "Method Not Allowed", "Method Not Allowed").await?;
        return Ok(None);
    }

    let parsed = parse_local_oauth_url(target)?;
    match parsed.path() {
        "/oauth-callback" => {
            let params = parsed
                .query_pairs()
                .into_owned()
                .collect::<HashMap<String, String>>();
            if let Some(error) = params.get("error") {
                let message = params
                    .get("error_description")
                    .filter(|value| !value.trim().is_empty())
                    .cloned()
                    .unwrap_or_else(|| error.clone());
                write_html_response(stream, 400, openai_login_error_html(&message)).await?;
                return Ok(Some(Err(anyhow::anyhow!(message))));
            }
            if params.get("state").map(String::as_str) != Some(expected_state) {
                write_html_response(stream, 400, openai_login_error_html("State mismatch")).await?;
                return Ok(Some(Err(anyhow::anyhow!("State mismatch"))));
            }
            let Some(code) = params.get("code").filter(|value| !value.is_empty()) else {
                write_html_response(
                    stream,
                    400,
                    openai_login_error_html("Missing authorization code"),
                )
                .await?;
                return Ok(Some(Err(anyhow::anyhow!("Missing authorization code"))));
            };

            match exchange_google_oauth_code(http, code, redirect_uri, pkce).await {
                Ok(_) => {
                    write_html_response(stream, 200, google_login_success_html()).await?;
                    Ok(Some(Ok(())))
                }
                Err(err) => {
                    let message = err.to_string();
                    write_html_response(stream, 500, openai_login_error_html(&message)).await?;
                    Ok(Some(Err(anyhow::anyhow!(message))))
                }
            }
        }
        "/cancel" => {
            write_http_response(stream, 200, "OK", "Login canceled").await?;
            Ok(Some(Err(anyhow::anyhow!("Login canceled"))))
        }
        _ => {
            write_http_response(stream, 404, "Not Found", "Not Found").await?;
            Ok(None)
        }
    }
}

pub(super) fn parse_local_oauth_url(target: &str) -> Result<url::Url> {
    if target.starts_with('/') {
        url::Url::parse(&format!("http://localhost{target}")).context("invalid OAuth callback URL")
    } else {
        url::Url::parse(target).context("invalid OAuth callback URL")
    }
}

pub(super) async fn write_http_response(
    stream: &mut tokio::net::TcpStream,
    status: u16,
    reason: &str,
    body: &str,
) -> Result<()> {
    write_response(stream, status, reason, "text/plain; charset=utf-8", body).await
}

pub(super) async fn write_html_response(
    stream: &mut tokio::net::TcpStream,
    status: u16,
    body: String,
) -> Result<()> {
    let reason = if status < 400 { "OK" } else { "Error" };
    write_response(stream, status, reason, "text/html; charset=utf-8", &body).await
}

pub(super) async fn write_response(
    stream: &mut tokio::net::TcpStream,
    status: u16,
    reason: &str,
    content_type: &str,
    body: &str,
) -> Result<()> {
    let response = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream
        .write_all(response.as_bytes())
        .await
        .context("OAuth callback write failed")
}

pub(super) fn openai_login_success_html() -> String {
    r#"<!doctype html>
<html>
  <head>
    <meta charset="utf-8">
    <title>Daedalus connected</title>
    <style>
      body{margin:0;min-height:100vh;display:grid;place-items:center;background:#0a0b0d;color:#f4f4f5;font:15px -apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif}
      main{max-width:420px;padding:32px;text-align:center}
      h1{font-size:22px;margin:0 0 10px}
      p{margin:0;color:#a1a1aa;line-height:1.5}
    </style>
  </head>
  <body><main><h1>OpenAI is connected</h1><p>You can close this tab and return to Daedalus.</p></main></body>
</html>"#
        .to_string()
}

pub(super) fn anthropic_login_success_html() -> String {
    r#"<!doctype html>
<html>
  <head>
    <meta charset="utf-8">
    <title>Daedalus connected</title>
    <style>
      body{margin:0;min-height:100vh;display:grid;place-items:center;background:#0a0b0d;color:#f4f4f5;font:15px -apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif}
      main{max-width:420px;padding:32px;text-align:center}
      h1{font-size:22px;margin:0 0 10px}
      p{margin:0;color:#a1a1aa;line-height:1.5}
    </style>
  </head>
  <body><main><h1>Anthropic is connected</h1><p>You can close this tab and return to Daedalus.</p></main></body>
</html>"#
        .to_string()
}

pub(super) fn google_login_success_html() -> String {
    r#"<!doctype html>
<html>
  <head>
    <meta charset="utf-8">
    <title>Daedalus connected</title>
    <style>
      body{margin:0;min-height:100vh;display:grid;place-items:center;background:#0a0b0d;color:#f4f4f5;font:15px -apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif}
      main{max-width:420px;padding:32px;text-align:center}
      h1{font-size:22px;margin:0 0 10px}
      p{margin:0;color:#a1a1aa;line-height:1.5}
    </style>
  </head>
  <body><main><h1>Google is connected</h1><p>You can close this tab and return to Daedalus.</p></main></body>
</html>"#
        .to_string()
}

pub(super) fn openai_login_error_html(message: &str) -> String {
    let escaped = html_escape(message);
    format!(
        r#"<!doctype html>
<html>
  <head>
    <meta charset="utf-8">
    <title>Daedalus connection failed</title>
    <style>
      body{{margin:0;min-height:100vh;display:grid;place-items:center;background:#0a0b0d;color:#f4f4f5;font:15px -apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif}}
      main{{max-width:480px;padding:32px;text-align:center}}
      h1{{font-size:22px;margin:0 0 10px}}
      p{{margin:0;color:#a1a1aa;line-height:1.5;overflow-wrap:anywhere}}
    </style>
  </head>
  <body><main><h1>Connection failed</h1><p>{escaped}</p></main></body>
</html>"#
    )
}

pub(super) fn html_escape(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

#[tauri::command]
pub(super) async fn get_openai_provider_status(
    state: State<'_, DesktopState>,
) -> std::result::Result<OpenAiProviderStatus, String> {
    let mut active_login = state.openai_login.lock().await;
    let attempt = active_login.clone();
    if let Some(attempt) = attempt {
        let outcome = attempt
            .outcome
            .lock()
            .map_err(|_| "login state is unavailable".to_string())?
            .clone();

        if let Some(outcome) = outcome {
            *active_login = None;
            let auth = load_default_auth_status().map_err(error_to_string)?;
            if outcome.success {
                return Ok(openai_provider_status_from_auth(
                    auth,
                    "connected",
                    None,
                    None,
                ));
            }
            return Ok(openai_provider_status_from_auth(
                auth,
                "error",
                None,
                outcome.error,
            ));
        }

        let auth = load_default_auth_status().map_err(error_to_string)?;
        return Ok(openai_provider_status_from_auth(
            auth,
            "connecting",
            Some(attempt.id),
            None,
        ));
    }

    let auth = load_default_auth_status().map_err(error_to_string)?;
    let state = if auth.connected {
        "connected"
    } else {
        "disconnected"
    };
    Ok(openai_provider_status_from_auth(auth, state, None, None))
}

#[tauri::command]
pub(super) async fn start_openai_oauth_login(
    state: State<'_, DesktopState>,
) -> std::result::Result<StartOpenAiLoginOutput, String> {
    if let Some(existing) = state.openai_login.lock().await.take() {
        existing.cancel.notify_one();
    }

    let listener = bind_openai_oauth_listener()
        .await
        .map_err(error_to_string)?;
    let port = listener.local_addr().map_err(error_to_string)?.port();
    let redirect_uri = format!("http://localhost:{port}/auth/callback");
    let pkce = generate_pkce();
    let oauth_state = generate_state();
    let auth_url = oauth_authorize_url(&redirect_uri, &pkce, &oauth_state);
    let login_id = generate_state();
    let cancel = Arc::new(Notify::new());
    let outcome = Arc::new(StdMutex::new(None));

    {
        let mut active_login = state.openai_login.lock().await;
        *active_login = Some(OpenAiLoginAttempt {
            id: login_id.clone(),
            cancel: cancel.clone(),
            outcome: outcome.clone(),
        });
    }

    let providers = state.providers.clone();
    tauri::async_runtime::spawn(async move {
        let result =
            run_openai_oauth_server(listener, redirect_uri, oauth_state, pkce, cancel).await;
        let login_outcome = match result {
            Ok(()) => match install_openai_provider(&providers) {
                Ok(()) => OpenAiLoginOutcome {
                    success: true,
                    error: None,
                },
                Err(err) => OpenAiLoginOutcome {
                    success: false,
                    error: Some(err),
                },
            },
            Err(err) => OpenAiLoginOutcome {
                success: false,
                error: Some(err.to_string()),
            },
        };
        if let Ok(mut slot) = outcome.lock() {
            *slot = Some(login_outcome);
        }
    });

    Ok(StartOpenAiLoginOutput { login_id, auth_url })
}

#[tauri::command]
pub(super) async fn cancel_openai_oauth_login(
    state: State<'_, DesktopState>,
) -> std::result::Result<OpenAiProviderStatus, String> {
    if let Some(attempt) = state.openai_login.lock().await.take() {
        attempt.cancel.notify_one();
    }
    let auth = load_default_auth_status().map_err(error_to_string)?;
    let state = if auth.connected {
        "connected"
    } else {
        "disconnected"
    };
    Ok(openai_provider_status_from_auth(auth, state, None, None))
}

#[tauri::command]
pub(super) async fn disconnect_openai_provider(
    state: State<'_, DesktopState>,
) -> std::result::Result<OpenAiProviderStatus, String> {
    if let Some(attempt) = state.openai_login.lock().await.take() {
        attempt.cancel.notify_one();
    }
    cancel_active_turns_for_provider(&state, "openai").await;
    delete_default_auth().map_err(error_to_string)?;
    remove_openai_provider(&state.providers)?;
    let mut tool_settings = state.store.load_tool_settings().map_err(error_to_string)?;
    if tool_settings.openai_image_use_subscription {
        tool_settings.openai_image_use_subscription = false;
        state
            .store
            .save_tool_settings(&tool_settings)
            .map_err(error_to_string)?;
    }
    Ok(openai_provider_status_from_auth(
        OpenAiAuthStatus::disconnected(),
        "disconnected",
        None,
        None,
    ))
}

#[tauri::command]
pub(super) async fn get_anthropic_provider_status(
    state: State<'_, DesktopState>,
) -> std::result::Result<AnthropicProviderStatus, String> {
    let mut active_login = state.anthropic_login.lock().await;
    let attempt = active_login.clone();
    if let Some(attempt) = attempt {
        let outcome = attempt
            .outcome
            .lock()
            .map_err(|_| "login state is unavailable".to_string())?
            .clone();

        if let Some(outcome) = outcome {
            *active_login = None;
            let auth = load_default_anthropic_auth_status().map_err(error_to_string)?;
            if outcome.success {
                return Ok(anthropic_provider_status_from_auth(
                    auth,
                    "connected",
                    None,
                    None,
                ));
            }
            return Ok(anthropic_provider_status_from_auth(
                auth,
                "error",
                None,
                outcome.error,
            ));
        }

        let auth = load_default_anthropic_auth_status().map_err(error_to_string)?;
        return Ok(anthropic_provider_status_from_auth(
            auth,
            "connecting",
            Some(attempt.id),
            None,
        ));
    }

    let auth = load_default_anthropic_auth_status().map_err(error_to_string)?;
    let state = if auth.connected {
        "connected"
    } else {
        "disconnected"
    };
    Ok(anthropic_provider_status_from_auth(auth, state, None, None))
}

#[tauri::command]
pub(super) async fn start_anthropic_oauth_login(
    state: State<'_, DesktopState>,
) -> std::result::Result<StartAnthropicLoginOutput, String> {
    if let Some(existing) = state.anthropic_login.lock().await.take() {
        existing.cancel.notify_one();
    }

    let listener = bind_anthropic_oauth_listener()
        .await
        .map_err(error_to_string)?;
    let port = listener.local_addr().map_err(error_to_string)?.port();
    let redirect_uri = format!("http://localhost:{port}/callback");
    let pkce = generate_anthropic_pkce();
    let oauth_state = pkce.code_verifier.clone();
    let auth_url = anthropic_oauth_authorize_url(&redirect_uri, &pkce, &oauth_state);
    let login_id = generate_anthropic_state();
    let cancel = Arc::new(Notify::new());
    let outcome = Arc::new(StdMutex::new(None));

    {
        let mut active_login = state.anthropic_login.lock().await;
        *active_login = Some(AnthropicLoginAttempt {
            id: login_id.clone(),
            cancel: cancel.clone(),
            outcome: outcome.clone(),
        });
    }

    let providers = state.providers.clone();
    tauri::async_runtime::spawn(async move {
        let result =
            run_anthropic_oauth_server(listener, redirect_uri, oauth_state, pkce, cancel).await;
        let login_outcome = match result {
            Ok(()) => match install_anthropic_provider(&providers) {
                Ok(()) => AnthropicLoginOutcome {
                    success: true,
                    error: None,
                },
                Err(err) => AnthropicLoginOutcome {
                    success: false,
                    error: Some(err),
                },
            },
            Err(err) => AnthropicLoginOutcome {
                success: false,
                error: Some(err.to_string()),
            },
        };
        if let Ok(mut slot) = outcome.lock() {
            *slot = Some(login_outcome);
        }
    });

    Ok(StartAnthropicLoginOutput { login_id, auth_url })
}

#[tauri::command]
pub(super) async fn cancel_anthropic_oauth_login(
    state: State<'_, DesktopState>,
) -> std::result::Result<AnthropicProviderStatus, String> {
    if let Some(attempt) = state.anthropic_login.lock().await.take() {
        attempt.cancel.notify_one();
    }
    let auth = load_default_anthropic_auth_status().map_err(error_to_string)?;
    let state = if auth.connected {
        "connected"
    } else {
        "disconnected"
    };
    Ok(anthropic_provider_status_from_auth(auth, state, None, None))
}

#[tauri::command]
pub(super) async fn disconnect_anthropic_provider(
    state: State<'_, DesktopState>,
) -> std::result::Result<AnthropicProviderStatus, String> {
    if let Some(attempt) = state.anthropic_login.lock().await.take() {
        attempt.cancel.notify_one();
    }
    cancel_active_turns_for_provider(&state, "anthropic").await;
    delete_default_anthropic_auth().map_err(error_to_string)?;
    remove_anthropic_provider(&state.providers)?;
    Ok(anthropic_provider_status_from_auth(
        AnthropicAuthStatus::disconnected(),
        "disconnected",
        None,
        None,
    ))
}

#[tauri::command]
pub(super) async fn get_google_provider_status(
    state: State<'_, DesktopState>,
) -> std::result::Result<GoogleProviderStatus, String> {
    let mut active_login = state.google_login.lock().await;
    let attempt = active_login.clone();
    if let Some(attempt) = attempt {
        let outcome = attempt
            .outcome
            .lock()
            .map_err(|_| "login state is unavailable".to_string())?
            .clone();

        if let Some(outcome) = outcome {
            *active_login = None;
            let auth = load_default_google_auth_status().map_err(error_to_string)?;
            if outcome.success {
                return Ok(google_provider_status_from_auth(
                    auth,
                    "connected",
                    None,
                    None,
                ));
            }
            return Ok(google_provider_status_from_auth(
                auth,
                "error",
                None,
                outcome.error,
            ));
        }

        let auth = load_default_google_auth_status().map_err(error_to_string)?;
        return Ok(google_provider_status_from_auth(
            auth,
            "connecting",
            Some(attempt.id),
            None,
        ));
    }

    let auth = load_default_google_auth_status().map_err(error_to_string)?;
    let state = if auth.connected {
        "connected"
    } else {
        "disconnected"
    };
    Ok(google_provider_status_from_auth(auth, state, None, None))
}

#[tauri::command]
pub(super) async fn start_google_oauth_login(
    state: State<'_, DesktopState>,
) -> std::result::Result<StartGoogleLoginOutput, String> {
    if let Some(existing) = state.google_login.lock().await.take() {
        existing.cancel.notify_one();
    }

    let listener = bind_google_oauth_listener()
        .await
        .map_err(error_to_string)?;
    let port = listener.local_addr().map_err(error_to_string)?.port();
    // Antigravity OAuth client whitelists this exact redirect URI.
    let _ = port;
    let redirect_uri = "http://localhost:51121/oauth-callback".to_string();
    let pkce = generate_google_pkce();
    let oauth_state = generate_google_state();
    let auth_url = google_oauth_authorize_url(&redirect_uri, &pkce, &oauth_state);
    let login_id = generate_google_state();
    let cancel = Arc::new(Notify::new());
    let outcome = Arc::new(StdMutex::new(None));

    {
        let mut active_login = state.google_login.lock().await;
        *active_login = Some(GoogleLoginAttempt {
            id: login_id.clone(),
            cancel: cancel.clone(),
            outcome: outcome.clone(),
        });
    }

    let providers = state.providers.clone();
    tauri::async_runtime::spawn(async move {
        let result =
            run_google_oauth_server(listener, redirect_uri, oauth_state, pkce, cancel).await;
        let login_outcome = match result {
            Ok(()) => match install_google_provider(&providers) {
                Ok(()) => GoogleLoginOutcome {
                    success: true,
                    error: None,
                },
                Err(err) => GoogleLoginOutcome {
                    success: false,
                    error: Some(err),
                },
            },
            Err(err) => GoogleLoginOutcome {
                success: false,
                error: Some(err.to_string()),
            },
        };
        if let Ok(mut slot) = outcome.lock() {
            *slot = Some(login_outcome);
        }
    });

    Ok(StartGoogleLoginOutput { login_id, auth_url })
}

#[tauri::command]
pub(super) async fn cancel_google_oauth_login(
    state: State<'_, DesktopState>,
) -> std::result::Result<GoogleProviderStatus, String> {
    if let Some(attempt) = state.google_login.lock().await.take() {
        attempt.cancel.notify_one();
    }
    let auth = load_default_google_auth_status().map_err(error_to_string)?;
    let state = if auth.connected {
        "connected"
    } else {
        "disconnected"
    };
    Ok(google_provider_status_from_auth(auth, state, None, None))
}

#[tauri::command]
pub(super) async fn disconnect_google_provider(
    state: State<'_, DesktopState>,
) -> std::result::Result<GoogleProviderStatus, String> {
    if let Some(attempt) = state.google_login.lock().await.take() {
        attempt.cancel.notify_one();
    }
    cancel_active_turns_for_provider(&state, "google").await;
    delete_default_google_auth().map_err(error_to_string)?;
    remove_google_provider(&state.providers)?;
    Ok(google_provider_status_from_auth(
        GoogleAuthStatus::disconnected(),
        "disconnected",
        None,
        None,
    ))
}

#[tauri::command]
pub(super) async fn get_kimi_provider_status(
    state: State<'_, DesktopState>,
) -> std::result::Result<KimiProviderStatus, String> {
    let mut active_login = state.kimi_login.lock().await;
    let attempt = active_login.clone();
    if let Some(attempt) = attempt {
        let outcome = attempt
            .outcome
            .lock()
            .map_err(|_| "login state is unavailable".to_string())?
            .clone();

        if let Some(outcome) = outcome {
            *active_login = None;
            let auth = load_default_kimi_auth_status().map_err(error_to_string)?;
            if outcome.success {
                return Ok(kimi_provider_status_from_auth(
                    auth,
                    "connected",
                    None,
                    None,
                ));
            }
            return Ok(kimi_provider_status_from_auth(
                auth,
                "error",
                None,
                outcome.error,
            ));
        }

        let auth = load_default_kimi_auth_status().map_err(error_to_string)?;
        return Ok(kimi_provider_status_from_auth(
            auth,
            "connecting",
            Some(attempt.id),
            None,
        ));
    }

    let auth = load_default_kimi_auth_status().map_err(error_to_string)?;
    let state = if auth.connected {
        "connected"
    } else {
        "disconnected"
    };
    Ok(kimi_provider_status_from_auth(auth, state, None, None))
}

#[tauri::command]
pub(super) async fn start_kimi_oauth_login(
    state: State<'_, DesktopState>,
) -> std::result::Result<StartKimiLoginOutput, String> {
    if let Some(existing) = state.kimi_login.lock().await.take() {
        existing.cancel.notify_one();
    }

    let http = reqwest::Client::builder()
        .user_agent("daedalus/0.1")
        .build()
        .map_err(error_to_string)?;
    let auth = request_kimi_device_authorization(&http)
        .await
        .map_err(error_to_string)?;
    let login_id = generate_kimi_state();
    let auth_url = auth.verification_uri_complete.clone();
    let user_code = auth.user_code.clone();
    let cancel = Arc::new(Notify::new());
    let outcome = Arc::new(StdMutex::new(None));

    {
        let mut active_login = state.kimi_login.lock().await;
        *active_login = Some(KimiLoginAttempt {
            id: login_id.clone(),
            cancel: cancel.clone(),
            outcome: outcome.clone(),
        });
    }

    let providers = state.providers.clone();
    tauri::async_runtime::spawn(async move {
        let result = run_kimi_device_login(http, auth, cancel).await;
        let login_outcome = match result {
            Ok(()) => match install_kimi_provider(&providers) {
                Ok(()) => KimiLoginOutcome {
                    success: true,
                    error: None,
                },
                Err(err) => KimiLoginOutcome {
                    success: false,
                    error: Some(err),
                },
            },
            Err(err) => KimiLoginOutcome {
                success: false,
                error: Some(err.to_string()),
            },
        };
        if let Ok(mut slot) = outcome.lock() {
            *slot = Some(login_outcome);
        }
    });

    Ok(StartKimiLoginOutput {
        login_id,
        auth_url,
        user_code,
    })
}

pub(super) async fn run_kimi_device_login(
    http: reqwest::Client,
    auth: KimiDeviceAuthorization,
    cancel: Arc<Notify>,
) -> Result<()> {
    tokio::select! {
        _ = cancel.notified() => {
            anyhow::bail!("Login canceled");
        }
        result = wait_for_kimi_device_token(&http, &auth) => {
            result.map(|_| ()).map_err(|err| anyhow::anyhow!(err.to_string()))
        }
    }
}

#[tauri::command]
pub(super) async fn cancel_kimi_oauth_login(
    state: State<'_, DesktopState>,
) -> std::result::Result<KimiProviderStatus, String> {
    if let Some(attempt) = state.kimi_login.lock().await.take() {
        attempt.cancel.notify_one();
    }
    let auth = load_default_kimi_auth_status().map_err(error_to_string)?;
    let state = if auth.connected {
        "connected"
    } else {
        "disconnected"
    };
    Ok(kimi_provider_status_from_auth(auth, state, None, None))
}

#[tauri::command]
pub(super) async fn disconnect_kimi_provider(
    state: State<'_, DesktopState>,
) -> std::result::Result<KimiProviderStatus, String> {
    if let Some(attempt) = state.kimi_login.lock().await.take() {
        attempt.cancel.notify_one();
    }
    cancel_active_turns_for_provider(&state, "kimi").await;
    delete_default_kimi_auth().map_err(error_to_string)?;
    remove_kimi_provider(&state.providers)?;
    Ok(kimi_provider_status_from_auth(
        KimiAuthStatus::disconnected(),
        "disconnected",
        None,
        None,
    ))
}

#[tauri::command]
pub(super) async fn get_openrouter_provider_status(
    state: State<'_, DesktopState>,
) -> std::result::Result<OpenRouterProviderStatus, String> {
    let model_count = state
        .store
        .load_openrouter_models()
        .map_err(error_to_string)?
        .len();
    let auth = load_default_openrouter_auth_status().map_err(error_to_string)?;
    let Some(api_key) = load_default_openrouter_api_key().map_err(error_to_string)? else {
        remove_openrouter_provider(&state.providers)?;
        return Ok(openrouter_provider_status_from_auth(
            auth,
            "disconnected",
            model_count,
            None,
        ));
    };

    match validate_openrouter_api_key_remote(&api_key).await {
        Ok(()) => {
            let auth = touch_default_openrouter_auth_validation().map_err(error_to_string)?;
            let models = state
                .store
                .load_openrouter_models()
                .map_err(error_to_string)?;
            install_openrouter_provider(&state.providers, &models)?;
            Ok(openrouter_provider_status_from_auth(
                auth,
                "connected",
                models.len(),
                None,
            ))
        }
        Err(err) => {
            remove_openrouter_provider(&state.providers)?;
            Ok(openrouter_provider_status_from_auth(
                auth,
                "error",
                model_count,
                Some(err.to_string()),
            ))
        }
    }
}

#[tauri::command]
pub(super) async fn validate_openrouter_api_key(
    state: State<'_, DesktopState>,
    input: ValidateOpenRouterApiKeyInput,
) -> std::result::Result<OpenRouterProviderStatus, String> {
    let api_key = input.api_key.trim().to_string();
    if api_key.is_empty() {
        return Ok(openrouter_provider_status_from_auth(
            OpenRouterAuthStatus::disconnected(),
            "disconnected",
            state
                .store
                .load_openrouter_models()
                .map_err(error_to_string)?
                .len(),
            None,
        ));
    }

    validate_openrouter_api_key_remote(&api_key)
        .await
        .map_err(error_to_string)?;
    let auth = save_default_openrouter_api_key(&api_key).map_err(error_to_string)?;
    let models = state
        .store
        .load_openrouter_models()
        .map_err(error_to_string)?;
    install_openrouter_provider(&state.providers, &models)?;
    Ok(openrouter_provider_status_from_auth(
        auth,
        "connected",
        models.len(),
        None,
    ))
}

#[tauri::command]
pub(super) async fn disconnect_openrouter_provider(
    state: State<'_, DesktopState>,
) -> std::result::Result<OpenRouterProviderStatus, String> {
    cancel_active_turns_for_provider(&state, OPENROUTER_PROVIDER_ID).await;
    delete_default_openrouter_auth().map_err(error_to_string)?;
    remove_openrouter_provider(&state.providers)?;
    let model_count = state
        .store
        .load_openrouter_models()
        .map_err(error_to_string)?
        .len();
    Ok(openrouter_provider_status_from_auth(
        OpenRouterAuthStatus::disconnected(),
        "disconnected",
        model_count,
        None,
    ))
}

#[tauri::command]
pub(super) fn list_openrouter_models(
    state: State<'_, DesktopState>,
) -> std::result::Result<Vec<OpenRouterModelRecord>, String> {
    state
        .store
        .load_openrouter_models()
        .map_err(error_to_string)
}

#[tauri::command]
pub(super) async fn search_openrouter_models(
    state: State<'_, DesktopState>,
    input: SearchOpenRouterModelsInput,
) -> std::result::Result<Vec<OpenRouterCatalogModel>, String> {
    let query = input.query.trim().to_ascii_lowercase();
    if query.is_empty() {
        return Ok(Vec::new());
    }
    let api_key = load_default_openrouter_api_key()
        .map_err(error_to_string)?
        .ok_or_else(|| "OpenRouter is not connected".to_string())?;
    let catalog = match fetch_openrouter_model_catalog(&api_key).await {
        Ok(catalog) => catalog,
        Err(err) => {
            if matches!(err, daedalus_core::AppError::Auth(_)) {
                remove_openrouter_provider(&state.providers)?;
            }
            return Err(error_to_string(err));
        }
    };
    let mut matches = catalog
        .into_iter()
        .filter(|model| {
            model.name.to_ascii_lowercase().contains(&query)
                || model.id.to_ascii_lowercase().contains(&query)
        })
        .collect::<Vec<_>>();
    matches.sort_by(|a, b| {
        a.name
            .to_ascii_lowercase()
            .cmp(&b.name.to_ascii_lowercase())
    });
    matches.truncate(20);
    Ok(matches)
}

#[tauri::command]
pub(super) fn add_openrouter_model(
    state: State<'_, DesktopState>,
    input: AddOpenRouterModelInput,
) -> std::result::Result<Vec<OpenRouterModelRecord>, String> {
    let model = OpenRouterModelRecord {
        id: input.model.id,
        name: input.model.name,
        context_window: input.model.context_window,
        max_output_tokens: input.model.max_output_tokens,
        supports_images: input.model.supports_images,
        supports_thinking: input.model.supports_thinking,
        supports_tools: input.model.supports_tools,
        added_at_ms: now_ms(),
    };
    let models = state
        .store
        .add_openrouter_model(model)
        .map_err(error_to_string)?;
    refresh_openrouter_provider_if_present(&state, &models)?;
    Ok(models)
}

#[tauri::command]
pub(super) fn remove_openrouter_model(
    state: State<'_, DesktopState>,
    input: RemoveOpenRouterModelInput,
) -> std::result::Result<Vec<OpenRouterModelRecord>, String> {
    let models = state
        .store
        .remove_openrouter_model(&input.id)
        .map_err(error_to_string)?;
    refresh_openrouter_provider_if_present(&state, &models)?;
    Ok(models)
}

pub(super) fn refresh_openrouter_provider_if_present(
    state: &DesktopState,
    models: &[OpenRouterModelRecord],
) -> std::result::Result<(), String> {
    let present = state
        .providers
        .lock()
        .map_err(|_| "provider registry is unavailable".to_string())?
        .contains_key(OPENROUTER_PROVIDER_ID);
    if present {
        install_openrouter_provider(&state.providers, models)?;
    }
    Ok(())
}

#[derive(Debug, Deserialize)]
struct OpenAiCompatibleModelsResponse {
    #[serde(default)]
    data: Vec<OpenAiCompatibleModelBody>,
}

#[derive(Debug, Deserialize)]
struct OpenAiCompatibleModelBody {
    id: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    context_length: Option<u32>,
    #[serde(default)]
    max_context_length: Option<u32>,
    #[serde(default)]
    context_window: Option<u32>,
    #[serde(default)]
    max_output_tokens: Option<u32>,
    #[serde(default)]
    max_completion_tokens: Option<u32>,
}

#[tauri::command]
pub(super) fn list_openai_compatible_providers(
    state: State<'_, DesktopState>,
) -> std::result::Result<Vec<OpenAiCompatibleProviderView>, String> {
    let providers = state
        .store
        .load_openai_compatible_providers()
        .map_err(error_to_string)?;
    Ok(openai_compatible_provider_views(&providers))
}

#[tauri::command]
pub(super) fn save_openai_compatible_provider(
    state: State<'_, DesktopState>,
    input: SaveOpenAiCompatibleProviderInput,
) -> std::result::Result<Vec<OpenAiCompatibleProviderView>, String> {
    let probe = OpenAiCompatibleProviderRecord {
        id: input.id.clone(),
        label: input.label.clone(),
        base_url: input.base_url.clone(),
        api_key: input.api_key.clone(),
        enabled: input.enabled,
        models: Vec::new(),
        updated_at_ms: now_ms(),
    }
    .normalized()
    .ok_or_else(|| "provider id and base URL are required".to_string())?;
    let existing = state
        .store
        .load_openai_compatible_providers()
        .map_err(error_to_string)?
        .into_iter()
        .find(|provider| provider.id == probe.id);
    let providers = state
        .store
        .upsert_openai_compatible_provider(openai_compatible_provider_from_input(input, existing))
        .map_err(error_to_string)?;
    if let Some(provider) = providers.iter().find(|provider| provider.id == probe.id) {
        refresh_openai_compatible_provider(&state, provider)?;
    }
    Ok(openai_compatible_provider_views(&providers))
}

#[tauri::command]
pub(super) async fn remove_openai_compatible_provider_command(
    state: State<'_, DesktopState>,
    input: RemoveOpenAiCompatibleProviderInput,
) -> std::result::Result<Vec<OpenAiCompatibleProviderView>, String> {
    cancel_active_turns_for_provider(&state, &input.id).await;
    remove_openai_compatible_provider(&state.providers, &input.id)?;
    let providers = state
        .store
        .remove_openai_compatible_provider(&input.id)
        .map_err(error_to_string)?;
    Ok(openai_compatible_provider_views(&providers))
}

#[tauri::command]
pub(super) async fn search_openai_compatible_models(
    state: State<'_, DesktopState>,
    input: SearchOpenAiCompatibleModelsInput,
) -> std::result::Result<Vec<OpenAiCompatibleModelSearchResult>, String> {
    let query = input.query.trim().to_ascii_lowercase();
    let providers = state
        .store
        .load_openai_compatible_providers()
        .map_err(error_to_string)?;
    let provider = providers
        .iter()
        .find(|provider| provider.id == input.provider_id)
        .ok_or_else(|| "provider not found".to_string())?;
    let url = format!("{}/models", provider.base_url.trim_end_matches('/'));
    let http = reqwest::Client::builder()
        .user_agent("daedalus/0.1")
        .build()
        .map_err(error_to_string)?;
    let mut request = http.get(url).header("accept", "application/json");
    if !provider.api_key.trim().is_empty() {
        request = request.bearer_auth(provider.api_key.trim());
    }
    let response = request.send().await.map_err(error_to_string)?;
    if !response.status().is_success() {
        return Err(error_to_string(
            read_openai_compatible_http_error(response).await,
        ));
    }
    let body: OpenAiCompatibleModelsResponse = response.json().await.map_err(error_to_string)?;
    let mut models = body
        .data
        .into_iter()
        .filter(|model| {
            query.is_empty()
                || model.id.to_ascii_lowercase().contains(&query)
                || model
                    .name
                    .as_deref()
                    .unwrap_or_default()
                    .to_ascii_lowercase()
                    .contains(&query)
        })
        .map(openai_compatible_search_result_from_body)
        .collect::<Vec<_>>();
    models.sort_by(|a, b| {
        a.name
            .to_ascii_lowercase()
            .cmp(&b.name.to_ascii_lowercase())
    });
    models.truncate(50);
    Ok(models)
}

#[tauri::command]
pub(super) fn add_openai_compatible_model(
    state: State<'_, DesktopState>,
    input: AddOpenAiCompatibleModelInput,
) -> std::result::Result<Vec<OpenAiCompatibleProviderView>, String> {
    let providers = state
        .store
        .upsert_openai_compatible_model(
            &input.provider_id,
            openai_compatible_model_from_input(input.model),
        )
        .map_err(error_to_string)?;
    if let Some(provider) = providers
        .iter()
        .find(|provider| provider.id == input.provider_id)
    {
        refresh_openai_compatible_provider(&state, provider)?;
    }
    Ok(openai_compatible_provider_views(&providers))
}

#[tauri::command]
pub(super) fn remove_openai_compatible_model(
    state: State<'_, DesktopState>,
    input: RemoveOpenAiCompatibleModelInput,
) -> std::result::Result<Vec<OpenAiCompatibleProviderView>, String> {
    let providers = state
        .store
        .remove_openai_compatible_model(&input.provider_id, &input.id)
        .map_err(error_to_string)?;
    if let Some(provider) = providers
        .iter()
        .find(|provider| provider.id == input.provider_id)
    {
        refresh_openai_compatible_provider(&state, provider)?;
    }
    Ok(openai_compatible_provider_views(&providers))
}

fn openai_compatible_search_result_from_body(
    body: OpenAiCompatibleModelBody,
) -> OpenAiCompatibleModelSearchResult {
    let context_window = body
        .context_window
        .or(body.context_length)
        .or(body.max_context_length)
        .unwrap_or(128_000)
        .max(1);
    let max_output_tokens = body
        .max_output_tokens
        .or(body.max_completion_tokens)
        .unwrap_or_else(|| context_window.min(16_384))
        .max(1)
        .min(context_window);
    let name = body
        .name
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| body.id.clone());
    OpenAiCompatibleModelSearchResult {
        id: body.id,
        name,
        context_window,
        max_output_tokens,
        supports_images: false,
        supports_thinking: false,
        supports_tools: true,
    }
}

async fn read_openai_compatible_http_error(response: reqwest::Response) -> daedalus_core::AppError {
    let status = response.status();
    let body = response.text().await.unwrap_or_default();
    let message = body.trim();
    if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
        daedalus_core::AppError::Auth(if message.is_empty() {
            "API key is invalid or expired".into()
        } else {
            message.to_string()
        })
    } else if status.is_client_error() {
        daedalus_core::AppError::InvalidRequest(if message.is_empty() {
            format!("HTTP {status}")
        } else {
            message.to_string()
        })
    } else {
        daedalus_core::AppError::Provider(if message.is_empty() {
            format!("HTTP {status}")
        } else {
            format!("HTTP {status}: {message}")
        })
    }
}

pub(super) async fn cancel_active_turns_for_provider(state: &DesktopState, provider_id: &str) {
    let active = state
        .active_turns
        .lock()
        .await
        .iter()
        .map(|(conversation_id, cancel)| (conversation_id.clone(), cancel.clone()))
        .collect::<Vec<_>>();
    for (conversation_id, cancel) in active {
        match state.store.load_conversation_model_by_id(&conversation_id) {
            Ok(Some(model)) if model.provider == provider_id => {
                cancel.cancel_all();
            }
            Ok(_) => {}
            Err(err) => {
                tracing::warn!(conversation_id, error = %err, "unable to inspect active turn model before provider disconnect");
            }
        }
    }
}
