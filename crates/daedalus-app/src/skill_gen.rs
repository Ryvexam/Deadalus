//! Orchestrated skill generation.
//!
//! Mirrors the "Daedalus Orchestrator" pattern: an *orchestrator* model plans
//! the skill (structure, when to trigger it, edge cases) and writes a precise
//! spec, then an *executor* model turns that spec into a finished `SKILL.md`.
//! When only one model is provided, both roles collapse onto it.
//!
//! The heavy lifting (provider dispatch, streaming) reuses the same
//! `Provider::stream` primitive as conversation compaction, so no new provider
//! wiring is required at the call site — the caller supplies already-resolved
//! providers keyed by their `ModelRef.provider`.

use std::sync::Arc;

use anyhow::{Result, anyhow, bail};
use daedalus_core::{
    ChatMessage, ModelRef, Part, Provider, ProviderRequest, Role, StreamEvent,
};
use futures_util::StreamExt;

/// Inputs for one orchestrated skill generation run.
#[derive(Debug, Clone)]
pub struct SkillGenerationRequest {
    /// Free-form user description of the skill they want.
    pub description: String,
    /// Model that plans the skill and writes the spec.
    pub orchestrator: ModelRef,
    /// Model that writes the final SKILL.md from the spec. When equal to
    /// `orchestrator`, a single model handles both phases.
    pub executor: ModelRef,
}

/// Result of a generation run: the finished SKILL.md plus the intermediate
/// spec (useful for display / debugging).
#[derive(Debug, Clone)]
pub struct SkillGenerationOutput {
    pub name: String,
    pub description: String,
    pub content: String,
    pub spec: String,
}

const ORCHESTRATOR_SYSTEM: &str = r#"You are a senior skill architect for an agentic coding IDE.
A "skill" is a reusable Markdown instruction file (SKILL.md) that the agent loads
on demand to perform a class of tasks impeccably.

Your job: turn the user's request into a precise, implementation-ready SPEC for a
single skill. Do NOT write the final SKILL.md yet — write the spec that a writer
model will follow.

Return only Markdown with this exact structure:
# Skill Spec
## Slug
A short kebab-case identifier (letters, digits, dashes), e.g. "pdf-form-filler".
## One-line description
A single sentence describing when the agent should reach for this skill.
## When to use / when NOT to use
## Required inputs & assumptions
## Step-by-step procedure the agent must follow
## Edge cases, failure modes, and how to handle them
## Quality bar / definition of done
Keep it concrete and specific. No fluff."#;

const EXECUTOR_SYSTEM: &str = r#"You are a meticulous technical writer producing a SKILL.md file for an agentic IDE.
You receive a SPEC. Produce ONE complete SKILL.md file and nothing else.

Hard requirements:
- Start with YAML front matter delimited by --- lines, containing exactly two keys:
  name: <kebab-case slug from the spec>
  description: <one-line description from the spec>
- After the front matter, write the skill body as clear Markdown instructions
  addressed to the agent (imperative voice).
- Be specific, ordered, and testable. Include concrete steps, edge cases and a
  definition of done. No marketing language.
- Output ONLY the file content. No code fences, no commentary before or after."#;

/// Runs the orchestrated pipeline and returns a finished SKILL.md.
///
/// `providers` maps a provider id (e.g. "anthropic", "openai") to a live
/// provider instance. Both the orchestrator and executor providers must be
/// present.
pub async fn generate_skill(
    request: SkillGenerationRequest,
    orchestrator_provider: Arc<dyn Provider>,
    executor_provider: Arc<dyn Provider>,
) -> Result<SkillGenerationOutput> {
    let description = request.description.trim();
    if description.is_empty() {
        bail!("skill description is empty");
    }

    // Phase 1 — orchestrator writes the spec.
    let spec_prompt = format!(
        "Design a skill for the following request. Remember: output the SPEC only.\n\nRequest:\n\"\"\"\n{description}\n\"\"\""
    );
    let spec = run_single_turn(
        orchestrator_provider.as_ref(),
        &request.orchestrator,
        ORCHESTRATOR_SYSTEM,
        &spec_prompt,
    )
    .await?;
    let spec = spec.trim().to_string();
    if spec.is_empty() {
        bail!("orchestrator produced an empty spec");
    }

    // Phase 2 — executor writes the SKILL.md from the spec.
    let write_prompt = format!(
        "Here is the approved SPEC. Produce the complete SKILL.md now.\n\nSPEC:\n\"\"\"\n{spec}\n\"\"\""
    );
    let raw = run_single_turn(
        executor_provider.as_ref(),
        &request.executor,
        EXECUTOR_SYSTEM,
        &write_prompt,
    )
    .await?;

    let content = normalize_skill_markdown(&raw);
    let (name, one_line) = parse_front_matter(&content);
    if name.is_empty() {
        bail!("generated skill is missing a name in its front matter");
    }

    Ok(SkillGenerationOutput {
        name,
        description: one_line,
        content,
        spec,
    })
}

/// Streams a single user turn against a provider and collects the full text.
async fn run_single_turn(
    provider: &dyn Provider,
    model: &ModelRef,
    system_prompt: &str,
    user_prompt: &str,
) -> Result<String> {
    let history = vec![ChatMessage {
        role: Role::User,
        parts: vec![Part::Text {
            text: user_prompt.to_string(),
            meta: None,
        }],
    }];
    let request = ProviderRequest::new(model.clone(), history).with_system(system_prompt.to_string());

    let mut stream = provider.stream(request).await?;
    let mut out = String::new();
    let mut completed = false;
    while let Some(event) = stream.next().await {
        match event? {
            StreamEvent::TextDelta { delta, .. } => out.push_str(&delta),
            StreamEvent::MessageStop { .. } => {
                completed = true;
                break;
            }
            _ => {}
        }
    }
    if !completed && out.trim().is_empty() {
        return Err(anyhow!("model stream closed before producing output"));
    }
    Ok(out)
}

/// Strips accidental code fences and leading/trailing chatter so the output is
/// a clean SKILL.md starting at its YAML front matter when present.
fn normalize_skill_markdown(raw: &str) -> String {
    let mut text = raw.trim().to_string();

    // Remove a wrapping ```...``` fence if the model added one.
    if text.starts_with("```") {
        if let Some(first_nl) = text.find('\n') {
            text = text[first_nl + 1..].to_string();
        }
        if let Some(idx) = text.rfind("```") {
            text = text[..idx].to_string();
        }
        text = text.trim().to_string();
    }

    // If there is preamble before the front matter, drop everything up to the
    // first line that is exactly `---` (the opening front-matter delimiter).
    if !text.starts_with("---") {
        let mut offset = 0usize;
        for line in text.split_inclusive('\n') {
            if line.trim_end_matches(['\r', '\n']) == "---" {
                text = text[offset..].to_string();
                break;
            }
            offset += line.len();
        }
    }
    text.trim().to_string()
}

/// Extracts `name` and `description` from YAML front matter. Returns empty
/// strings when a key is absent.
fn parse_front_matter(content: &str) -> (String, String) {
    let mut name = String::new();
    let mut description = String::new();
    if !content.starts_with("---") {
        return (name, description);
    }
    // Body between the first two --- lines.
    let rest = &content[3..];
    let Some(end) = rest.find("\n---") else {
        return (name, description);
    };
    let front = &rest[..end];
    for line in front.lines() {
        let line = line.trim();
        if let Some(value) = line.strip_prefix("name:") {
            name = clean_scalar(value);
        } else if let Some(value) = line.strip_prefix("description:") {
            description = clean_scalar(value);
        }
    }
    (name, description)
}

fn clean_scalar(value: &str) -> String {
    let v = value.trim();
    let v = v
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .or_else(|| v.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))
        .unwrap_or(v);
    v.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_front_matter() {
        let content = "---\nname: pdf-form-filler\ndescription: Fill PDF forms\n---\n\n# Body\n";
        let (name, desc) = parse_front_matter(content);
        assert_eq!(name, "pdf-form-filler");
        assert_eq!(desc, "Fill PDF forms");
    }

    #[test]
    fn strips_code_fences() {
        let raw = "```markdown\n---\nname: x\ndescription: y\n---\nbody\n```";
        let out = normalize_skill_markdown(raw);
        assert!(out.starts_with("---\nname: x"));
        assert!(!out.contains("```"));
    }

    #[test]
    fn drops_preamble_before_front_matter() {
        let raw = "Here is your skill:\n\n---\nname: a\ndescription: b\n---\nbody";
        let out = normalize_skill_markdown(raw);
        assert!(out.starts_with("---\nname: a"));
    }
}
