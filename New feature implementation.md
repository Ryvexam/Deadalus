# Daedalus OS Layer Plan

## Product Positioning

Daedalus should stay an agentic coding harness. The OS-like layer should extend that identity, not replace it with a generic automation product.

The target product sentence is:

> Daedalus is a local-first agentic coding harness with an OS layer for running, supervising, automating, and remembering software work.

The core rule for every phase:

> A feature belongs if it makes coding agents more capable, controllable, inspectable, reusable, or safer around real software projects.

This plan keeps the current Daedalus UI language and component structure. New surfaces should reuse existing panes, cards, splitters, tool cards, markdown rendering, file-change blocks, terminal cards, conversation cards, settings sections, and workspace layout patterns. The goal is to make Daedalus feel deeper, not like a different app was embedded inside it.

## Non-Negotiable UX Constraints

- Keep the existing Daedalus visual style.
- Keep the existing workspace shell.
- Reuse existing components wherever possible before creating new ones.
- Do not introduce a separate no-code canvas in the first versions.
- Do not turn workflows into a generic Zapier/n8n clone.
- Keep coding work as the center of gravity.
- Every background action must be visible in the app.
- Every autonomous run must be stoppable.
- Every external trigger must be auditable.
- Every memory entry must be editable or removable.
- Every playbook must be inspectable as plain data.
- Prefer local-first storage and local execution.

## Existing UI Components To Reuse

The plan should reuse these existing UI ideas and components:

- `Workspace.tsx` as the main app shell.
- `ConversationList.tsx` for list-style navigation and selectable records.
- `ChatPane.tsx` for detailed run timelines and live run interaction.
- `ToolCard.tsx` for command/tool event rendering.
- `FileChangeBlock.tsx` for changed-file summaries.
- `AIThinkingBlock.tsx` and `PlanningNextMoveBlock.tsx` for agent state.
- `TodoStrip.tsx` for run tasks and workflow checklist status.
- `Markdown.tsx` for run summaries, playbook descriptions, and memory content.
- `MermaidDiagram.tsx` for optional workflow diagrams inside docs or summaries.
- `GitPanel.tsx` for git-trigger and PR-related context.
- `SettingsPane.tsx` for global toggles, connector auth, and API settings.
- `RemotePanel.tsx` as a reference for service-like setup and connection status.
- `TerminalPanel.tsx` for command output and long-running process visibility.
- `FileTree.tsx` for workspace files and `.daedalus` artifacts.
- `EditorPane.tsx` for editing playbook and memory files as normal files.
- `Splitter.tsx` for keeping the existing multi-pane feel.

New components are acceptable only when they represent a new domain object that cannot be cleanly expressed by existing components. Even then, they should compose the existing primitives.

## Information Architecture

The current workspace should remain the first-class surface. Add the OS layer as project-aware navigation, not a separate app.

Recommended primary sections:

- Workspace
- Runs
- Playbooks
- Triggers
- Memory
- Connectors
- Settings

These sections can live in the existing sidebar/navigation structure. The first implementation can avoid a new global nav by adding a compact project operations area near conversations, but the long-term model should make these sections explicit.

## Storage Strategy

Use local-first persistence.

Recommended storage split:

- App database/store for indexed entities, run status, timestamps, event streams, connector state, and trigger schedules.
- Workspace files for user-owned, reviewable artifacts.

Suggested workspace-owned files:

```text
.daedalus/
  playbooks/
    fix-failing-tests.md
    review-pr.md
    prepare-release.md
  memory.md
  triggers.json
```

Suggested app-owned entities:

- Runs
- Run events
- Trigger runtime state
- Connector auth metadata
- Last execution status
- API tokens
- Internal indexes

Do not require `.daedalus` to exist for basic Daedalus use. Create it only when the user saves a playbook, enables workspace memory, or creates workspace triggers.

## Data Model

### Run

A run is any meaningful agent execution.

Fields:

- `id`
- `workspace_id`
- `conversation_id`
- `playbook_id`
- `trigger_id`
- `parent_run_id`
- `forked_from_run_id`
- `mode`: `act`, `plan`, `goal`, `team`, `swarm`, `workflow`
- `status`: `queued`, `running`, `waiting`, `blocked`, `failed`, `cancelled`, `completed`
- `objective`
- `initial_prompt`
- `provider`
- `model`
- `started_at`
- `updated_at`
- `completed_at`
- `summary`
- `error`
- `approval_state`
- `workspace_root`
- `branch`
- `commit_before`
- `commit_after`
- `metadata`

### RunEvent

A run event is one step in the run timeline.

Fields:

- `id`
- `run_id`
- `sequence`
- `timestamp`
- `type`
- `actor`: `user`, `agent`, `subagent`, `team`, `system`, `trigger`, `connector`
- `title`
- `payload`
- `is_error`
- `tool_call_id`
- `file_path`
- `command`
- `token_usage`
- `cost_estimate`

Event types:

- `run_created`
- `run_started`
- `message`
- `tool_started`
- `tool_finished`
- `file_changed`
- `command_started`
- `command_finished`
- `plan_updated`
- `task_created`
- `task_updated`
- `approval_requested`
- `approval_granted`
- `approval_denied`
- `memory_proposed`
- `playbook_saved`
- `trigger_received`
- `connector_event`
- `run_failed`
- `run_cancelled`
- `run_completed`

### Playbook

A playbook is a reusable coding workflow.

Fields:

- `id`
- `scope`: `global` or `workspace`
- `name`
- `slug`
- `description`
- `mode`
- `objective_template`
- `prompt`
- `inputs`
- `model_policy`
- `tools_policy`
- `team_profile`
- `approval_policy`
- `verification`
- `memory_policy`
- `created_from_run_id`
- `created_at`
- `updated_at`
- `version`

### Trigger

A trigger starts a playbook from an event.

Fields:

- `id`
- `scope`
- `name`
- `enabled`
- `type`: `schedule`, `filesystem`, `git`, `github`, `webhook`, `app`
- `playbook_id`
- `config`
- `last_run_id`
- `last_run_at`
- `last_error`
- `created_at`
- `updated_at`

### MemoryEntry

Memory entries should be explicit and user-controlled.

Fields:

- `id`
- `workspace_id`
- `category`
- `content`
- `source_run_id`
- `status`: `proposed`, `approved`, `archived`
- `created_at`
- `updated_at`
- `last_used_at`

Categories:

- `commands`
- `architecture`
- `conventions`
- `deployment`
- `testing`
- `security`
- `user_preferences`
- `known_failures`
- `sensitive_paths`
- `playbook_notes`

## Phase 1: Run Center

### Goal

Create a central place for all agent executions. This is the foundation for every later phase.

### User Value

The user can see what Daedalus did, what is still running, what failed, what changed, and what can be resumed. Long-running and background work becomes visible and controllable.

### Scope

Include these executions:

- Goal mode runs
- Team runs
- Swarm runs
- Act mode conversations, if they perform tools or edits
- Plan mode sessions, if they produce a plan

The first implementation can prioritize Goal and Team runs because they already map naturally to long-running work.

### UI Plan

Add a `Runs` section using the existing layout language.

Left side:

- Reuse list styling from `ConversationList.tsx`.
- Each row shows run title/objective, status, mode, workspace, timestamp, and compact status marker.
- Filters: all, running, waiting, failed, completed.
- Search by objective, file, command, model, playbook, trigger.

Main panel:

- Reuse `ChatPane.tsx` timeline structure.
- Render run events as familiar message/tool cards.
- Reuse `ToolCard.tsx` for tool calls.
- Reuse `FileChangeBlock.tsx` for changed files.
- Reuse `TerminalPanel.tsx` style for command output.
- Reuse `Markdown.tsx` for summaries.
- Reuse `TodoStrip.tsx` for run tasks.

Right/context area if available:

- Run metadata.
- Files changed.
- Commands run.
- Model/provider.
- Tokens/cost.
- Related playbook.
- Related trigger.
- Buttons: stop, resume, retry, fork, save as playbook.

### Required Actions

- Add run lifecycle creation when a supported agent execution starts.
- Attach a `run_id` to emitted agent events.
- Persist important events as `RunEvent`.
- Surface running status updates live.
- Add stop/cancel action that maps to existing cancellation paths.
- Add resume action for paused or failed Goal/team work where supported.
- Add retry action that starts a new run from the same objective.
- Add fork action that starts a new run with copied context and a new objective.

### Implementation Notes

Rust/Tauri side:

- Add run persistence structs near the existing app state/store layer.
- Prefer extending existing store patterns before introducing a separate database abstraction.
- Add commands for listing runs, reading a run, cancelling a run, retrying a run, and saving a run as a playbook.
- Add event write calls at the same points where UI events are already emitted.

Frontend side:

- Add a `RunCenter` component only if `ConversationList` + `ChatPane` cannot be composed cleanly.
- Keep visual cards consistent with chat/tool cards.
- Avoid a dashboard-heavy aesthetic.
- Use dense, operational rows rather than large marketing cards.

### Acceptance Criteria

- Starting a Goal run creates a Run Center entry.
- Starting a team/swarm creates a Run Center entry.
- Tool calls appear in the run timeline.
- File changes appear in the run timeline or summary.
- Failed runs show the error.
- Completed runs show the final response.
- User can cancel a running run.
- User can retry a completed or failed run.
- User can open a run from history.
- The UI still feels like Daedalus, not a separate dashboard.

### Risks

- Too many events can make storage noisy.
- Run timelines can become huge.
- Event persistence can slow live streaming if done synchronously.

### Mitigations

- Store compact payloads for large events.
- Keep raw oversized outputs behind lazy expansion.
- Batch or async-write run events.
- Retain full conversation history separately and index only useful event metadata.

## Phase 2: Workflow Playbooks

### Goal

Let users save repeatable agentic coding procedures and run them manually.

### User Value

The user can turn successful work into reusable operations: review PR, fix tests, prepare release, update docs, run security pass, refactor safely.

### Scope

Start with manually executed playbooks. Do not build visual branching yet.

Playbook capabilities:

- Name and description.
- Mode selection.
- Prompt/objective template.
- Optional inputs.
- Model/provider preference.
- Tool allowlist/denylist.
- Optional team profile.
- Approval policy.
- Verification command.
- Memory usage policy.

### File Format

Prefer markdown with frontmatter for workspace playbooks because it is readable and editable in the existing editor.

Example:

```md
---
name: Fix failing tests
mode: goal
model_policy: default_goal
tools:
  bash: true
  edit_file: true
  web_search: false
approval:
  before_commit: true
verification:
  command: npm test
memory:
  include_project_memory: true
---

Find the failing tests, identify the smallest safe fix, implement it, and run the relevant verification.

Before editing, inspect the failure output and the related source files.
After editing, summarize the changed behavior and remaining risk.
```

### UI Plan

Add a `Playbooks` section.

List panel:

- Reuse conversation/list rows.
- Show name, scope, mode, last run status, last run time.
- Filter by workspace/global and mode.

Detail panel:

- Reuse `EditorPane.tsx` for the markdown/source view.
- Reuse `Markdown.tsx` for preview.
- Provide a compact form mode for non-technical editing, using existing settings-style controls.
- Run button starts a run and opens it in Run Center.

From a completed run:

- Add `Save as Playbook`.
- Pre-fill playbook from run objective, mode, tools used, model, verification commands, and final summary.
- Let the user edit before saving.

### Required Actions

- Define playbook schema.
- Add loader for global and workspace playbooks.
- Add parser/serializer for markdown frontmatter.
- Add manual playbook runner.
- Add save-from-run flow.
- Add validation errors surfaced in the UI.

### Implementation Notes

- Workspace playbooks should be normal files under `.daedalus/playbooks`.
- Global playbooks can live in the app config/store.
- Use existing file editing behavior where possible.
- Do not require playbooks to be perfect on first save; validation should be helpful and specific.

### Acceptance Criteria

- User can create a workspace playbook.
- User can edit it as markdown.
- User can run it manually.
- Running a playbook creates a run.
- Completed run can be saved as a playbook.
- Invalid playbooks show clear errors.
- Playbook UI reuses Daedalus editor/list patterns.

### Risks

- Playbooks can become too abstract too early.
- Users may expect a visual workflow builder.

### Mitigations

- Keep v1 playbooks text-first.
- Use templates for common coding tasks.
- Add visual editing later only after the schema stabilizes.

## Phase 3: Triggers

### Goal

Let playbooks run from coding-relevant events.

### User Value

Daedalus can react to project events without the user manually opening chat each time.

### Trigger Model

```text
Event -> Trigger -> Playbook -> Run -> Run Center
```

Triggers should never directly run arbitrary hidden prompts. They should always point to a visible playbook.

### Initial Trigger Types

Start with local triggers:

- Schedule.
- Filesystem.
- Git.
- Webhook.

Then add remote triggers:

- GitHub issue.
- GitHub PR.
- GitHub CI failure.

### Schedule Trigger

Use cases:

- Daily repo health check.
- Weekly changelog draft.
- Weekly dependency review.
- Morning issue triage.

Config:

- Frequency.
- Time.
- Timezone.
- Playbook.
- Workspace.
- Max concurrent runs.

### Filesystem Trigger

Use cases:

- When docs change, update related index.
- When API schema changes, update generated client.
- When package files change, run dependency review.

Config:

- Watch paths.
- Ignore paths.
- Debounce delay.
- Playbook.
- Require approval before edits.

### Git Trigger

Use cases:

- On branch switch, summarize worktree.
- Before commit, run preflight playbook.
- After commit, update changelog draft.
- On uncommitted changes for N minutes, ask agent to summarize.

Config:

- Event type.
- Branch pattern.
- Playbook.
- Dirty-worktree policy.

### Webhook Trigger

Use cases:

- Let external scripts start Daedalus work.
- Let CI send failure payloads.
- Let local tools trigger code review.

Config:

- Secret token.
- Allowed source.
- Playbook.
- Input mapping.

### UI Plan

Add a `Triggers` section.

List panel:

- Reuse rows with enabled/disabled status.
- Show type, playbook, last run, last error.

Detail panel:

- Settings-style form using existing controls.
- Last received events.
- Recent runs.
- Enable/disable toggle.
- Test trigger button.

Global safety bar:

- `Pause all triggers`.
- Clear indication when background automation is active.

### Required Actions

- Add trigger schema and persistence.
- Add trigger scheduler/service in Tauri.
- Add filesystem watcher with debounce.
- Add git event detection.
- Add local webhook endpoint or reuse Local API once Phase 5 exists.
- Add trigger-to-run creation.
- Add trigger audit events.

### Acceptance Criteria

- User can create a schedule trigger.
- User can create a filesystem trigger.
- Trigger starts a playbook run.
- Triggered run appears in Run Center.
- User can disable a trigger.
- User can pause all triggers.
- Trigger errors are visible.
- No trigger runs invisibly.

### Risks

- Background runs can surprise the user.
- File watchers can be noisy.
- Git detection can be platform-sensitive.

### Mitigations

- Default triggers to disabled until explicitly enabled.
- Require clear confirmation for edit-capable triggered runs.
- Debounce aggressively.
- Add concurrency limits.
- Add a visible background activity indicator.

## Phase 4: Project Memory

### Goal

Give Daedalus explicit, editable project memory that improves future coding runs.

### User Value

Agents stop rediscovering the same repo facts and user preferences. Good lessons from previous runs become durable.

### Memory Principles

- Memory is explicit.
- Memory is editable.
- Memory is scoped.
- Memory is source-linked when possible.
- Memory can be proposed by agents but approved by users.
- Memory should not become a hidden prompt landfill.

### Workspace Memory File

Suggested file:

```text
.daedalus/memory.md
```

Suggested structure:

```md
# Daedalus Project Memory

## Commands

- Frontend dev server:
- Typecheck:
- Tests:
- Rust tests:

## Architecture

- 

## Conventions

- 

## Deployment

- 

## Known Failures

- 

## User Preferences

- 

## Sensitive Paths

- 
```

### UI Plan

Add a `Memory` section.

Main behavior:

- Show approved memory as editable markdown.
- Show proposed memory entries as review cards.
- Each proposed entry has approve, edit, reject, archive.
- Link proposals back to source runs.

Use existing components:

- `EditorPane.tsx` for direct markdown editing.
- `Markdown.tsx` for preview.
- `FileChangeBlock.tsx` style for proposed additions.
- `ConversationList.tsx` style for categories or proposal list.

### Agent Behavior

At the end of significant runs, Daedalus can ask the agent to propose memory entries.

Examples:

- Test command discovered.
- Deployment command discovered.
- User corrected a repeated mistake.
- A failure root cause was identified.
- A repo convention was confirmed.
- A sensitive path should be avoided.

The agent should not auto-approve memory by default.

### Injection Strategy

Inject memory into future runs based on relevance:

- Always include small approved project memory.
- For larger memory, include relevant categories based on run type.
- Include memory source summaries only when useful.

Avoid bloating context. Memory should be concise.

### Required Actions

- Add workspace memory discovery.
- Add memory editor.
- Add proposed-memory lifecycle.
- Add memory injection into agent context.
- Add end-of-run memory proposal step.
- Add controls to disable memory per run or playbook.

### Acceptance Criteria

- User can enable workspace memory.
- `.daedalus/memory.md` is created.
- Agent can propose memory after a run.
- User can approve/edit/reject proposals.
- Approved memory is injected into future runs.
- User can disable memory for a playbook.
- Memory remains visible and editable.

### Risks

- Memory can become stale.
- Memory can become too verbose.
- Bad memory can degrade agent behavior.

### Mitigations

- Keep memory human-readable.
- Add last-used/source metadata in app store.
- Encourage short entries.
- Add archive controls.
- Let users disable memory per run.

## Phase 5: Local API

### Goal

Let local tools and scripts drive Daedalus.

### User Value

Daedalus can become part of the developer's local automation environment. Git hooks, shell scripts, CI mirrors, and companion apps can start and inspect agentic coding work.

### API Principles

- Localhost only by default.
- Disabled by default.
- Token required.
- Visible status in Settings.
- All API-started work appears in Run Center.
- API actions are audited as run events.

### Initial Endpoints

```text
GET  /health
GET  /runs
GET  /runs/:id
POST /runs
POST /runs/:id/cancel
POST /runs/:id/resume
POST /runs/:id/retry
GET  /playbooks
GET  /playbooks/:id
POST /playbooks/:id/run
GET  /triggers
POST /webhooks/:id
```

### Example API Run Request

```json
{
  "workspace": "/Users/maximevery/Daedalus",
  "mode": "goal",
  "objective": "Run the release preflight and summarize any blockers.",
  "playbook_id": "prepare-release",
  "inputs": {
    "branch": "main"
  }
}
```

### UI Plan

Settings section:

- Enable local API.
- Host and port.
- Token management.
- Copy example curl.
- Recent API requests.
- Revoke token.

Run Center:

- Runs started through API show source `Local API`.
- Timeline includes request metadata.

### Required Actions

- Add local HTTP server or extend existing remote service architecture.
- Add auth token.
- Add endpoint routing.
- Add serialization for runs/playbooks/triggers.
- Add API-created run source metadata.
- Add settings UI.

### Acceptance Criteria

- User can enable/disable Local API.
- API requires token.
- API can list runs.
- API can start a playbook.
- API can cancel a run.
- API-created runs appear in Run Center.
- API activity is visible in Settings or Run Center.

### Risks

- Local API increases attack surface.
- Users may accidentally expose it beyond localhost.

### Mitigations

- Bind to `127.0.0.1` by default.
- Warn before binding to other interfaces.
- Require token for all mutating endpoints.
- Allow quick disable.
- Log external source and request metadata.

## Phase 6: Connectors

### Goal

Connect Daedalus to coding-adjacent systems, starting with GitHub.

### User Value

Daedalus can participate in real software workflows: PR review, CI failure repair, issue triage, release notes, project coordination.

### Connector Rule

Connectors should not become separate mini-apps. They should feed triggers, provide tools, and enrich runs.

Connector events:

```text
Connector event -> Trigger -> Playbook -> Run -> Run Center
```

Connector actions:

```text
Run -> Connector tool/action -> Audited run event
```

### Connector Order

1. GitHub.
2. Linear.
3. Discord.
4. Slack.
5. Notion.

### GitHub Connector

Initial capabilities:

- Authenticate.
- Select repositories.
- Read issues.
- Read pull requests.
- Read PR diffs.
- Read CI status.
- Comment on PR.
- Create draft PR from local branch if needed.
- Trigger playbook on issue opened.
- Trigger playbook on PR opened.
- Trigger playbook on CI failed.

Initial playbooks:

- Review PR.
- Fix failing CI.
- Triage issue.
- Prepare release notes.

UI:

- Add GitHub section under Connectors.
- Reuse settings-style connection rows.
- Show connected account, selected repos, permissions, last sync.
- Show connector-triggered runs in Run Center.

### Linear Connector

Initial capabilities:

- Read assigned issues.
- Trigger playbook from issue.
- Post summary/comment.
- Link run to issue.

### Discord/Slack Connectors

Initial capabilities:

- Send run summary.
- Receive command to start playbook.
- Notify when approval is needed.
- Notify when run completes or fails.

Keep messaging connectors secondary. They should not distract from coding.

### Notion Connector

Initial capabilities:

- Write run summaries.
- Update project notes.
- Save architecture decisions.
- Export release notes.

### Required Actions

- Add connector abstraction.
- Add connector settings UI.
- Add GitHub auth.
- Add GitHub event polling or webhook support.
- Map connector events to triggers.
- Map connector actions to run events.
- Add connector-specific tools only where useful.

### Acceptance Criteria

- User can connect GitHub.
- User can select repos.
- GitHub PR/CI events can trigger playbooks.
- GitHub-triggered runs appear in Run Center.
- Daedalus can comment back with user approval.
- Connector errors are visible.

### Risks

- Connector scope can explode.
- Auth and permissions increase complexity.
- Remote events can create noisy runs.

### Mitigations

- Start GitHub-only.
- Make every connector capability explicit.
- Default external-triggered edit runs to approval-required.
- Add rate limits and concurrency limits.

## Cross-Phase Approval System

Approval gates should be consistent across playbooks, triggers, API, and connectors.

Approval points:

- Before editing files.
- Before running destructive shell commands.
- Before committing.
- Before pushing.
- Before commenting externally.
- Before opening PRs.
- Before running connector actions.

Approval policy options:

- `manual`: ask before sensitive actions.
- `trusted_local`: allow local edits but ask before external actions.
- `review_before_finish`: work autonomously but stop before final external side effect.
- `fully_autonomous`: only available for explicitly trusted playbooks/triggers.

UI:

- Reuse chat question/approval patterns.
- Approval requests appear in Run Center and current workspace.
- Background approval requests should be visible from a compact global indicator.

## Cross-Phase Permissions

Permissions should be attached to playbooks and triggers.

Examples:

- Can read files.
- Can edit files.
- Can run shell.
- Can use network.
- Can use MCP.
- Can use connectors.
- Can create commits.
- Can push.
- Can write external comments.

The existing tool toggle model is a good base. Playbooks can store tool policies using the same concept.

## Cross-Phase Observability

Every phase should enrich Run Center.

Run Center should eventually show:

- Objective.
- Source: user, playbook, trigger, API, connector.
- Mode.
- Model/provider.
- Token usage.
- Cost estimate when available.
- Files changed.
- Commands run.
- Tests run.
- Approvals requested.
- Approvals granted/denied.
- External actions.
- Memory proposed.
- Final summary.
- Error details.

## Cross-Phase Search

Search should work across:

- Runs.
- Playbooks.
- Trigger names.
- Memory entries.
- Files changed.
- Commands.
- Errors.
- Connector events.

This can reuse or extend existing search patterns, but the first version can be simple list filtering.

## Cross-Phase Templates

Ship a small set of built-in playbook templates.

Recommended templates:

- Fix failing tests.
- Review current diff.
- Review pull request.
- Prepare release.
- Update docs after changes.
- Security pass.
- Refactor with verification.
- Triage issue.
- Summarize branch.
- Dependency update review.

Templates should be editable after creation.

## Suggested Build Order

### Milestone 1: Run Center Foundation

Deliver:

- Run model.
- Run event model.
- Persistence.
- Goal run tracking.
- Team/swarm run tracking.
- Runs UI.
- Cancel/retry basics.

Do not deliver:

- Playbooks.
- Triggers.
- API.
- Connectors.

### Milestone 2: Manual Playbooks

Deliver:

- Playbook schema.
- Workspace playbook files.
- Playbook list/detail UI.
- Manual run.
- Save completed run as playbook.

Do not deliver:

- Triggers.
- Visual workflow builder.

### Milestone 3: First Triggers

Deliver:

- Schedule trigger.
- Filesystem trigger.
- Pause all triggers.
- Triggered runs in Run Center.
- Trigger error display.

Do not deliver:

- GitHub triggers yet.

### Milestone 4: Project Memory

Deliver:

- `.daedalus/memory.md`.
- Memory editor.
- Memory proposal cards.
- Approve/edit/reject flow.
- Memory injection into runs.

### Milestone 5: Local API

Deliver:

- Enable/disable API.
- Token auth.
- List runs.
- Start playbook.
- Cancel run.
- Webhook endpoint.

### Milestone 6: GitHub Connector

Deliver:

- GitHub auth.
- Repo selection.
- PR/issue/CI event reading.
- GitHub triggers.
- PR review and CI failure playbooks.
- Comment with approval.

### Milestone 7: Additional Connectors

Deliver based on demand:

- Linear for issue workflow.
- Discord/Slack for notifications and approvals.
- Notion for summaries and decision logs.

## First MVP Recommendation

The smallest version that proves the vision:

1. Run Center for Goal and Team runs.
2. Save run as playbook.
3. Manual playbook execution.
4. Schedule trigger.
5. Project memory file and editor.

This makes Daedalus clearly more than an IDE while staying faithful to the agentic coding harness identity.

## What To Avoid

- Do not build a generic automation canvas first.
- Do not add dozens of connectors before GitHub is excellent.
- Do not hide background runs.
- Do not auto-write memory silently.
- Do not make workflows opaque binary state.
- Do not make users leave the existing Daedalus workspace UI to inspect automation.
- Do not prioritize non-coding automations over software workflows.

## Long-Term Vision

The mature version of this plan makes Daedalus the local command center for coding agents:

- The user opens a workspace.
- Daedalus knows the project memory.
- The user can chat, plan, run goals, or launch teams.
- Successful work becomes playbooks.
- Playbooks can run manually or from triggers.
- Every run is traceable.
- External systems can call Daedalus through a local API.
- Connectors bring coding events into the same runtime.
- The UI remains one coherent Daedalus workbench.

That is the best combination of Daedalus and AGNT-style OS functions: not a generic agent OS, but an OS layer purpose-built for agentic coding.
