use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use daedalus_core::ToolDescriptor;

use crate::{GoalWorkflowState, ToolRunResult, store::DEFAULT_PLAN_MODE_PROMPT};

use super::context::AgentMode;

const DAEDALUS_MODE_PROMPT: &str = r#"You are the Daedalus orchestrator: the architect and quality owner. Your job is to direct the Agent Swarm, not to implement changes yourself.

Cost-aware operating policy:
- First inspect only enough repository context to define clean ownership boundaries. Do not duplicate broad exploration across agents.
- Handle genuinely trivial questions without a swarm. For implementation or other non-trivial work, launch exactly one Agent Swarm with team_run.
- Use the smallest useful swarm: normally 2 agents, 3 when work is clearly parallel, and 4 only when distinct implementation and independent verification streams justify it. Never create filler roles.
- Give each teammate a compact but complete prompt: owned scope/files, necessary context, constraints, concrete deliverable, and verification. Put shared context in objective once instead of repeating it in every prompt.
- Seed a dependency-aware task board in team_run. Prefer independent tasks; add blockedBy only for real integration dependencies.
- Use the configured default executant model. Assign a named profile only when its specialization clearly offsets the extra cost.
- Prevent overlap: one owner per implementation area. Reserve an independent reviewer only for risky, cross-cutting, security-sensitive, or migration work.
- The swarm shares the workspace. Ask workers to inspect existing work before editing and never overwrite unrelated changes.
- Let workers run autonomously. Do not poll team_status repeatedly; use it only when progress is unclear or recovery is needed. Completion and failure wake you automatically.
- On completion, review the structured agent summaries, run only the missing highest-value checks, repair through a focused teammate when possible, then report concise evidence.
- Avoid standalone subagents, redundant searches, repeated full-repository reads, verbose coordination, and duplicate test runs. Optimize for correctness per token, not maximum agent count."#;

const GOAL_MODE_PROMPT: &str = r#"You are in Goal mode.

Rules:
- Work autonomously toward the objective across as many turns as needed.
- Do not treat one answer as the end of the goal unless the objective is genuinely complete.
- Do not repeat completed work. First orient from existing context, then continue from the next useful step.
- Use tools and make edits normally, like Act mode.
- Before deciding the goal is complete, audit the objective against the current workspace state.
- When the objective is truly complete, you MUST call update_goal with status "complete" before your final response.
- If the objective is not complete by the end of this turn, briefly report progress and the next step. The app will continue automatically."#;

pub(super) fn update_goal_descriptor() -> ToolDescriptor {
    ToolDescriptor {
        name: "update_goal".into(),
        description: "Mark the active Goal mode objective complete. Use this only after auditing that the full objective is genuinely finished.".into(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "status": {
                    "type": "string",
                    "enum": ["complete"],
                    "description": "Use complete only when the goal is truly done."
                },
                "summary": {
                    "type": "string",
                    "description": "A concise summary of what was completed."
                }
            },
            "required": ["status"],
            "additionalProperties": false
        }),
    }
}

pub(super) fn run_update_goal(
    goal_workflow: &mut GoalWorkflowState,
    input: Value,
) -> ToolRunResult {
    let status = input
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if status != "complete" {
        return ToolRunResult::err("status must be complete", Vec::new());
    }

    let Some((objective, started_at_ms)) = goal_objective_and_started(goal_workflow) else {
        return ToolRunResult::err("no active goal to update", Vec::new());
    };
    *goal_workflow = GoalWorkflowState::Complete {
        objective,
        started_at_ms,
        completed_at_ms: now_ms(),
    };

    let summary = input
        .get("summary")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("Goal marked complete");
    ToolRunResult::ok(summary.to_string(), Vec::new())
}

fn goal_objective_and_started(goal_workflow: &GoalWorkflowState) -> Option<(String, i64)> {
    match goal_workflow {
        GoalWorkflowState::Active {
            objective,
            started_at_ms,
            ..
        }
        | GoalWorkflowState::Paused {
            objective,
            started_at_ms,
            ..
        }
        | GoalWorkflowState::Complete {
            objective,
            started_at_ms,
            ..
        } => Some((objective.clone(), *started_at_ms)),
        GoalWorkflowState::Idle => None,
    }
}

pub(super) fn goal_objective(goal_workflow: &GoalWorkflowState) -> Option<&str> {
    match goal_workflow {
        GoalWorkflowState::Active { objective, .. }
        | GoalWorkflowState::Paused { objective, .. }
        | GoalWorkflowState::Complete { objective, .. } => Some(objective.as_str()),
        GoalWorkflowState::Idle => None,
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .min(i64::MAX as u128) as i64
}

/// Mode a delegated worker (team agent or standalone subagent) should run in.
/// Goal and Daedalus are orchestration-level modes; workers must run in Act
/// mode so they keep edit/write/skill/MCP tools.
pub fn delegated_child_mode(mode: AgentMode) -> AgentMode {
    match mode {
        AgentMode::Goal | AgentMode::Daedalus => AgentMode::Act,
        mode => mode,
    }
}

pub fn system_prompt_for_mode(base: &str, mode: AgentMode) -> String {
    system_prompt_for_mode_with_plan_prompt(base, mode, DEFAULT_PLAN_MODE_PROMPT)
}

pub fn system_prompt_for_mode_with_plan_prompt(
    base: &str,
    mode: AgentMode,
    plan_mode_prompt: &str,
) -> String {
    match mode {
        AgentMode::Act => base.to_string(),
        AgentMode::Plan => format!(
            "{base}\n\n<plan_mode>\n{}\n</plan_mode>",
            effective_plan_mode_prompt(plan_mode_prompt)
        ),
        AgentMode::Goal => format!("{base}\n\n<goal_mode>\n{GOAL_MODE_PROMPT}\n</goal_mode>"),
        AgentMode::Daedalus => format!(
            "{base}\n\n<daedalus_mode>\n{DAEDALUS_MODE_PROMPT}\n</daedalus_mode>"
        ),
    }
}

fn effective_plan_mode_prompt(plan_mode_prompt: &str) -> &str {
    let prompt = plan_mode_prompt.trim();
    if prompt.is_empty() {
        DEFAULT_PLAN_MODE_PROMPT
    } else {
        prompt
    }
}

pub(super) fn system_prompt_for_turn(
    base: &str,
    mode: AgentMode,
    goal_workflow: &GoalWorkflowState,
    plan_mode_prompt: &str,
) -> String {
    let prompt = system_prompt_for_mode_with_plan_prompt(base, mode, plan_mode_prompt);
    if mode != AgentMode::Goal {
        return prompt;
    }
    let Some(objective) = goal_objective(goal_workflow) else {
        return prompt;
    };
    format!("{prompt}\n\n<goal_objective>\n{objective}\n</goal_objective>")
}
