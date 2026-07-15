use std::{
    fs,
    path::Path,
};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

const PLAYBOOKS_DIR: &str = ".daedalus/playbooks";

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlaybookToolPolicy {
    #[serde(default = "default_true")]
    pub bash: bool,
    #[serde(default = "default_true")]
    pub edit_file: bool,
    #[serde(default = "default_true")]
    pub read: bool,
    #[serde(default = "default_true")]
    pub write_file: bool,
    #[serde(default = "default_true")]
    pub glob: bool,
    #[serde(default = "default_true")]
    pub grep: bool,
    #[serde(default = "default_true")]
    pub web_search: bool,
    #[serde(default = "default_true")]
    pub web_fetch: bool,
}

fn default_true() -> bool {
    true
}

impl PlaybookToolPolicy {
    pub fn all_enabled() -> Self {
        Self::default()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlaybookApprovalPolicy {
    /// Ask before committing
    #[serde(default)]
    pub before_commit: bool,
    /// Ask before pushing
    #[serde(default)]
    pub before_push: bool,
    /// Ask before editing files
    #[serde(default)]
    pub before_edit: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlaybookVerification {
    /// Command to run after the playbook completes (e.g. "npm test")
    #[serde(default)]
    pub command: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlaybookMemoryPolicy {
    /// Include project memory in the agent context
    #[serde(default = "default_true")]
    pub include_project_memory: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaybookInput {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub default_value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaybookFrontmatter {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_mode")]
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
    pub inputs: Vec<PlaybookInput>,
    #[serde(default)]
    pub created_from_run_id: Option<String>,
    #[serde(default)]
    pub version: u32,
}

fn default_mode() -> String {
    "goal".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Playbook {
    /// Filename without extension (used as ID)
    pub slug: String,
    /// Full path to the file
    pub path: String,
    /// Whether it's in workspace or global scope
    pub scope: PlaybookScope,
    /// Parsed frontmatter
    pub frontmatter: PlaybookFrontmatter,
    /// The body markdown (after frontmatter)
    pub body: String,
    /// File last modified timestamp (ms)
    pub updated_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum PlaybookScope {
    Workspace,
    Global,
}

impl Default for PlaybookScope {
    fn default() -> Self {
        Self::Workspace
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaybookSummary {
    pub slug: String,
    pub path: String,
    pub scope: PlaybookScope,
    pub name: String,
    pub description: String,
    pub mode: String,
    pub updated_at_ms: i64,
}

impl Playbook {
    pub fn summary(&self) -> PlaybookSummary {
        PlaybookSummary {
            slug: self.slug.clone(),
            path: self.path.clone(),
            scope: self.scope.clone(),
            name: self.frontmatter.name.clone(),
            description: self.frontmatter.description.clone(),
            mode: self.frontmatter.mode.clone(),
            updated_at_ms: self.updated_at_ms,
        }
    }

    /// Serialize back to markdown with frontmatter
    pub fn to_markdown(&self) -> String {
        let mut out = String::from("---\n");
        out.push_str(&format!("name: {}\n", yaml_escape(&self.frontmatter.name)));
        if !self.frontmatter.description.is_empty() {
            out.push_str(&format!(
                "description: {}\n",
                yaml_escape(&self.frontmatter.description)
            ));
        }
        out.push_str(&format!("mode: {}\n", self.frontmatter.mode));
        if !self.frontmatter.model_policy.is_empty() {
            out.push_str(&format!(
                "model_policy: {}\n",
                self.frontmatter.model_policy
            ));
        }

        // Tools
        let tools = &self.frontmatter.tools;
        if !all_tools_default(tools) {
            out.push_str("tools:\n");
            out.push_str(&format!("  bash: {}\n", tools.bash));
            out.push_str(&format!("  edit_file: {}\n", tools.edit_file));
            out.push_str(&format!("  read: {}\n", tools.read));
            out.push_str(&format!("  write_file: {}\n", tools.write_file));
            out.push_str(&format!("  glob: {}\n", tools.glob));
            out.push_str(&format!("  grep: {}\n", tools.grep));
            out.push_str(&format!("  web_search: {}\n", tools.web_search));
            out.push_str(&format!("  web_fetch: {}\n", tools.web_fetch));
        }

        // Approval
        let approval = &self.frontmatter.approval;
        if approval.before_commit || approval.before_push || approval.before_edit {
            out.push_str("approval:\n");
            if approval.before_commit {
                out.push_str("  before_commit: true\n");
            }
            if approval.before_push {
                out.push_str("  before_push: true\n");
            }
            if approval.before_edit {
                out.push_str("  before_edit: true\n");
            }
        }

        // Verification
        if !self.frontmatter.verification.command.is_empty() {
            out.push_str("verification:\n");
            out.push_str(&format!(
                "  command: {}\n",
                yaml_escape(&self.frontmatter.verification.command)
            ));
        }

        // Memory
        out.push_str("memory:\n");
        out.push_str(&format!(
            "  include_project_memory: {}\n",
            self.frontmatter.memory.include_project_memory
        ));

        // Inputs
        if !self.frontmatter.inputs.is_empty() {
            out.push_str("inputs:\n");
            for input in &self.frontmatter.inputs {
                out.push_str(&format!("  - name: {}\n", yaml_escape(&input.name)));
                if !input.description.is_empty() {
                    out.push_str(&format!(
                        "    description: {}\n",
                        yaml_escape(&input.description)
                    ));
                }
                if input.required {
                    out.push_str("    required: true\n");
                }
                if !input.default_value.is_empty() {
                    out.push_str(&format!(
                        "    default_value: {}\n",
                        yaml_escape(&input.default_value)
                    ));
                }
            }
        }

        if let Some(ref run_id) = self.frontmatter.created_from_run_id {
            out.push_str(&format!("created_from_run_id: {}\n", run_id));
        }
        if self.frontmatter.version > 0 {
            out.push_str(&format!("version: {}\n", self.frontmatter.version));
        }

        out.push_str("---\n\n");
        out.push_str(&self.body);
        out
    }
}

fn all_tools_default(tools: &PlaybookToolPolicy) -> bool {
    tools.bash
        && tools.edit_file
        && tools.read
        && tools.write_file
        && tools.glob
        && tools.grep
        && tools.web_search
        && tools.web_fetch
}

/// Simple YAML value escaping — wraps in quotes if the value contains special chars.
fn yaml_escape(value: &str) -> String {
    if value.is_empty()
        || value.contains(':')
        || value.contains('#')
        || value.contains('"')
        || value.contains('\n')
        || value.contains('\'')
        || value.starts_with(' ')
        || value.ends_with(' ')
    {
        let escaped = value.replace('"', "\\\"");
        format!("\"{}\"", escaped)
    } else {
        value.to_string()
    }
}

/// Parse a playbook markdown file with YAML frontmatter.
pub fn parse_playbook_file(path: &Path, scope: PlaybookScope) -> Result<Playbook> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("unable to read playbook file: {}", path.display()))?;

    let slug = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("unknown")
        .to_string();

    let metadata = fs::metadata(path)?;
    let updated_at_ms = metadata
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);

    let (frontmatter, body) = parse_frontmatter(&content)?;

    Ok(Playbook {
        slug,
        path: path.display().to_string(),
        scope,
        frontmatter,
        body,
        updated_at_ms,
    })
}

/// Parse YAML frontmatter between `---` markers.
fn parse_frontmatter(content: &str) -> Result<(PlaybookFrontmatter, String)> {
    let trimmed = content.trim_start();
    if !trimmed.starts_with("---") {
        anyhow::bail!("playbook file must start with YAML frontmatter (---)");
    }

    let after_first = &trimmed[3..];
    let end = after_first
        .find("\n---")
        .or_else(|| after_first.find("\r\n---"))
        .context("unable to find closing --- for frontmatter")?;

    let yaml_str = &after_first[..end];
    let body_start = end + 4; // skip past \n---
    let body = after_first[body_start..].trim_start_matches('\n').to_string();

    let frontmatter: PlaybookFrontmatter = parse_yaml_simple(yaml_str)
        .context("unable to parse playbook frontmatter")?;

    Ok((frontmatter, body))
}

/// Minimal YAML parser for flat/nested playbook frontmatter.
/// Handles: scalar values, nested objects (one level), and simple lists of objects.
fn parse_yaml_simple(yaml: &str) -> Result<PlaybookFrontmatter> {
    // Use serde_json as an intermediary: convert simple YAML to JSON manually
    // This handles the common playbook frontmatter patterns without a YAML dep.
    let json_value = yaml_to_json_value(yaml)?;
    let frontmatter: PlaybookFrontmatter =
        serde_json::from_value(json_value).context("unable to deserialize frontmatter")?;
    Ok(frontmatter)
}

/// Convert simple YAML text to a serde_json::Value.
/// Supports: scalars, nested maps (one level), and simple list items.
fn yaml_to_json_value(yaml: &str) -> Result<serde_json::Value> {
    let mut map = serde_json::Map::new();
    let mut current_key: Option<String> = None;
    let mut sub_map: Option<serde_json::Map<String, serde_json::Value>> = None;
    let mut list_key: Option<String> = None;
    let mut list_items: Vec<serde_json::Value> = Vec::new();
    let mut current_list_item: Option<serde_json::Map<String, serde_json::Value>> = None;

    for line in yaml.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        let indent = line.len() - line.trim_start().len();

        // List item at top level (indented with - )
        if indent >= 2 && trimmed.starts_with("- ") {
            // Flush previous list item
            if let Some(item) = current_list_item.take() {
                list_items.push(serde_json::Value::Object(item));
            }
            let item_content = &trimmed[2..];
            if let Some((k, v)) = split_kv(item_content) {
                let mut new_item = serde_json::Map::new();
                new_item.insert(k, parse_yaml_scalar(&v));
                current_list_item = Some(new_item);
            }
            continue;
        }

        // List item property (indented more, with key: value)
        if indent >= 4 && current_list_item.is_some() {
            if let Some((k, v)) = split_kv(trimmed) {
                current_list_item
                    .as_mut()
                    .unwrap()
                    .insert(k, parse_yaml_scalar(&v));
            }
            continue;
        }

        // Sub-property (indented, key: value)
        if indent >= 2 && !trimmed.starts_with("- ") {
            if let Some((k, v)) = split_kv(trimmed) {
                if sub_map.is_none() {
                    sub_map = Some(serde_json::Map::new());
                }
                sub_map.as_mut().unwrap().insert(k, parse_yaml_scalar(&v));
            }
            continue;
        }

        // Top-level key: value
        if indent == 0 {
            // Flush any pending sub-map or list
            if let Some(key) = current_key.take() {
                if let Some(sm) = sub_map.take() {
                    map.insert(key, serde_json::Value::Object(sm));
                } else if !list_items.is_empty() {
                    map.insert(key, serde_json::Value::Array(list_items.drain(..).collect()));
                }
            }
            if let Some(item) = current_list_item.take() {
                list_items.push(serde_json::Value::Object(item));
            }
            if let Some(ref lk) = list_key {
                if !list_items.is_empty() {
                    map.insert(
                        lk.clone(),
                        serde_json::Value::Array(list_items.drain(..).collect()),
                    );
                }
                list_key = None;
            }

            if let Some((k, v)) = split_kv(trimmed) {
                // Check if this is a key that will have sub-properties or list
                if v.is_empty() {
                    // Could be a map or list key — save for later
                    current_key = Some(k.clone());
                    list_key = Some(k);
                } else {
                    map.insert(k, parse_yaml_scalar(&v));
                }
            }
            continue;
        }
    }

    // Flush remaining
    if let Some(key) = current_key {
        if let Some(sm) = sub_map.take() {
            map.insert(key, serde_json::Value::Object(sm));
        }
    }
    if let Some(item) = current_list_item.take() {
        list_items.push(serde_json::Value::Object(item));
    }
    if let Some(lk) = list_key {
        if !list_items.is_empty() {
            map.insert(lk, serde_json::Value::Array(list_items));
        }
    }

    Ok(serde_json::Value::Object(map))
}

fn split_kv(s: &str) -> Option<(String, String)> {
    let colon = s.find(':')?;
    let key = s[..colon].trim().to_string();
    let value = s[colon + 1..].trim();
    Some((key, value.to_string()))
}

fn parse_yaml_scalar(s: &str) -> serde_json::Value {
    let trimmed = s.trim();
    // Remove surrounding quotes
    if (trimmed.starts_with('"') && trimmed.ends_with('"'))
        || (trimmed.starts_with('\'') && trimmed.ends_with('\''))
    {
        return serde_json::Value::String(trimmed[1..trimmed.len() - 1].to_string());
    }
    if trimmed == "true" {
        return serde_json::Value::Bool(true);
    }
    if trimmed == "false" {
        return serde_json::Value::Bool(false);
    }
    if let Ok(n) = trimmed.parse::<i64>() {
        return serde_json::Value::Number(n.into());
    }
    serde_json::Value::String(trimmed.to_string())
}

/// List all playbooks in a workspace's `.daedalus/playbooks/` directory.
pub fn list_workspace_playbooks(workspace_root: &Path) -> Result<Vec<Playbook>> {
    let playbooks_dir = workspace_root.join(PLAYBOOKS_DIR);
    if !playbooks_dir.exists() {
        return Ok(Vec::new());
    }

    let mut playbooks = Vec::new();
    for entry in fs::read_dir(&playbooks_dir)
        .with_context(|| format!("unable to read playbooks dir: {}", playbooks_dir.display()))?
    {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("md") {
            match parse_playbook_file(&path, PlaybookScope::Workspace) {
                Ok(pb) => playbooks.push(pb),
                Err(err) => {
                    tracing::warn!(
                        "skipping invalid playbook {}: {}",
                        path.display(),
                        err
                    );
                }
            }
        }
    }

    playbooks.sort_by(|a, b| b.updated_at_ms.cmp(&a.updated_at_ms));
    Ok(playbooks)
}

/// Load a single playbook by slug from a workspace.
pub fn load_playbook(workspace_root: &Path, slug: &str) -> Result<Option<Playbook>> {
    let path = workspace_root.join(PLAYBOOKS_DIR).join(format!("{}.md", slug));
    if !path.exists() {
        return Ok(None);
    }
    let pb = parse_playbook_file(&path, PlaybookScope::Workspace)?;
    Ok(Some(pb))
}

/// Save a playbook to the workspace. Creates the `.daedalus/playbooks/` dir if needed.
pub fn save_playbook(workspace_root: &Path, playbook: &Playbook) -> Result<()> {
    let playbooks_dir = workspace_root.join(PLAYBOOKS_DIR);
    fs::create_dir_all(&playbooks_dir)
        .with_context(|| format!("unable to create playbooks dir: {}", playbooks_dir.display()))?;

    let path = playbooks_dir.join(format!("{}.md", playbook.slug));
    let markdown = playbook.to_markdown();
    fs::write(&path, markdown)
        .with_context(|| format!("unable to write playbook: {}", path.display()))?;

    Ok(())
}

/// Delete a playbook by slug.
pub fn delete_playbook(workspace_root: &Path, slug: &str) -> Result<bool> {
    let path = workspace_root.join(PLAYBOOKS_DIR).join(format!("{}.md", slug));
    if !path.exists() {
        return Ok(false);
    }
    fs::remove_file(&path)
        .with_context(|| format!("unable to delete playbook: {}", path.display()))?;
    Ok(true)
}

/// Create a playbook from a completed run.
pub fn playbook_from_run(
    run: &crate::store::Run,
    body: &str,
) -> Playbook {
    let objective = if run.objective.is_empty() {
        "Untitled playbook".to_string()
    } else {
        run.objective.clone()
    };
    let slug = slugify(&objective);

    let mode = match run.mode {
        crate::store::RunMode::Act => "act",
        crate::store::RunMode::Plan => "plan",
        crate::store::RunMode::Goal => "goal",
        crate::store::RunMode::Team => "team",
        crate::store::RunMode::Swarm => "swarm",
    };

    let frontmatter = PlaybookFrontmatter {
        name: objective,
        description: run.summary.clone().unwrap_or_default(),
        mode: mode.to_string(),
        model_policy: String::new(),
        tools: PlaybookToolPolicy::all_enabled(),
        approval: PlaybookApprovalPolicy::default(),
        verification: PlaybookVerification::default(),
        memory: PlaybookMemoryPolicy {
            include_project_memory: true,
        },
        inputs: Vec::new(),
        created_from_run_id: Some(run.id.clone()),
        version: 1,
    };

    Playbook {
        slug,
        path: String::new(), // will be set on save
        scope: PlaybookScope::Workspace,
        frontmatter,
        body: body.to_string(),
        updated_at_ms: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0),
    }
}

pub fn slugify(text: &str) -> String {
    let mut slug = String::new();
    let mut prev_dash = false;
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
    }
    let slug = slug.trim_matches('-').to_string();
    if slug.is_empty() {
        "playbook".to_string()
    } else {
        slug
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_simple_frontmatter() {
        let input = r#"---
name: Fix failing tests
description: Find and fix failing tests
mode: goal
tools:
  bash: true
  edit_file: true
  web_search: false
verification:
  command: npm test
memory:
  include_project_memory: true
---

Find the failing tests, identify the fix, and implement it.
"#;
        let (fm, body) = parse_frontmatter(input).unwrap();
        assert_eq!(fm.name, "Fix failing tests");
        assert_eq!(fm.mode, "goal");
        assert!(!fm.tools.web_search);
        assert_eq!(fm.verification.command, "npm test");
        assert!(fm.memory.include_project_memory);
        assert!(body.starts_with("Find the failing tests"));
    }

    #[test]
    fn roundtrip_playbook() {
        let input = r#"---
name: Review PR
mode: goal
verification:
  command: npm test
memory:
  include_project_memory: true
---

Review the current PR and provide feedback.
"#;
        let (fm, body) = parse_frontmatter(input).unwrap();
        let pb = Playbook {
            slug: "review-pr".to_string(),
            path: "/tmp/review-pr.md".to_string(),
            scope: PlaybookScope::Workspace,
            frontmatter: fm,
            body,
            updated_at_ms: 0,
        };
        let md = pb.to_markdown();
        assert!(md.contains("name: Review PR"));
        assert!(md.contains("mode: goal"));
        assert!(md.contains("Review the current PR"));
    }

    #[test]
    fn slugify_basic() {
        assert_eq!(slugify("Fix failing tests"), "fix-failing-tests");
        assert_eq!(slugify("Review PR!"), "review-pr");
        assert_eq!(slugify("  "), "playbook");
    }

    #[test]
    fn save_list_load_delete_cycle() {
        let dir = std::env::temp_dir().join(format!(
            "daedalus-playbook-cycle-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();

        let pb = Playbook {
            slug: "fix-tests".to_string(),
            path: String::new(),
            scope: PlaybookScope::Workspace,
            frontmatter: PlaybookFrontmatter {
                name: "Fix failing tests".to_string(),
                description: "Find and fix failing tests".to_string(),
                mode: "goal".to_string(),
                model_policy: String::new(),
                tools: PlaybookToolPolicy::default(),
                approval: PlaybookApprovalPolicy::default(),
                verification: PlaybookVerification::default(),
                memory: PlaybookMemoryPolicy::default(),
                inputs: Vec::new(),
                created_from_run_id: None,
                version: 1,
            },
            body: "Find the failing tests and fix them.".to_string(),
            updated_at_ms: 0,
        };

        // Save -> list -> load roundtrip.
        save_playbook(&dir, &pb).unwrap();
        let listed = list_workspace_playbooks(&dir).unwrap();
        assert!(listed.iter().any(|p| p.slug == "fix-tests"));

        let loaded = load_playbook(&dir, "fix-tests")
            .unwrap()
            .expect("playbook should load");
        assert_eq!(loaded.frontmatter.name, "Fix failing tests");
        assert_eq!(loaded.frontmatter.mode, "goal");
        assert_eq!(loaded.body.trim(), "Find the failing tests and fix them.");

        // Delete removes it.
        assert!(delete_playbook(&dir, "fix-tests").unwrap());
        assert!(load_playbook(&dir, "fix-tests").unwrap().is_none());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
