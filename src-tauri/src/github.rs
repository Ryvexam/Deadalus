use crate::*;

const GITHUB_SETTINGS_KEY: &str = "github_settings";
const GITHUB_API_BASE: &str = "https://api.github.com";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct GitHubSettings {
    pub connected: bool,
    pub token: String,
    pub username: String,
    pub selected_repo: String,
    #[serde(default)]
    pub webhook_secret: String,
}

impl Default for GitHubSettings {
    fn default() -> Self {
        Self {
            connected: false,
            token: String::new(),
            username: String::new(),
            selected_repo: String::new(),
            webhook_secret: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubRepo {
    pub full_name: String,
    pub name: String,
    pub owner: String,
    pub description: Option<String>,
    pub default_branch: String,
    pub private: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubPullRequest {
    pub number: u32,
    pub title: String,
    pub state: String,
    pub user: String,
    pub body: Option<String>,
    pub head_sha: String,
    pub base_branch: String,
    pub html_url: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubIssue {
    pub number: u32,
    pub title: String,
    pub state: String,
    pub user: String,
    pub body: Option<String>,
    pub labels: Vec<String>,
    pub html_url: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubCheckRun {
    pub id: u64,
    pub name: String,
    pub status: String,
    pub conclusion: Option<String>,
    pub head_sha: String,
    pub html_url: String,
    pub started_at: String,
    pub completed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct GitHubCommit {
    pub sha: String,
    pub message: String,
    pub author: String,
    pub date: String,
}

fn github_client(token: &str) -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent("Daedalus/0.1")
        .default_headers({
            let mut headers = reqwest::header::HeaderMap::new();
            if let Ok(val) = reqwest::header::HeaderValue::from_str(&format!("Bearer {}", token)) {
                headers.insert("Authorization", val);
            }
            headers.insert(
                "Accept",
                reqwest::header::HeaderValue::from_static("application/vnd.github+json"),
            );
            headers.insert(
                "X-GitHub-Api-Version",
                reqwest::header::HeaderValue::from_static("2022-11-28"),
            );
            headers
        })
        .build()
        .unwrap_or_default()
}

async fn github_get<T: serde::de::DeserializeOwned>(
    token: &str,
    path: &str,
) -> Result<T, String> {
    let client = github_client(token);
    let url = format!("{}{}", GITHUB_API_BASE, path);
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("GitHub request failed: {}", e))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("GitHub API error {}: {}", status, body));
    }

    resp.json::<T>()
        .await
        .map_err(|e| format!("Failed to parse GitHub response: {}", e))
}

async fn github_post(
    token: &str,
    path: &str,
    body: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let client = github_client(token);
    let url = format!("{}{}", GITHUB_API_BASE, path);
    let resp = client
        .post(&url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("GitHub request failed: {}", e))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("GitHub API error {}: {}", status, body));
    }

    resp.json::<serde_json::Value>()
        .await
        .map_err(|e| format!("Failed to parse GitHub response: {}", e))
}

pub async fn verify_token(token: &str) -> Result<String, String> {
    #[derive(Deserialize)]
    struct UserResponse {
        login: String,
    }
    let user: UserResponse = github_get(token, "/user").await?;
    Ok(user.login)
}

pub async fn list_repos(token: &str) -> Result<Vec<GitHubRepo>, String> {
    #[derive(Deserialize)]
    struct RepoResponse {
        full_name: String,
        name: String,
        owner: OwnerResponse,
        description: Option<String>,
        default_branch: String,
        private: bool,
    }
    #[derive(Deserialize)]
    struct OwnerResponse {
        login: String,
    }

    let repos: Vec<RepoResponse> = github_get(token, "/user/repos?sort=updated&per_page=50").await?;
    Ok(repos
        .into_iter()
        .map(|r| GitHubRepo {
            full_name: r.full_name,
            name: r.name,
            owner: r.owner.login,
            description: r.description,
            default_branch: r.default_branch,
            private: r.private,
        })
        .collect())
}

pub async fn list_pull_requests(
    token: &str,
    owner: &str,
    repo: &str,
    state: &str,
) -> Result<Vec<GitHubPullRequest>, String> {
    #[derive(Deserialize)]
    struct PrResponse {
        number: u32,
        title: String,
        state: String,
        user: UserResponse,
        body: Option<String>,
        head: HeadResponse,
        base: BaseResponse,
        html_url: String,
        created_at: String,
        updated_at: String,
    }
    #[derive(Deserialize)]
    struct UserResponse {
        login: String,
    }
    #[derive(Deserialize)]
    struct HeadResponse {
        sha: String,
    }
    #[derive(Deserialize)]
    struct BaseResponse {
        #[serde(rename = "ref")]
        ref_name: String,
    }

    let path = format!("/repos/{}/{}/pulls?state={}&per_page=30", owner, repo, state);
    let prs: Vec<PrResponse> = github_get(token, &path).await?;
    Ok(prs
        .into_iter()
        .map(|pr| GitHubPullRequest {
            number: pr.number,
            title: pr.title,
            state: pr.state,
            user: pr.user.login,
            body: pr.body,
            head_sha: pr.head.sha,
            base_branch: pr.base.ref_name,
            html_url: pr.html_url,
            created_at: pr.created_at,
            updated_at: pr.updated_at,
        })
        .collect())
}

pub async fn list_issues(
    token: &str,
    owner: &str,
    repo: &str,
    state: &str,
) -> Result<Vec<GitHubIssue>, String> {
    #[derive(Deserialize)]
    struct IssueResponse {
        number: u32,
        title: String,
        state: String,
        user: UserResponse,
        body: Option<String>,
        labels: Vec<LabelResponse>,
        html_url: String,
        created_at: String,
        updated_at: String,
    }
    #[derive(Deserialize)]
    struct UserResponse {
        login: String,
    }
    #[derive(Deserialize)]
    struct LabelResponse {
        name: String,
    }

    let path = format!("/repos/{}/{}/issues?state={}&per_page=30", owner, repo, state);
    let issues: Vec<IssueResponse> = github_get(token, &path).await?;
    Ok(issues
        .into_iter()
        .map(|i| GitHubIssue {
            number: i.number,
            title: i.title,
            state: i.state,
            user: i.user.login,
            body: i.body,
            labels: i.labels.into_iter().map(|l| l.name).collect(),
            html_url: i.html_url,
            created_at: i.created_at,
            updated_at: i.updated_at,
        })
        .collect())
}

pub async fn list_check_runs(
    token: &str,
    owner: &str,
    repo: &str,
    ref_sha: &str,
) -> Result<Vec<GitHubCheckRun>, String> {
    #[derive(Deserialize)]
    struct ChecksResponse {
        check_runs: Vec<CheckRunResponse>,
    }
    #[derive(Deserialize)]
    struct CheckRunResponse {
        id: u64,
        name: String,
        status: String,
        conclusion: Option<String>,
        head_sha: String,
        html_url: String,
        started_at: String,
        completed_at: Option<String>,
    }

    let path = format!(
        "/repos/{}/{}/commits/{}/check-runs",
        owner, repo, ref_sha
    );
    let resp: ChecksResponse = github_get(token, &path).await?;
    Ok(resp
        .check_runs
        .into_iter()
        .map(|cr| GitHubCheckRun {
            id: cr.id,
            name: cr.name,
            status: cr.status,
            conclusion: cr.conclusion,
            head_sha: cr.head_sha,
            html_url: cr.html_url,
            started_at: cr.started_at,
            completed_at: cr.completed_at,
        })
        .collect())
}

// Reserved for an upcoming commits view; not wired to a command yet.
#[allow(dead_code)]
pub async fn list_commits(
    token: &str,
    owner: &str,
    repo: &str,
    sha: &str,
) -> Result<Vec<GitHubCommit>, String> {
    #[derive(Deserialize)]
    struct CommitResponse {
        sha: String,
        commit: CommitDetailResponse,
    }
    #[derive(Deserialize)]
    struct CommitDetailResponse {
        message: String,
        author: AuthorResponse,
    }
    #[derive(Deserialize)]
    struct AuthorResponse {
        name: String,
        date: String,
    }

    let path = format!(
        "/repos/{}/{}/commits?sha={}&per_page=10",
        owner, repo, sha
    );
    let commits: Vec<CommitResponse> = github_get(token, &path).await?;
    Ok(commits
        .into_iter()
        .map(|c| GitHubCommit {
            sha: c.sha,
            message: c.commit.message,
            author: c.commit.author.name,
            date: c.commit.author.date,
        })
        .collect())
}

pub async fn create_pr_comment(
    token: &str,
    owner: &str,
    repo: &str,
    pr_number: u32,
    body: &str,
) -> Result<serde_json::Value, String> {
    let path = format!("/repos/{}/{}/issues/{}/comments", owner, repo, pr_number);
    github_post(
        token,
        &path,
        serde_json::json!({ "body": body }),
    )
    .await
}

pub async fn get_pull_request_files(
    token: &str,
    owner: &str,
    repo: &str,
    pr_number: u32,
) -> Result<Vec<String>, String> {
    #[derive(Deserialize)]
    struct FileResponse {
        filename: String,
    }

    let path = format!("/repos/{}/{}/pulls/{}/files?per_page=100", owner, repo, pr_number);
    let files: Vec<FileResponse> = github_get(token, &path).await?;
    Ok(files.into_iter().map(|f| f.filename).collect())
}

// --------------- Tauri commands ---------------

#[tauri::command]
pub(super) async fn get_github_status(
    state: State<'_, DesktopState>,
) -> std::result::Result<GitHubSettings, String> {
    let settings: GitHubSettings = state
        .store
        .load_app_setting(GITHUB_SETTINGS_KEY)
        .ok()
        .flatten()
        .unwrap_or_default();
    Ok(settings)
}

#[derive(Deserialize)]
pub(super) struct ConnectGitHubInput {
    pub token: String,
}

#[tauri::command]
pub(super) async fn connect_github(
    state: State<'_, DesktopState>,
    input: ConnectGitHubInput,
) -> std::result::Result<GitHubSettings, String> {
    let username = verify_token(&input.token).await?;

    let settings = GitHubSettings {
        connected: true,
        token: input.token,
        username,
        selected_repo: String::new(),
        webhook_secret: String::new(),
    };

    state
        .store
        .save_app_setting(GITHUB_SETTINGS_KEY, &settings)
        .map_err(|e| e.to_string())?;

    Ok(settings)
}

#[tauri::command]
pub(super) async fn disconnect_github(
    state: State<'_, DesktopState>,
) -> std::result::Result<GitHubSettings, String> {
    let settings = GitHubSettings::default();
    state
        .store
        .save_app_setting(GITHUB_SETTINGS_KEY, &settings)
        .map_err(|e| e.to_string())?;
    Ok(settings)
}

#[derive(Deserialize)]
pub(super) struct SelectRepoInput {
    pub repo: String,
}

#[tauri::command]
pub(super) async fn select_github_repo(
    state: State<'_, DesktopState>,
    input: SelectRepoInput,
) -> std::result::Result<GitHubSettings, String> {
    let mut settings: GitHubSettings = state
        .store
        .load_app_setting(GITHUB_SETTINGS_KEY)
        .ok()
        .flatten()
        .unwrap_or_default();
    settings.selected_repo = input.repo;
    state
        .store
        .save_app_setting(GITHUB_SETTINGS_KEY, &settings)
        .map_err(|e| e.to_string())?;
    Ok(settings)
}

#[derive(Serialize)]
pub(super) struct GitHubReposOutput {
    pub repos: Vec<GitHubRepo>,
}

#[tauri::command]
pub(super) async fn list_github_repos(
    state: State<'_, DesktopState>,
) -> std::result::Result<GitHubReposOutput, String> {
    let settings: GitHubSettings = state
        .store
        .load_app_setting(GITHUB_SETTINGS_KEY)
        .ok()
        .flatten()
        .unwrap_or_default();
    if !settings.connected {
        return Err("GitHub not connected".to_string());
    }
    let repos = list_repos(&settings.token).await?;
    Ok(GitHubReposOutput { repos })
}

#[derive(Deserialize)]
pub(super) struct ListPRsInput {
    pub state_filter: Option<String>,
}

#[derive(Serialize)]
pub(super) struct ListPRsOutput {
    pub pull_requests: Vec<GitHubPullRequest>,
}

#[tauri::command]
pub(super) async fn list_github_prs(
    state: State<'_, DesktopState>,
    input: ListPRsInput,
) -> std::result::Result<ListPRsOutput, String> {
    let settings: GitHubSettings = state
        .store
        .load_app_setting(GITHUB_SETTINGS_KEY)
        .ok()
        .flatten()
        .unwrap_or_default();
    if !settings.connected || settings.selected_repo.is_empty() {
        return Err("GitHub not connected or no repo selected".to_string());
    }
    let parts: Vec<&str> = settings.selected_repo.split('/').collect();
    if parts.len() != 2 {
        return Err("Invalid repo format".to_string());
    }
    let state_val = input.state_filter.as_deref().unwrap_or("open");
    let prs = list_pull_requests(&settings.token, parts[0], parts[1], state_val).await?;
    Ok(ListPRsOutput { pull_requests: prs })
}

#[derive(Deserialize)]
pub(super) struct ListIssuesInput {
    pub state_filter: Option<String>,
}

#[derive(Serialize)]
pub(super) struct ListIssuesOutput {
    pub issues: Vec<GitHubIssue>,
}

#[tauri::command]
pub(super) async fn list_github_issues(
    state: State<'_, DesktopState>,
    input: ListIssuesInput,
) -> std::result::Result<ListIssuesOutput, String> {
    let settings: GitHubSettings = state
        .store
        .load_app_setting(GITHUB_SETTINGS_KEY)
        .ok()
        .flatten()
        .unwrap_or_default();
    if !settings.connected || settings.selected_repo.is_empty() {
        return Err("GitHub not connected or no repo selected".to_string());
    }
    let parts: Vec<&str> = settings.selected_repo.split('/').collect();
    if parts.len() != 2 {
        return Err("Invalid repo format".to_string());
    }
    let state_val = input.state_filter.as_deref().unwrap_or("open");
    let issues = list_issues(&settings.token, parts[0], parts[1], state_val).await?;
    Ok(ListIssuesOutput { issues })
}

#[derive(Deserialize)]
pub(super) struct ListCheckRunsInput {
    pub sha: String,
}

#[derive(Serialize)]
pub(super) struct ListCheckRunsOutput {
    pub check_runs: Vec<GitHubCheckRun>,
}

#[tauri::command]
pub(super) async fn list_github_check_runs(
    state: State<'_, DesktopState>,
    input: ListCheckRunsInput,
) -> std::result::Result<ListCheckRunsOutput, String> {
    let settings: GitHubSettings = state
        .store
        .load_app_setting(GITHUB_SETTINGS_KEY)
        .ok()
        .flatten()
        .unwrap_or_default();
    if !settings.connected || settings.selected_repo.is_empty() {
        return Err("GitHub not connected or no repo selected".to_string());
    }
    let parts: Vec<&str> = settings.selected_repo.split('/').collect();
    if parts.len() != 2 {
        return Err("Invalid repo format".to_string());
    }
    let check_runs = list_check_runs(&settings.token, parts[0], parts[1], &input.sha).await?;
    Ok(ListCheckRunsOutput { check_runs })
}

#[derive(Deserialize)]
pub(super) struct CreatePRCommentInput {
    pub pr_number: u32,
    pub body: String,
}

#[tauri::command]
pub(super) async fn create_github_pr_comment(
    state: State<'_, DesktopState>,
    input: CreatePRCommentInput,
) -> std::result::Result<(), String> {
    let settings: GitHubSettings = state
        .store
        .load_app_setting(GITHUB_SETTINGS_KEY)
        .ok()
        .flatten()
        .unwrap_or_default();
    if !settings.connected || settings.selected_repo.is_empty() {
        return Err("GitHub not connected or no repo selected".to_string());
    }
    let parts: Vec<&str> = settings.selected_repo.split('/').collect();
    if parts.len() != 2 {
        return Err("Invalid repo format".to_string());
    }
    create_pr_comment(
        &settings.token,
        parts[0],
        parts[1],
        input.pr_number,
        &input.body,
    )
    .await?;
    Ok(())
}

#[derive(Deserialize)]
pub(super) struct GetPRFilesInput {
    pub pr_number: u32,
}

#[derive(Serialize)]
pub(super) struct GetPRFilesOutput {
    pub files: Vec<String>,
}

#[tauri::command]
pub(super) async fn get_github_pr_files(
    state: State<'_, DesktopState>,
    input: GetPRFilesInput,
) -> std::result::Result<GetPRFilesOutput, String> {
    let settings: GitHubSettings = state
        .store
        .load_app_setting(GITHUB_SETTINGS_KEY)
        .ok()
        .flatten()
        .unwrap_or_default();
    if !settings.connected || settings.selected_repo.is_empty() {
        return Err("GitHub not connected or no repo selected".to_string());
    }
    let parts: Vec<&str> = settings.selected_repo.split('/').collect();
    if parts.len() != 2 {
        return Err("Invalid repo format".to_string());
    }
    let files = get_pull_request_files(&settings.token, parts[0], parts[1], input.pr_number).await?;
    Ok(GetPRFilesOutput { files })
}
