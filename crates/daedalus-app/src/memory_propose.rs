use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::tool_run::ToolRunResult;
use daedalus_core::ToolDescriptor;

const TOOL_NAME: &str = "propose_memory";

/// Propose a memory entry for the project.
/// Only call this for significant discoveries:
/// - Hard bugs found and their root cause
/// - Important project conventions or patterns
/// - Critical configuration or dependencies
/// - Misconceptions that were corrected
/// - Security issues discovered
/// - Testing patterns or requirements
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProposeMemoryInput {
    /// Category: "commands", "architecture", "conventions", "testing",
    /// "security", "known_failures", "deployment", "user_preferences"
    pub category: String,
    /// The memory content. Be specific and concise.
    pub content: String,
}

pub struct ProposeMemoryTool {
    workspace_id: String,
    store: crate::store::AppStore,
    run_id: Option<String>,
}

impl ProposeMemoryTool {
    pub fn new(
        workspace_id: String,
        store: crate::store::AppStore,
        run_id: Option<String>,
    ) -> Self {
        Self {
            workspace_id,
            store,
            run_id,
        }
    }

    pub fn descriptor() -> ToolDescriptor {
        ToolDescriptor {
            name: TOOL_NAME.to_string(),
            description: "Propose a memory entry for this project. ONLY use for significant discoveries: hard bugs found, misconceptions corrected, important conventions, critical config, security issues. Do NOT use for routine operations.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "category": {
                        "type": "string",
                        "description": "Memory category",
                        "enum": ["commands", "architecture", "conventions", "testing", "security", "known_failures", "deployment", "user_preferences"]
                    },
                    "content": {
                        "type": "string",
                        "description": "The memory content. Be specific and concise. Example: 'The project uses vitest, not jest. Run tests with: npx vitest run'"
                    }
                },
                "required": ["category", "content"]
            }),
        }
    }

    pub fn run(&self, input: Value) -> ToolRunResult {
        let input: ProposeMemoryInput = match serde_json::from_value(input) {
            Ok(i) => i,
            Err(e) => return ToolRunResult::err(format!("Invalid input: {}", e), Vec::new()),
        };

        // Validate category
        let valid_categories = [
            "commands", "architecture", "conventions", "testing",
            "security", "known_failures", "deployment", "user_preferences",
        ];
        if !valid_categories.contains(&input.category.as_str()) {
            return ToolRunResult::err(
                format!("Invalid category '{}'. Must be one of: {}", input.category, valid_categories.join(", ")),
                Vec::new(),
            );
        }

        if input.content.trim().is_empty() {
            return ToolRunResult::err("Content cannot be empty".to_string(), Vec::new());
        }

        // Check for duplicates
        let existing = self.store.list_memory_entries(
            &self.workspace_id,
            None,
            Some(&input.category),
        );

        if let Ok(entries) = existing {
            let similar = entries.iter().any(|e| {
                e.status != "archived" && similarity_score(&e.content, &input.content) > 0.7
            });
            if similar {
                return ToolRunResult::ok(
                    "A similar memory entry already exists. Skipping duplicate.".to_string(),
                    Vec::new(),
                );
            }
        }

        // Create the proposal
        match self.store.create_memory_entry(
            &self.workspace_id,
            &input.category,
            &input.content,
            self.run_id.as_deref(),
            "proposed",
        ) {
            Ok(_entry) => ToolRunResult::ok(
                format!(
                    "Memory proposed ({}): \"{}\"\nStatus: proposed — the user will review and approve or reject this.",
                    input.category, input.content
                ),
                Vec::new(),
            ),
            Err(e) => ToolRunResult::err(format!("Failed to create memory proposal: {}", e), Vec::new()),
        }
    }
}

/// Simple similarity check using common word overlap.
fn similarity_score(a: &str, b: &str) -> f64 {
    let words_a: std::collections::HashSet<&str> = a.split_whitespace().collect();
    let words_b: std::collections::HashSet<&str> = b.split_whitespace().collect();
    if words_a.is_empty() || words_b.is_empty() {
        return 0.0;
    }
    let intersection = words_a.intersection(&words_b).count();
    let union = words_a.union(&words_b).count();
    if union == 0 {
        0.0
    } else {
        intersection as f64 / union as f64
    }
}
