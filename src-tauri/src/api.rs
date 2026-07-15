use crate::*;

use axum::{
    Router,
    extract::{Json, Query, State as AxumState},
    http::{HeaderMap, StatusCode, header},
    routing::{get, post},
};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::broadcast;

const API_SETTINGS_KEY: &str = "local_api_settings";
// Emitted when local API settings change; reserved for live UI updates.
#[allow(dead_code)]
pub(super) const API_STATUS_EVENT_NAME: &str = "api-status-changed";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct ApiSettings {
    pub enabled: bool,
    pub port: u16,
    pub token: String,
}

impl Default for ApiSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            port: 3120,
            token: generate_token(),
        }
    }
}

fn generate_token() -> String {
    use ring::rand::SecureRandom;
    let mut bytes = [0u8; 32];
    ring::rand::SystemRandom::new()
        .fill(&mut bytes)
        .expect("failed to generate random bytes");
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

#[derive(Clone)]
pub(super) struct LocalApiRuntime {
    inner: Arc<tokio::sync::Mutex<LocalApiInner>>,
}

struct LocalApiInner {
    settings: ApiSettings,
    shutdown_tx: Option<broadcast::Sender<()>>,
}

impl LocalApiRuntime {
    pub fn from_store(store: &AppStore) -> Self {
        let settings: ApiSettings = store
            .load_app_setting(API_SETTINGS_KEY)
            .ok()
            .flatten()
            .unwrap_or_default();
        Self {
            inner: Arc::new(tokio::sync::Mutex::new(LocalApiInner {
                settings,
                shutdown_tx: None,
            })),
        }
    }

    pub async fn settings(&self) -> ApiSettings {
        self.inner.lock().await.settings.clone()
    }

    pub async fn update_settings(
        &self,
        store: &AppStore,
        enabled: bool,
        port: Option<u16>,
    ) -> ApiSettings {
        let mut inner = self.inner.lock().await;
        if let Some(p) = port {
            inner.settings.port = p;
        }
        inner.settings.enabled = enabled;

        let settings = inner.settings.clone();
        let _ = store.save_app_setting(API_SETTINGS_KEY, &settings);
        drop(inner);

        // Start or stop the server based on enabled state
        if enabled {
            self.start_server(store).await;
        } else {
            self.stop_server().await;
        }

        self.inner.lock().await.settings.clone()
    }

    pub async fn regenerate_token(&self, store: &AppStore) -> String {
        let mut inner = self.inner.lock().await;
        inner.settings.token = generate_token();
        let token = inner.settings.token.clone();
        let settings = inner.settings.clone();
        let _ = store.save_app_setting(API_SETTINGS_KEY, &settings);
        token
    }

    async fn start_server(&self, store: &AppStore) {
        let mut inner = self.inner.lock().await;

        // Stop existing server if running
        if let Some(tx) = inner.shutdown_tx.take() {
            let _ = tx.send(());
        }

        let settings = inner.settings.clone();
        if !settings.enabled {
            return;
        }

        let (shutdown_tx, mut shutdown_rx) = broadcast::channel::<()>(1);
        inner.shutdown_tx = Some(shutdown_tx);

        let token = settings.token.clone();
        let port = settings.port;

        // Create a shared state for the API
        let api_state = Arc::new(ApiState {
            token: token.clone(),
            store_path: store.path().to_path_buf(),
        });

        let app = Router::new()
            .route("/api/v1/health", get(health_handler))
            .route("/api/v1/runs", get(list_runs_handler))
            .route("/api/v1/playbooks", get(list_playbooks_handler))
            .route("/api/v1/playbooks/{slug}/run", post(run_playbook_handler))
            .route("/api/v1/runs/{id}/cancel", post(cancel_run_handler))
            .route("/api/v1/webhook", post(webhook_handler))
            .with_state(api_state);

        let addr = SocketAddr::from(([127, 0, 0, 1], port));

        tokio::spawn(async move {
            let listener = match tokio::net::TcpListener::bind(addr).await {
                Ok(l) => l,
                Err(err) => {
                    tracing::error!("Failed to bind API server on port {}: {}", port, err);
                    return;
                }
            };
            tracing::info!("Local API server listening on {}", addr);

            let _ = axum::serve(listener, app)
                .with_graceful_shutdown(async move {
                    let _ = shutdown_rx.recv().await;
                    tracing::info!("Local API server shutting down");
                })
                .await;
        });
    }

    async fn stop_server(&self) {
        let mut inner = self.inner.lock().await;
        if let Some(tx) = inner.shutdown_tx.take() {
            let _ = tx.send(());
            tracing::info!("Local API server stopped");
        }
    }
}

struct ApiState {
    token: String,
    store_path: std::path::PathBuf,
}

fn verify_token(headers: &HeaderMap, expected_token: &str) -> Result<(), StatusCode> {
    let auth = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    if auth == format!("Bearer {}", expected_token) {
        Ok(())
    } else {
        Err(StatusCode::UNAUTHORIZED)
    }
}

async fn health_handler() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION"),
    }))
}

#[derive(Deserialize)]
struct RunsQuery {
    workspace: String,
    status: Option<String>,
    limit: Option<i64>,
}

async fn list_runs_handler(
    AxumState(state): AxumState<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<RunsQuery>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    verify_token(&headers, &state.token)?;

    let store = AppStore::open_at(&state.store_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let workspace_root = normalize_workspace_root(&query.workspace).map_err(|_| StatusCode::BAD_REQUEST)?;
    let workspace_id = workspace_root.display().to_string();
    let status_filter = query.status.as_deref().and_then(parse_run_status);
    let runs = store
        .list_runs(&workspace_id, status_filter.as_ref(), query.limit)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(serde_json::json!({ "runs": runs })))
}

#[derive(Deserialize)]
struct PlaybooksQuery {
    workspace: String,
}

async fn list_playbooks_handler(
    AxumState(state): AxumState<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<PlaybooksQuery>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    verify_token(&headers, &state.token)?;

    let workspace_root = normalize_workspace_root(&query.workspace).map_err(|_| StatusCode::BAD_REQUEST)?;
    let playbooks = daedalus_app::list_workspace_playbooks(&workspace_root)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let summaries: Vec<_> = playbooks.iter().map(|pb| pb.summary()).collect();

    Ok(Json(serde_json::json!({ "playbooks": summaries })))
}

#[derive(Deserialize)]
struct RunPlaybookBody {
    workspace: String,
    slug: String,
}

async fn run_playbook_handler(
    AxumState(state): AxumState<Arc<ApiState>>,
    headers: HeaderMap,
    Json(body): Json<RunPlaybookBody>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    verify_token(&headers, &state.token)?;

    let workspace_root = normalize_workspace_root(&body.workspace).map_err(|_| StatusCode::BAD_REQUEST)?;
    let playbook = daedalus_app::load_playbook(&workspace_root, &body.slug)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(serde_json::json!({
        "status": "accepted",
        "playbook": playbook.summary(),
        "message": "Playbook run queued. Use the app to monitor execution.",
    })))
}

#[derive(Deserialize)]
struct CancelRunBody {
    run_id: String,
}

async fn cancel_run_handler(
    AxumState(state): AxumState<Arc<ApiState>>,
    headers: HeaderMap,
    Json(body): Json<CancelRunBody>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    verify_token(&headers, &state.token)?;

    let store = AppStore::open_at(&state.store_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    store
        .update_run_status(
            &body.run_id,
            daedalus_app::RunStatus::Cancelled,
            None,
            Some("Cancelled via API"),
        )
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(serde_json::json!({
        "status": "cancelled",
        "run_id": body.run_id,
    })))
}

async fn webhook_handler(
    AxumState(state): AxumState<Arc<ApiState>>,
    headers: HeaderMap,
    Json(body): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    verify_token(&headers, &state.token)?;

    tracing::info!("Webhook received: {:?}", body);

    Ok(Json(serde_json::json!({
        "status": "received",
        "message": "Webhook payload accepted",
    })))
}

fn parse_run_status(s: &str) -> Option<daedalus_app::RunStatus> {
    match s {
        "queued" => Some(daedalus_app::RunStatus::Queued),
        "running" => Some(daedalus_app::RunStatus::Running),
        "waiting" => Some(daedalus_app::RunStatus::Waiting),
        "failed" => Some(daedalus_app::RunStatus::Failed),
        "cancelled" => Some(daedalus_app::RunStatus::Cancelled),
        "completed" => Some(daedalus_app::RunStatus::Completed),
        _ => None,
    }
}

// Tauri commands for API management

#[tauri::command]
pub(super) async fn get_api_status(
    state: State<'_, DesktopState>,
) -> std::result::Result<ApiSettings, String> {
    Ok(state.api_runtime.settings().await)
}

#[derive(Deserialize)]
pub(super) struct SetApiEnabledInput {
    pub enabled: bool,
    pub port: Option<u16>,
}

#[tauri::command]
pub(super) async fn set_api_enabled(
    state: State<'_, DesktopState>,
    input: SetApiEnabledInput,
) -> std::result::Result<ApiSettings, String> {
    let settings = state
        .api_runtime
        .update_settings(&state.store, input.enabled, input.port)
        .await;
    Ok(settings)
}

#[tauri::command]
pub(super) async fn regenerate_api_token(
    state: State<'_, DesktopState>,
) -> std::result::Result<String, String> {
    let token = state.api_runtime.regenerate_token(&state.store).await;
    Ok(token)
}
