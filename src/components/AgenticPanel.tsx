import { useCallback, useEffect, useRef, useState } from "react";
import { Icon } from "@iconify/react";
import { api } from "../lib/ipc";
import { Markdown } from "./chat/Markdown";
import type { RunSummary, Run, RunEvent, RunStatus, RunMode, PlaybookSummary, Playbook, PlaybookFrontmatter, Trigger, TriggerType, MemoryEntry, MemoryCategory, ApiSettings, GitHubSettings, GitHubRepo, GitHubPullRequest, GitHubIssue, GitHubCheckRun } from "../types";

const noopOpenFile = () => {};

// --------------- Sub-section types ---------------

type AgenticSection = "runs" | "playbooks" | "triggers" | "memory" | "connectors";

const SECTIONS: { key: AgenticSection; label: string; icon: string }[] = [
  { key: "runs", label: "Runs", icon: "solar:play-circle-linear" },
  { key: "playbooks", label: "Playbooks", icon: "solar:notebook-linear" },
  { key: "triggers", label: "Triggers", icon: "solar:alarm-linear" },
  { key: "memory", label: "Memory", icon: "solar:brain-linear" },
  { key: "connectors", label: "Connectors", icon: "solar:plug-circle-linear" },
];

// --------------- Status helpers ---------------

const STATUS_ICONS: Record<RunStatus, { icon: string; color: string }> = {
  queued: { icon: "solar:clock-circle-linear", color: "var(--text-3)" },
  running: { icon: "solar:play-bold", color: "var(--accent)" },
  waiting: { icon: "solar:pause-circle-linear", color: "var(--text-2)" },
  failed: { icon: "solar:danger-triangle-bold", color: "var(--red)" },
  cancelled: { icon: "solar:close-circle-bold", color: "var(--text-3)" },
  completed: { icon: "solar:check-circle-bold", color: "var(--green)" },
};

const MODE_LABELS: Record<RunMode, string> = {
  act: "Act",
  plan: "Plan",
  goal: "Goal",
  team: "Team",
  swarm: "Swarm",
};

const STATUS_FILTERS: { key: RunStatus | "all"; label: string }[] = [
  { key: "all", label: "All" },
  { key: "running", label: "Running" },
  { key: "queued", label: "Queued" },
  { key: "waiting", label: "Waiting" },
  { key: "completed", label: "Done" },
  { key: "failed", label: "Failed" },
  { key: "cancelled", label: "Cancelled" },
];

function formatRelativeTime(ms: number): string {
  const now = Date.now();
  const diff = now - ms;
  if (diff < 60_000) return "just now";
  if (diff < 3_600_000) return `${Math.floor(diff / 60_000)}m ago`;
  if (diff < 86_400_000) return `${Math.floor(diff / 3_600_000)}h ago`;
  return new Date(ms).toLocaleDateString();
}

function formatDuration(startMs: number, endMs: number | null): string {
  const end = endMs ?? Date.now();
  const diff = end - startMs;
  if (diff < 1000) return `${diff}ms`;
  if (diff < 60_000) return `${(diff / 1000).toFixed(1)}s`;
  if (diff < 3_600_000) return `${Math.floor(diff / 60_000)}m ${Math.floor((diff % 60_000) / 1000)}s`;
  return `${Math.floor(diff / 3_600_000)}h ${Math.floor((diff % 3_600_000) / 60_000)}m`;
}

// --------------- Event type helpers ---------------

const EVENT_TYPE_ICONS: Record<string, string> = {
  run_created: "solar:add-circle-linear",
  run_started: "solar:play-bold",
  message: "solar:chat-round-linear",
  tool_started: "solar:wrench-linear",
  tool_finished: "solar:check-circle-linear",
  file_changed: "solar:file-text-linear",
  command_started: "solar:terminal-linear",
  command_finished: "solar:terminal-check-linear",
  plan_updated: "solar:notes-linear",
  task_created: "solar:add-square-linear",
  task_updated: "solar:checklist-linear",
  run_failed: "solar:danger-triangle-bold",
  run_cancelled: "solar:close-circle-bold",
  run_completed: "solar:check-circle-bold",
};

// --------------- Props ---------------

type Props = {
  workspacePath: string;
  active: boolean;
  onOpenConversation?: (id: string) => void;
};

// --------------- Main component ---------------

export function AgenticPanel({ workspacePath, active, onOpenConversation }: Props) {
  const [section, setSection] = useState<AgenticSection>("runs");

  return (
    <div className="agentic-panel">
      <div className="agentic-panel__nav">
        {SECTIONS.map((s) => (
          <button
            key={s.key}
            type="button"
            className="agentic-panel__nav-btn"
            data-active={section === s.key ? "true" : "false"}
            onClick={() => setSection(s.key)}
            title={s.label}
          >
            <Icon icon={s.icon} width={14} height={14} />
            <span>{s.label}</span>
          </button>
        ))}
      </div>
      <div className="agentic-panel__content">
        {section === "runs" && (
          <RunsSection
            workspacePath={workspacePath}
            active={active}
            onOpenConversation={onOpenConversation}
          />
        )}
        {section === "playbooks" && (
          <PlaybooksSection workspacePath={workspacePath} active={active} />
        )}
        {section === "triggers" && (
          <TriggersSection workspacePath={workspacePath} active={active} />
        )}
        {section === "memory" && (
          <MemorySection workspacePath={workspacePath} active={active} />
        )}
        {section === "connectors" && (
          <ConnectorsSection workspacePath={workspacePath} />
        )}
      </div>
    </div>
  );
}

// --------------- Placeholder section ---------------

function PlaceholderSection({ title, icon, description }: { title: string; icon: string; description: string }) {
  return (
    <div className="agentic-placeholder">
      <Icon icon={icon} width={32} height={32} />
      <span className="agentic-placeholder__title">{title}</span>
      <span className="agentic-placeholder__desc">{description}</span>
      <span className="agentic-placeholder__coming">Coming soon</span>
    </div>
  );
}

// --------------- Playbooks section ---------------

type PlaybooksSectionProps = {
  workspacePath: string;
  active: boolean;
};

function PlaybooksSection({ workspacePath, active }: PlaybooksSectionProps) {
  const [playbooks, setPlaybooks] = useState<PlaybookSummary[]>([]);
  const [selectedSlug, setSelectedSlug] = useState<string | null>(null);
  const [selectedPlaybook, setSelectedPlaybook] = useState<Playbook | null>(null);
  const [editing, setEditing] = useState(false);
  const [editName, setEditName] = useState("");
  const [editDescription, setEditDescription] = useState("");
  const [editMode, setEditMode] = useState("goal");
  const [editBody, setEditBody] = useState("");
  const [editVerificationCmd, setEditVerificationCmd] = useState("");
  const [isSaving, setIsSaving] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);
  const [isRunning, setIsRunning] = useState(false);

  const refreshPlaybooks = useCallback(async () => {
    if (!active) return;
    try {
      const result = await api.listPlaybooks(workspacePath);
      setPlaybooks(result.playbooks);
    } catch (err) {
      console.error("Failed to list playbooks:", err);
    }
  }, [workspacePath, active]);

  useEffect(() => { void refreshPlaybooks(); }, [refreshPlaybooks]);

  // Load playbook detail when selected
  useEffect(() => {
    if (!selectedSlug) {
      setSelectedPlaybook(null);
      setEditing(false);
      return;
    }
    let cancelled = false;
    api.getPlaybook(workspacePath, selectedSlug).then((result) => {
      if (cancelled) return;
      setSelectedPlaybook(result.playbook);
      if (result.playbook) {
        setEditName(result.playbook.frontmatter.name);
        setEditDescription(result.playbook.frontmatter.description);
        setEditMode(result.playbook.frontmatter.mode);
        setEditBody(result.playbook.body);
        setEditVerificationCmd(result.playbook.frontmatter.verification.command);
      }
    }).catch((err) => console.error("Failed to load playbook:", err));
    return () => { cancelled = true; };
  }, [workspacePath, selectedSlug]);

  const handleSave = useCallback(async () => {
    if (!selectedSlug || isSaving) return;
    setIsSaving(true);
    setSaveError(null);
    try {
      // Race the save against a 10s timeout to prevent infinite loading
      const savePromise = api.savePlaybook({
        workspacePath,
        slug: selectedSlug,
        name: editName,
        description: editDescription,
        mode: editMode,
        verification: { command: editVerificationCmd },
        body: editBody,
      });
      const timeoutPromise = new Promise<never>((_, reject) =>
        setTimeout(() => reject(new Error("Save timed out — check that the workspace path is accessible")), 10000)
      );
      await Promise.race([savePromise, timeoutPromise]);

      // Update the selected playbook in-place before switching to view mode
      setSelectedPlaybook((prev) => prev ? {
        ...prev,
        frontmatter: {
          ...prev.frontmatter,
          name: editName,
          description: editDescription,
          mode: editMode,
          verification: { command: editVerificationCmd },
        },
        body: editBody,
      } : prev);
      setEditing(false);
      void refreshPlaybooks();
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      console.error("Failed to save playbook:", msg);
      setSaveError(msg);
    } finally {
      setIsSaving(false);
    }
  }, [workspacePath, selectedSlug, editName, editDescription, editMode, editBody, editVerificationCmd, isSaving, refreshPlaybooks]);

  const handleCreate = useCallback(async () => {
    // Generate a unique slug with timestamp to avoid collisions
    const ts = Date.now().toString(36);
    const slug = `playbook-${ts}`;
    try {
      await api.savePlaybook({
        workspacePath,
        slug,
        name: "New Playbook",
        description: "",
        mode: "goal",
        body: "Describe what this playbook should do.",
      });
      await refreshPlaybooks();
      setSelectedSlug(slug);
      // Auto-enter edit mode for new playbooks
      setEditName("New Playbook");
      setEditDescription("");
      setEditMode("goal");
      setEditBody("Describe what this playbook should do.");
      setEditVerificationCmd("");
      setEditing(true);
    } catch (err) {
      console.error("Failed to create playbook:", err);
    }
  }, [workspacePath, refreshPlaybooks]);

  const handleDelete = useCallback(async (slug: string) => {
    try {
      await api.deletePlaybook(workspacePath, slug);
      if (selectedSlug === slug) {
        setSelectedSlug(null);
        setSelectedPlaybook(null);
      }
      void refreshPlaybooks();
    } catch (err) {
      console.error("Failed to delete playbook:", err);
    }
  }, [workspacePath, selectedSlug, refreshPlaybooks]);

  const handleRun = useCallback(async () => {
    if (!selectedSlug || isRunning) return;
    setIsRunning(true);
    try {
      await api.runPlaybook(workspacePath, selectedSlug);
    } catch (err) {
      console.error("Failed to run playbook:", err);
    } finally {
      setIsRunning(false);
    }
  }, [workspacePath, selectedSlug, isRunning]);

  return (
    <div className="playbooks-section">
      {/* Left: playbook list */}
      <div className="playbooks-list">
        <div className="playbooks-list__header">
          <span className="playbooks-list__count">{playbooks.length} playbook{playbooks.length !== 1 ? "s" : ""}</span>
          <button
            type="button"
            className="playbooks-list__add-btn"
            onClick={() => void handleCreate()}
            title="New playbook"
          >
            <Icon icon="solar:add-square-linear" width={14} height={14} />
          </button>
        </div>
        <div className="playbooks-list__body">
          {playbooks.length === 0 && (
            <div className="playbooks-empty">
              <Icon icon="solar:notebook-linear" width={20} height={20} />
              <span>No playbooks</span>
              <span className="playbooks-empty__hint">Create one to save reusable coding workflows</span>
            </div>
          )}
          {playbooks.map((pb) => {
            const isSelected = selectedSlug === pb.slug;
            return (
              <div
                key={pb.slug}
                className="playbook-row"
                data-active={isSelected ? "true" : "false"}
                onClick={() => setSelectedSlug(pb.slug)}
              >
                <span className="playbook-row__icon">
                  <Icon icon="solar:notebook-linear" width={14} height={14} />
                </span>
                <span className="playbook-row__body">
                  <span className="playbook-row__name" title={pb.name}>{pb.name}</span>
                  <span className="playbook-row__meta">
                    <span className="playbook-row__mode">{pb.mode}</span>
                    <span className="playbook-row__time">{formatRelativeTime(pb.updated_at_ms)}</span>
                  </span>
                </span>
                <button
                  className="playbook-row__delete"
                  onClick={(e) => { e.stopPropagation(); void handleDelete(pb.slug); }}
                  title="Delete"
                >
                  <Icon icon="solar:trash-bin-minimalistic-linear" width={12} height={12} />
                </button>
              </div>
            );
          })}
        </div>
      </div>

      {/* Right: playbook detail */}
      <div className="playbooks-detail">
        {!selectedSlug ? (
          <div className="playbooks-detail__empty">
            <Icon icon="solar:sidebar-minimalistic-linear" width={24} height={24} />
            <span>Select a playbook</span>
          </div>
        ) : editing ? (
          /* Edit mode — show even if selectedPlaybook hasn't loaded yet (new playbook) */
          <div className="playbook-edit">
            <div className="playbook-edit__header">
              <span className="playbook-edit__title">Edit Playbook</span>
              <div className="playbook-edit__actions">
                <button type="button" className="run-action-btn" onClick={() => setEditing(false)}>Cancel</button>
                <button type="button" className="run-action-btn" onClick={() => void handleSave()} disabled={isSaving}>
                  {isSaving ? "Saving..." : "Save"}
                </button>
              </div>
            </div>
            {saveError && (
              <div className="playbook-edit__error">{saveError}</div>
            )}
            <div className="playbook-edit__fields">
              <label className="playbook-field">
                <span className="playbook-field__label">Name</span>
                <input
                  className="playbook-field__input"
                  value={editName}
                  onChange={(e) => setEditName(e.target.value)}
                />
              </label>
              <label className="playbook-field">
                <span className="playbook-field__label">Description</span>
                <input
                  className="playbook-field__input"
                  value={editDescription}
                  onChange={(e) => setEditDescription(e.target.value)}
                />
              </label>
              <label className="playbook-field">
                <span className="playbook-field__label">Mode</span>
                <select
                  className="playbook-field__select"
                  value={editMode}
                  onChange={(e) => setEditMode(e.target.value)}
                >
                  <option value="act">Act</option>
                  <option value="plan">Plan</option>
                  <option value="goal">Goal</option>
                  <option value="team">Team</option>
                  <option value="swarm">Swarm</option>
                </select>
              </label>
              <label className="playbook-field">
                <span className="playbook-field__label">Verification Command</span>
                <input
                  className="playbook-field__input"
                  value={editVerificationCmd}
                  onChange={(e) => setEditVerificationCmd(e.target.value)}
                  placeholder="e.g. npm test"
                />
              </label>
              <label className="playbook-field">
                <span className="playbook-field__label">Prompt / Instructions</span>
                <textarea
                  className="playbook-field__textarea"
                  value={editBody}
                  onChange={(e) => setEditBody(e.target.value)}
                  rows={8}
                />
              </label>
            </div>
          </div>
        ) : !selectedPlaybook ? (
          <div className="playbooks-detail__empty">
            <span className="playbooks-detail__spinner" />
            <span>Loading...</span>
          </div>
        ) : (
          /* View mode */
          <div className="playbook-detail">
            <div className="playbook-detail__header">
              <div className="playbook-detail__title-row">
                <Icon icon="solar:notebook-linear" width={16} height={16} />
                <span className="playbook-detail__title">{selectedPlaybook.frontmatter.name}</span>
              </div>
              {selectedPlaybook.frontmatter.description && (
                <span className="playbook-detail__desc">{selectedPlaybook.frontmatter.description}</span>
              )}
              <div className="playbook-detail__meta-row">
                <span className="run-detail__badge">{selectedPlaybook.frontmatter.mode}</span>
                {selectedPlaybook.frontmatter.verification.command && (
                  <span className="run-detail__badge run-detail__badge--muted">
                    ✓ {selectedPlaybook.frontmatter.verification.command}
                  </span>
                )}
              </div>
              <div className="playbook-detail__actions">
                <button type="button" className="run-action-btn" onClick={() => setEditing(true)}>
                  <Icon icon="solar:pen-linear" width={13} height={13} />
                  <span>Edit</span>
                </button>
                <button
                  type="button"
                  className="run-action-btn run-action-btn--accent"
                  onClick={() => void handleRun()}
                  disabled={isRunning}
                >
                  <Icon icon="solar:play-bold" width={13} height={13} />
                  <span>{isRunning ? "Starting..." : "Run"}</span>
                </button>
              </div>
            </div>
            <div className="playbook-detail__body">
              {selectedPlaybook.body ? (
                <Markdown text={selectedPlaybook.body} onOpenFile={noopOpenFile} />
              ) : (
                <div className="playbook-detail__no-body">No instructions defined</div>
              )}
            </div>
          </div>
        )}
      </div>
    </div>
  );
}

// --------------- Runs section ---------------

function RunsSection({ workspacePath, active, onOpenConversation }: Props) {
  const [runs, setRuns] = useState<RunSummary[]>([]);
  const [statusFilter, setStatusFilter] = useState<RunStatus | "all">("all");
  const [selectedRunId, setSelectedRunId] = useState<string | null>(null);
  const [selectedRun, setSelectedRun] = useState<Run | null>(null);
  const [events, setEvents] = useState<RunEvent[]>([]);
  const [loading, setLoading] = useState(false);
  const refreshTimerRef = useRef<ReturnType<typeof setInterval> | null>(null);

  const refreshRuns = useCallback(async () => {
    if (!active) return;
    try {
      const filter = statusFilter === "all" ? null : statusFilter;
      const result = await api.listRuns(workspacePath, filter, 200);
      setRuns(result.runs);
    } catch (err) {
      console.error("Failed to list runs:", err);
    }
  }, [workspacePath, active, statusFilter]);

  // Load runs on mount and when filter changes
  useEffect(() => {
    void refreshRuns();
  }, [refreshRuns]);

  // Auto-refresh while there are running/queued runs
  useEffect(() => {
    if (!active) {
      if (refreshTimerRef.current) {
        clearInterval(refreshTimerRef.current);
        refreshTimerRef.current = null;
      }
      return;
    }
    const hasActive = runs.some((r) => r.status === "running" || r.status === "queued" || r.status === "waiting");
    if (hasActive && !refreshTimerRef.current) {
      refreshTimerRef.current = setInterval(() => void refreshRuns(), 3000);
    } else if (!hasActive && refreshTimerRef.current) {
      clearInterval(refreshTimerRef.current);
      refreshTimerRef.current = null;
    }
    return () => {
      if (refreshTimerRef.current) {
        clearInterval(refreshTimerRef.current);
        refreshTimerRef.current = null;
      }
    };
  }, [active, runs, refreshRuns]);

  // Load run detail when selected
  useEffect(() => {
    if (!selectedRunId) {
      setSelectedRun(null);
      setEvents([]);
      return;
    }
    let cancelled = false;
    setLoading(true);
    Promise.all([api.getRun(selectedRunId), api.getRunEvents(selectedRunId, 500)])
      .then(([runResult, eventsResult]) => {
        if (cancelled) return;
        setSelectedRun(runResult.run);
        setEvents(eventsResult.events);
        setLoading(false);
      })
      .catch((err) => {
        console.error("Failed to load run detail:", err);
        if (!cancelled) setLoading(false);
      });
    return () => { cancelled = true; };
  }, [selectedRunId]);

  const handleCancel = useCallback(async (runId: string) => {
    try {
      await api.cancelRun(runId);
      void refreshRuns();
      if (selectedRunId === runId) {
        // Reload the run detail
        const result = await api.getRun(runId);
        setSelectedRun(result.run);
      }
    } catch (err) {
      console.error("Failed to cancel run:", err);
    }
  }, [refreshRuns, selectedRunId]);

  return (
    <div className="runs-section">
      {/* Left: run list */}
      <div className="runs-list">
        <div className="runs-list__filters">
          {STATUS_FILTERS.map((f) => (
            <button
              key={f.key}
              type="button"
              className="runs-filter-btn"
              data-active={statusFilter === f.key ? "true" : "false"}
              onClick={() => setStatusFilter(f.key)}
            >
              {f.label}
            </button>
          ))}
        </div>
        <div className="runs-list__body">
          {runs.length === 0 && (
            <div className="runs-empty">
              <Icon icon="solar:play-circle-linear" width={20} height={20} />
              <span>No runs yet</span>
            </div>
          )}
          {runs.map((run) => {
            const statusInfo = STATUS_ICONS[run.status];
            const isSelected = selectedRunId === run.id;
            return (
              <div
                key={run.id}
                className="run-row"
                data-active={isSelected ? "true" : "false"}
                onClick={() => setSelectedRunId(run.id)}
              >
                <span className="run-row__status" style={{ color: statusInfo.color }}>
                  <Icon icon={statusInfo.icon} width={14} height={14} />
                </span>
                <span className="run-row__body">
                  <span className="run-row__objective" title={run.objective}>
                    {run.objective || "Untitled run"}
                  </span>
                  <span className="run-row__meta">
                    <span className="run-row__mode">{MODE_LABELS[run.mode]}</span>
                    {run.files_changed_count > 0 && (
                      <span className="run-row__stat">
                        <Icon icon="solar:file-text-linear" width={10} height={10} />
                        {run.files_changed_count}
                      </span>
                    )}
                    {run.commands_run_count > 0 && (
                      <span className="run-row__stat">
                        <Icon icon="solar:terminal-linear" width={10} height={10} />
                        {run.commands_run_count}
                      </span>
                    )}
                    <span className="run-row__time">{formatRelativeTime(run.updated_at_ms)}</span>
                  </span>
                </span>
              </div>
            );
          })}
        </div>
      </div>

      {/* Right: run detail */}
      <div className="runs-detail">
        {!selectedRunId ? (
          <div className="runs-detail__empty">
            <Icon icon="solar:sidebar-minimalistic-linear" width={24} height={24} />
            <span>Select a run to view details</span>
          </div>
        ) : loading ? (
          <div className="runs-detail__empty">
            <span className="runs-detail__spinner" />
            <span>Loading...</span>
          </div>
        ) : selectedRun ? (
          <RunDetailView
            run={selectedRun}
            events={events}
            onCancel={() => void handleCancel(selectedRun.id)}
            onOpenConversation={onOpenConversation}
          />
        ) : (
          <div className="runs-detail__empty">
            <span>Run not found</span>
          </div>
        )}
      </div>
    </div>
  );
}

// --------------- Run detail view ---------------

function RunDetailView({
  run,
  events,
  onCancel,
  onOpenConversation,
}: {
  run: Run;
  events: RunEvent[];
  onCancel: () => void;
  onOpenConversation?: (id: string) => void;
}) {
  const statusInfo = STATUS_ICONS[run.status];
  const isActive = run.status === "running" || run.status === "queued" || run.status === "waiting";

  return (
    <div className="run-detail">
      {/* Header */}
      <div className="run-detail__header">
        <div className="run-detail__title-row">
          <span className="run-detail__status" style={{ color: statusInfo.color }}>
            <Icon icon={statusInfo.icon} width={16} height={16} />
          </span>
          <span className="run-detail__title">{run.objective || "Untitled run"}</span>
        </div>
        <div className="run-detail__meta-row">
          <span className="run-detail__badge">{MODE_LABELS[run.mode]}</span>
          {run.provider && run.model && (
            <span className="run-detail__badge run-detail__badge--muted">
              {run.provider}/{run.model}
            </span>
          )}
          <span className="run-detail__duration">
            {formatDuration(run.started_at_ms, run.completed_at_ms)}
          </span>
          <span className="run-detail__time">
            {new Date(run.started_at_ms).toLocaleString()}
          </span>
        </div>
        <div className="run-detail__actions">
          {isActive && (
            <button type="button" className="run-action-btn run-action-btn--danger" onClick={onCancel}>
              <Icon icon="solar:stop-bold" width={13} height={13} />
              <span>Stop</span>
            </button>
          )}
          <button
            type="button"
            className="run-action-btn"
            onClick={() => onOpenConversation?.(run.conversation_id)}
            title="Open conversation"
          >
            <Icon icon="solar:chat-round-dots-linear" width={13} height={13} />
            <span>Conversation</span>
          </button>
        </div>
      </div>

      {/* Stats bar */}
      <div className="run-detail__stats">
        {run.files_changed.length > 0 && (
          <div className="run-detail__stat">
            <Icon icon="solar:file-text-linear" width={13} height={13} />
            <span>{run.files_changed.length} file{run.files_changed.length !== 1 ? "s" : ""} changed</span>
          </div>
        )}
        {run.commands_run.length > 0 && (
          <div className="run-detail__stat">
            <Icon icon="solar:terminal-linear" width={13} height={13} />
            <span>{run.commands_run.length} command{run.commands_run.length !== 1 ? "s" : ""}</span>
          </div>
        )}
        {run.error && (
          <div className="run-detail__stat run-detail__stat--error">
            <Icon icon="solar:danger-triangle-bold" width={13} height={13} />
            <span>{run.error}</span>
          </div>
        )}
      </div>

      {/* Summary */}
      {run.summary && (
        <div className="run-detail__summary">
          <Markdown text={run.summary} onOpenFile={noopOpenFile} />
        </div>
      )}

      {/* Events timeline */}
      <div className="run-detail__timeline">
        <div className="run-detail__timeline-header">Timeline</div>
        {events.length === 0 ? (
          <div className="run-detail__timeline-empty">No events recorded</div>
        ) : (
          <div className="run-detail__events">
            {events.map((event) => (
              <RunEventRow key={event.id} event={event} />
            ))}
          </div>
        )}
      </div>

      {/* Files changed */}
      {run.files_changed.length > 0 && (
        <div className="run-detail__files">
          <div className="run-detail__files-header">Files Changed</div>
          {run.files_changed.map((file) => (
            <div key={file} className="run-detail__file">
              <Icon icon="solar:file-text-linear" width={12} height={12} />
              <span>{file}</span>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

// --------------- Event row ---------------

function RunEventRow({ event }: { event: RunEvent }) {
  const icon = EVENT_TYPE_ICONS[event.event_type] ?? "solar:circle-linear";
  const isError = event.is_error;

  return (
    <div className="run-event" data-error={isError ? "true" : "false"}>
      <span className="run-event__icon">
        <Icon icon={icon} width={12} height={12} />
      </span>
      <span className="run-event__body">
        <span className="run-event__title">
          {event.title ?? event.event_type.replace(/_/g, " ")}
        </span>
        {event.file_path && (
          <span className="run-event__file">{event.file_path}</span>
        )}
        {event.command && (
          <span className="run-event__cmd">$ {event.command}</span>
        )}
      </span>
      <span className="run-event__time">
        {new Date(event.timestamp_ms).toLocaleTimeString()}
      </span>
    </div>
  );
}

// --------------- Triggers section ---------------

type TriggersSectionProps = {
  workspacePath: string;
  active: boolean;
};

const TRIGGER_TYPE_ICONS: Record<TriggerType, string> = {
  schedule: "solar:clock-circle-linear",
  filesystem: "solar:folder-with-files-linear",
  git: "solar:git-branch-linear",
  github: "solar:programming-linear",
  webhook: "solar:link-round-angle-linear",
  app: "solar:widget-linear",
};

function TriggersSection({ workspacePath, active }: TriggersSectionProps) {
  const [triggers, setTriggers] = useState<Trigger[]>([]);
  const [allPaused, setAllPaused] = useState(false);
  const [creating, setCreating] = useState(false);
  const [newName, setNewName] = useState("");
  const [newType, setNewType] = useState<"schedule" | "filesystem">("schedule");
  const [newCron, setNewCron] = useState("0 9 * * 1-5");
  const [newPattern, setNewPattern] = useState("src/**/*.ts");
  const [newPlaybookSlug, setNewPlaybookSlug] = useState("");
  const [playbooks, setPlaybooks] = useState<PlaybookSummary[]>([]);

  const refreshTriggers = useCallback(async () => {
    if (!active) return;
    try {
      const result = await api.listTriggers(workspacePath);
      setTriggers(result.triggers);
      setAllPaused(result.all_paused);
    } catch (err) {
      console.error("Failed to list triggers:", err);
    }
  }, [workspacePath, active]);

  const refreshPlaybooks = useCallback(async () => {
    if (!active) return;
    try {
      const result = await api.listPlaybooks(workspacePath);
      setPlaybooks(result.playbooks);
      if (result.playbooks.length > 0 && !newPlaybookSlug) {
        setNewPlaybookSlug(result.playbooks[0].slug);
      }
    } catch (err) {
      console.error("Failed to list playbooks for triggers:", err);
    }
  }, [workspacePath, active, newPlaybookSlug]);

  useEffect(() => { void refreshTriggers(); }, [refreshTriggers]);
  useEffect(() => { void refreshPlaybooks(); }, [refreshPlaybooks]);

  const handleToggleEnabled = useCallback(async (triggerId: string, enabled: boolean) => {
    try {
      await api.setTriggerEnabled(workspacePath, triggerId, enabled);
      void refreshTriggers();
    } catch (err) {
      console.error("Failed to toggle trigger:", err);
    }
  }, [workspacePath, refreshTriggers]);

  const handlePauseAll = useCallback(async () => {
    try {
      await api.setAllTriggersPaused(workspacePath, !allPaused);
      void refreshTriggers();
    } catch (err) {
      console.error("Failed to pause triggers:", err);
    }
  }, [workspacePath, allPaused, refreshTriggers]);

  const handleDelete = useCallback(async (triggerId: string) => {
    try {
      await api.deleteTrigger(workspacePath, triggerId);
      void refreshTriggers();
    } catch (err) {
      console.error("Failed to delete trigger:", err);
    }
  }, [workspacePath, refreshTriggers]);

  const handleCreate = useCallback(async () => {
    if (!newName || !newPlaybookSlug) return;
    try {
      await api.saveTrigger({
        workspacePath,
        name: newName,
        triggerType: newType,
        playbookSlug: newPlaybookSlug,
        config: newType === "schedule"
          ? { cron: newCron }
          : { pattern: newPattern, eventTypes: ["any"], debounceMs: 5000 },
      });
      setCreating(false);
      setNewName("");
      void refreshTriggers();
    } catch (err) {
      console.error("Failed to create trigger:", err);
    }
  }, [workspacePath, newName, newType, newPlaybookSlug, newCron, newPattern, refreshTriggers]);

  return (
    <div className="triggers-section">
      <div className="triggers-header">
        <div className="triggers-header__left">
          <span className="triggers-header__count">
            {triggers.length} trigger{triggers.length !== 1 ? "s" : ""}
          </span>
          {allPaused && (
            <span className="triggers-header__paused-badge">All paused</span>
          )}
        </div>
        <div className="triggers-header__actions">
          {triggers.length > 0 && (
            <button
              type="button"
              className="triggers-header__btn"
              onClick={() => void handlePauseAll()}
              title={allPaused ? "Unpause all" : "Pause all"}
            >
              <Icon
                icon={allPaused ? "solar:play-bold" : "solar:pause-bold"}
                width={13}
                height={13}
              />
              <span>{allPaused ? "Unpause" : "Pause all"}</span>
            </button>
          )}
          <button
            type="button"
            className="triggers-header__btn"
            onClick={() => setCreating(!creating)}
            title="New trigger"
          >
            <Icon icon="solar:add-square-linear" width={14} height={14} />
          </button>
        </div>
      </div>

      {/* Create form */}
      {creating && (
        <div className="trigger-create">
          <div className="trigger-create__fields">
            <label className="playbook-field">
              <span className="playbook-field__label">Name</span>
              <input
                className="playbook-field__input"
                value={newName}
                onChange={(e) => setNewName(e.target.value)}
                placeholder="e.g. Daily test run"
              />
            </label>
            <label className="playbook-field">
              <span className="playbook-field__label">Type</span>
              <select
                className="playbook-field__select"
                value={newType}
                onChange={(e) => setNewType(e.target.value as "schedule" | "filesystem")}
              >
                <option value="schedule">Schedule (cron)</option>
                <option value="filesystem">Filesystem (file watcher)</option>
              </select>
            </label>
            {newType === "schedule" && (
              <label className="playbook-field">
                <span className="playbook-field__label">Cron Expression</span>
                <input
                  className="playbook-field__input"
                  value={newCron}
                  onChange={(e) => setNewCron(e.target.value)}
                  placeholder="0 9 * * 1-5"
                />
                <span className="trigger-create__hint">min hour day month weekday — e.g. "0 9 * * 1-5" = weekdays at 9am</span>
              </label>
            )}
            {newType === "filesystem" && (
              <label className="playbook-field">
                <span className="playbook-field__label">File Pattern</span>
                <input
                  className="playbook-field__input"
                  value={newPattern}
                  onChange={(e) => setNewPattern(e.target.value)}
                  placeholder="src/**/*.ts"
                />
              </label>
            )}
            <label className="playbook-field">
              <span className="playbook-field__label">Playbook</span>
              <select
                className="playbook-field__select"
                value={newPlaybookSlug}
                onChange={(e) => setNewPlaybookSlug(e.target.value)}
              >
                {playbooks.length === 0 && <option value="">No playbooks available</option>}
                {playbooks.map((pb) => (
                  <option key={pb.slug} value={pb.slug}>{pb.name}</option>
                ))}
              </select>
            </label>
          </div>
          <div className="trigger-create__actions">
            <button type="button" className="run-action-btn" onClick={() => setCreating(false)}>Cancel</button>
            <button
              type="button"
              className="run-action-btn run-action-btn--accent"
              onClick={() => void handleCreate()}
              disabled={!newName || !newPlaybookSlug}
            >
              Create
            </button>
          </div>
        </div>
      )}

      {/* Trigger list */}
      <div className="triggers-list">
        {triggers.length === 0 && !creating && (
          <div className="triggers-empty">
            <Icon icon="solar:alarm-linear" width={24} height={24} />
            <span>No triggers</span>
            <span className="triggers-empty__hint">Create triggers to auto-run playbooks from schedules or file changes</span>
          </div>
        )}
        {triggers.map((trigger) => (
          <div
            key={trigger.id}
            className="trigger-row"
            data-enabled={trigger.enabled ? "true" : "false"}
          >
            <div className="trigger-row__main">
              <span className="trigger-row__icon">
                <Icon icon={TRIGGER_TYPE_ICONS[trigger.trigger_type] ?? "solar:circle-linear"} width={16} height={16} />
              </span>
              <div className="trigger-row__info">
                <span className="trigger-row__name">{trigger.name}</span>
                <span className="trigger-row__meta">
                  <span className="trigger-row__type">{trigger.trigger_type}</span>
                  <span className="trigger-row__playbook">→ {trigger.playbook_slug}</span>
                  {trigger.config.type === "schedule" && (
                    <span className="trigger-row__cron">{trigger.config.config.cron}</span>
                  )}
                  {trigger.config.type === "filesystem" && (
                    <span className="trigger-row__pattern">{trigger.config.config.pattern}</span>
                  )}
                </span>
                {trigger.last_error && (
                  <span className="trigger-row__error">⚠ {trigger.last_error}</span>
                )}
                {trigger.last_run_at_ms && (
                  <span className="trigger-row__last-run">
                    Last run: {formatRelativeTime(trigger.last_run_at_ms)}
                  </span>
                )}
              </div>
              <div className="trigger-row__actions">
                <button
                  type="button"
                  className="trigger-row__toggle"
                  onClick={() => void handleToggleEnabled(trigger.id, !trigger.enabled)}
                  title={trigger.enabled ? "Disable" : "Enable"}
                >
                  <Icon
                    icon={trigger.enabled ? "solar:toggle-on-bold" : "solar:toggle-off-linear"}
                    width={22}
                    height={22}
                  />
                </button>
                <button
                  type="button"
                  className="trigger-row__delete"
                  onClick={() => void handleDelete(trigger.id)}
                  title="Delete"
                >
                  <Icon icon="solar:trash-bin-minimalistic-linear" width={14} height={14} />
                </button>
              </div>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}

// --------------- Memory section ---------------

type MemorySectionProps = {
  workspacePath: string;
  active: boolean;
};

const MEMORY_CATEGORIES: { key: MemoryCategory; label: string; icon: string }[] = [
  { key: "commands", label: "Commands", icon: "solar:terminal-linear" },
  { key: "architecture", label: "Architecture", icon: "solar:layers-linear" },
  { key: "conventions", label: "Conventions", icon: "solar:document-text-linear" },
  { key: "testing", label: "Testing", icon: "solar:checklist-linear" },
  { key: "deployment", label: "Deployment", icon: "solar:rocket-linear" },
  { key: "security", label: "Security", icon: "solar:shield-linear" },
  { key: "user_preferences", label: "Preferences", icon: "solar:settings-linear" },
  { key: "known_failures", label: "Known Failures", icon: "solar:danger-triangle-linear" },
  { key: "sensitive_paths", label: "Sensitive Paths", icon: "solar:folder-security-linear" },
  { key: "playbook_notes", label: "Playbook Notes", icon: "solar:notebook-linear" },
];

function MemorySection({ workspacePath, active }: MemorySectionProps) {
  const [entries, setEntries] = useState<MemoryEntry[]>([]);
  const [statusFilter, setStatusFilter] = useState<string>("approved");
  const [categoryFilter, setCategoryFilter] = useState<string>("");
  const [adding, setAdding] = useState(false);
  const [newCategory, setNewCategory] = useState<MemoryCategory>("conventions");
  const [newContent, setNewContent] = useState("");
  const [editingId, setEditingId] = useState<string | null>(null);
  const [editContent, setEditContent] = useState("");

  const refreshEntries = useCallback(async () => {
    if (!active) return;
    try {
      const result = await api.listMemory(
        workspacePath,
        statusFilter || null,
        categoryFilter || null,
      );
      setEntries(result.entries);
    } catch (err) {
      console.error("Failed to list memory entries:", err);
    }
  }, [workspacePath, active, statusFilter, categoryFilter]);

  useEffect(() => { void refreshEntries(); }, [refreshEntries]);

  const handleAdd = useCallback(async () => {
    if (!newContent.trim()) return;
    try {
      await api.addMemory({
        workspacePath,
        category: newCategory,
        content: newContent.trim(),
        status: "approved",
      });
      setAdding(false);
      setNewContent("");
      void refreshEntries();
    } catch (err) {
      console.error("Failed to add memory entry:", err);
    }
  }, [workspacePath, newCategory, newContent, refreshEntries]);

  const handleApprove = useCallback(async (id: string) => {
    try {
      await api.updateMemory({ id, status: "approved" });
      void refreshEntries();
    } catch (err) {
      console.error("Failed to approve memory entry:", err);
    }
  }, [refreshEntries]);

  const handleReject = useCallback(async (id: string) => {
    try {
      await api.deleteMemory(id);
      void refreshEntries();
    } catch (err) {
      console.error("Failed to reject memory entry:", err);
    }
  }, [refreshEntries]);

  const handleSaveEdit = useCallback(async (id: string) => {
    try {
      await api.updateMemory({ id, content: editContent });
      setEditingId(null);
      void refreshEntries();
    } catch (err) {
      console.error("Failed to update memory entry:", err);
    }
  }, [editContent, refreshEntries]);

  const handleDelete = useCallback(async (id: string) => {
    try {
      await api.deleteMemory(id);
      void refreshEntries();
    } catch (err) {
      console.error("Failed to delete memory entry:", err);
    }
  }, [refreshEntries]);

  const proposedCount = entries.filter((e) => e.status === "proposed").length;

  return (
    <div className="memory-section">
      <div className="memory-header">
        <div className="memory-header__left">
          <span className="memory-header__count">{entries.length} memor{entries.length !== 1 ? "ies" : "y"}</span>
          {proposedCount > 0 && statusFilter !== "proposed" && (
            <button
              type="button"
              className="memory-header__proposal-badge"
              onClick={() => setStatusFilter("proposed")}
            >
              {proposedCount} proposal{proposedCount !== 1 ? "s" : ""}
            </button>
          )}
        </div>
        <div className="memory-header__actions">
          <select
            className="memory-header__filter"
            value={statusFilter}
            onChange={(e) => setStatusFilter(e.target.value)}
          >
            <option value="approved">Approved</option>
            <option value="proposed">Proposals</option>
            <option value="archived">Archived</option>
            <option value="">All</option>
          </select>
          <select
            className="memory-header__filter"
            value={categoryFilter}
            onChange={(e) => setCategoryFilter(e.target.value)}
          >
            <option value="">All categories</option>
            {MEMORY_CATEGORIES.map((c) => (
              <option key={c.key} value={c.key}>{c.label}</option>
            ))}
          </select>
          <button
            type="button"
            className="memory-header__btn"
            onClick={() => setAdding(!adding)}
            title="Add memory entry"
          >
            <Icon icon="solar:add-square-linear" width={14} height={14} />
          </button>
        </div>
      </div>

      {/* Add form */}
      {adding && (
        <div className="memory-add-form">
          <div className="memory-add-form__fields">
            <label className="playbook-field">
              <span className="playbook-field__label">Category</span>
              <select
                className="playbook-field__select"
                value={newCategory}
                onChange={(e) => setNewCategory(e.target.value as MemoryCategory)}
              >
                {MEMORY_CATEGORIES.map((c) => (
                  <option key={c.key} value={c.key}>{c.label}</option>
                ))}
              </select>
            </label>
            <label className="playbook-field">
              <span className="playbook-field__label">Content</span>
              <textarea
                className="playbook-field__textarea"
                value={newContent}
                onChange={(e) => setNewContent(e.target.value)}
                placeholder="What should Daedalus remember about this project?"
                rows={3}
              />
            </label>
          </div>
          <div className="memory-add-form__actions">
            <button type="button" className="run-action-btn" onClick={() => setAdding(false)}>Cancel</button>
            <button
              type="button"
              className="run-action-btn run-action-btn--accent"
              onClick={() => void handleAdd()}
              disabled={!newContent.trim()}
            >
              Add
            </button>
          </div>
        </div>
      )}

      {/* Entries list */}
      <div className="memory-list">
        {entries.length === 0 && !adding && (
          <div className="memory-empty">
            <Icon icon="solar:brain-linear" width={24} height={24} />
            <span>No {statusFilter ? statusFilter : ""} memory entries</span>
            <span className="memory-empty__hint">Memory entries help Daedalus remember project conventions, commands, and architecture</span>
          </div>
        )}
        {entries.map((entry) => {
          const cat = MEMORY_CATEGORIES.find((c) => c.key === entry.category);
          const isEditing = editingId === entry.id;
          return (
            <div key={entry.id} className="memory-row" data-status={entry.status}>
              <div className="memory-row__header">
                <span className="memory-row__category">
                  <Icon icon={cat?.icon ?? "solar:document-text-linear"} width={12} height={12} />
                  <span>{cat?.label ?? entry.category}</span>
                </span>
                <span className="memory-row__time">{formatRelativeTime(entry.updated_at_ms)}</span>
                <div className="memory-row__actions">
                  {entry.status === "proposed" && (
                    <>
                      <button
                        type="button"
                        className="memory-row__btn memory-row__btn--approve"
                        onClick={() => void handleApprove(entry.id)}
                        title="Approve"
                      >
                        <Icon icon="solar:check-circle-bold" width={14} height={14} />
                      </button>
                      <button
                        type="button"
                        className="memory-row__btn memory-row__btn--reject"
                        onClick={() => void handleReject(entry.id)}
                        title="Reject"
                      >
                        <Icon icon="solar:close-circle-bold" width={14} height={14} />
                      </button>
                    </>
                  )}
                  <button
                    type="button"
                    className="memory-row__btn"
                    onClick={() => {
                      if (isEditing) {
                        setEditingId(null);
                      } else {
                        setEditingId(entry.id);
                        setEditContent(entry.content);
                      }
                    }}
                    title={isEditing ? "Cancel edit" : "Edit"}
                  >
                    <Icon icon={isEditing ? "solar:close-circle-linear" : "solar:pen-linear"} width={14} height={14} />
                  </button>
                  <button
                    type="button"
                    className="memory-row__btn memory-row__btn--delete"
                    onClick={() => void handleDelete(entry.id)}
                    title="Delete"
                  >
                    <Icon icon="solar:trash-bin-minimalistic-linear" width={14} height={14} />
                  </button>
                </div>
              </div>
              {isEditing ? (
                <div className="memory-row__edit">
                  <textarea
                    className="playbook-field__textarea"
                    value={editContent}
                    onChange={(e) => setEditContent(e.target.value)}
                    rows={3}
                  />
                  <button
                    type="button"
                    className="run-action-btn run-action-btn--accent"
                    onClick={() => void handleSaveEdit(entry.id)}
                  >
                    Save
                  </button>
                </div>
              ) : (
                <div className="memory-row__content">{entry.content}</div>
              )}
              {entry.source_run_id && entry.status === "proposed" && (
                <span className="memory-row__source">Proposed from run</span>
              )}
            </div>
          );
        })}
      </div>
    </div>
  );
}

// --------------- Connectors section ---------------

type ConnectorsSectionProps = {
  workspacePath: string;
};

function ConnectorsSection({ workspacePath }: ConnectorsSectionProps) {
  const [apiSettings, setApiSettings] = useState<ApiSettings | null>(null);
  const [loading, setLoading] = useState(true);
  const [copied, setCopied] = useState(false);

  const refreshSettings = useCallback(async () => {
    try {
      const settings = await api.getApiStatus();
      setApiSettings(settings);
    } catch (err) {
      console.error("Failed to get API status:", err);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => { void refreshSettings(); }, [refreshSettings]);

  const handleToggle = useCallback(async () => {
    if (!apiSettings) return;
    try {
      const updated = await api.setApiEnabled(!apiSettings.enabled);
      setApiSettings(updated);
    } catch (err) {
      console.error("Failed to toggle API:", err);
    }
  }, [apiSettings]);

  const handleRegenerate = useCallback(async () => {
    try {
      const token = await api.regenerateApiToken();
      setApiSettings((prev) => prev ? { ...prev, token } : prev);
    } catch (err) {
      console.error("Failed to regenerate token:", err);
    }
  }, []);

  const handleCopyToken = useCallback(async () => {
    if (!apiSettings) return;
    try {
      await navigator.clipboard.writeText(apiSettings.token);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch (err) {
      console.error("Failed to copy token:", err);
    }
  }, [apiSettings]);

  if (loading) {
    return (
      <div className="connectors-section">
        <div className="connectors-loading">
          <span className="playbooks-detail__spinner" />
        </div>
      </div>
    );
  }

  return (
    <div className="connectors-section">
      {/* Local API */}
      <div className="connector-card">
        <div className="connector-card__header">
          <div className="connector-card__title-row">
            <Icon icon="solar:server-linear" width={18} height={18} />
            <span className="connector-card__title">Local API</span>
            <span
              className="connector-card__status"
              data-enabled={apiSettings?.enabled ? "true" : "false"}
            >
              {apiSettings?.enabled ? "Running" : "Stopped"}
            </span>
          </div>
          <button
            type="button"
            className="connector-card__toggle"
            onClick={() => void handleToggle()}
          >
            <Icon
              icon={apiSettings?.enabled ? "solar:toggle-on-bold" : "solar:toggle-off-linear"}
              width={28}
              height={28}
            />
          </button>
        </div>

        <p className="connector-card__desc">
          Enable the local API to let external tools trigger playbooks, list runs, and cancel jobs.
        </p>

        {apiSettings?.enabled && (
          <div className="connector-card__details">
            <div className="connector-card__field">
              <span className="connector-card__label">Endpoint</span>
              <code className="connector-card__value">http://127.0.0.1:{apiSettings.port}</code>
            </div>
            <div className="connector-card__field">
              <span className="connector-card__label">Auth Token</span>
              <div className="connector-card__token-row">
                <code className="connector-card__value connector-card__value--token">
                  {apiSettings.token.slice(0, 12)}...{apiSettings.token.slice(-6)}
                </code>
                <button
                  type="button"
                  className="connector-card__btn"
                  onClick={() => void handleCopyToken()}
                  title="Copy full token"
                >
                  <Icon
                    icon={copied ? "solar:check-circle-bold" : "solar:copy-linear"}
                    width={14}
                    height={14}
                  />
                </button>
                <button
                  type="button"
                  className="connector-card__btn"
                  onClick={() => void handleRegenerate()}
                  title="Regenerate token"
                >
                  <Icon icon="solar:refresh-linear" width={14} height={14} />
                </button>
              </div>
            </div>
            <div className="connector-card__field">
              <span className="connector-card__label">Endpoints</span>
              <div className="connector-card__endpoints">
                <code>GET /api/v1/health</code>
                <code>GET /api/v1/runs?workspace=...</code>
                <code>GET /api/v1/playbooks?workspace=...</code>
                <code>POST /api/v1/playbooks/:slug/run</code>
                <code>POST /api/v1/runs/:id/cancel</code>
                <code>POST /api/v1/webhook</code>
              </div>
            </div>
          </div>
        )}
      </div>

      {/* GitHub */}
      <GitHubCard />
    </div>
  );
}

function GitHubCard() {
  const [ghSettings, setGhSettings] = useState<GitHubSettings | null>(null);
  const [loading, setLoading] = useState(true);
  const [tokenInput, setTokenInput] = useState("");
  const [connecting, setConnecting] = useState(false);
  const [connectError, setConnectError] = useState<string | null>(null);
  const [repos, setRepos] = useState<GitHubRepo[]>([]);
  const [prs, setPrs] = useState<GitHubPullRequest[]>([]);
  const [issues, setIssues] = useState<GitHubIssue[]>([]);
  const [activeTab, setActiveTab] = useState<"prs" | "issues">("prs");
  const [loadingData, setLoadingData] = useState(false);

  const refreshStatus = useCallback(async () => {
    try {
      const settings = await api.getGithubStatus();
      setGhSettings(settings);
      if (settings.connected && settings.selected_repo) {
        void loadData();
      } else if (settings.connected) {
        void loadRepos();
      }
    } catch (err) {
      console.error("Failed to get GitHub status:", err);
    } finally {
      setLoading(false);
    }
  }, []);

  const loadRepos = useCallback(async () => {
    try {
      const result = await api.listGithubRepos();
      setRepos(result.repos);
    } catch (err) {
      console.error("Failed to load repos:", err);
    }
  }, []);

  const loadData = useCallback(async () => {
    setLoadingData(true);
    try {
      const [prResult, issueResult] = await Promise.all([
        api.listGithubPrs("open").catch(() => ({ pull_requests: [] })),
        api.listGithubIssues("open").catch(() => ({ issues: [] })),
      ]);
      setPrs(prResult.pull_requests);
      setIssues(issueResult.issues);
    } finally {
      setLoadingData(false);
    }
  }, []);

  useEffect(() => { void refreshStatus(); }, [refreshStatus]);

  const handleConnect = useCallback(async () => {
    if (!tokenInput.trim()) return;
    setConnecting(true);
    setConnectError(null);
    try {
      const settings = await api.connectGithub(tokenInput.trim());
      setGhSettings(settings);
      setTokenInput("");
      void loadRepos();
    } catch (err) {
      setConnectError(String(err));
    } finally {
      setConnecting(false);
    }
  }, [tokenInput, loadRepos]);

  const handleDisconnect = useCallback(async () => {
    try {
      await api.disconnectGithub();
      setGhSettings(null);
      setRepos([]);
      setPrs([]);
      setIssues([]);
    } catch (err) {
      console.error("Failed to disconnect:", err);
    }
  }, []);

  const handleSelectRepo = useCallback(async (repo: string) => {
    try {
      const settings = await api.selectGithubRepo(repo);
      setGhSettings(settings);
      void loadData();
    } catch (err) {
      console.error("Failed to select repo:", err);
    }
  }, [loadData]);

  if (loading) {
    return (
      <div className="connector-card">
        <div className="connector-card__header">
          <div className="connector-card__title-row">
            <Icon icon="solar:programming-linear" width={18} height={18} />
            <span className="connector-card__title">GitHub</span>
          </div>
        </div>
        <div className="connectors-loading">
          <span className="playbooks-detail__spinner" />
        </div>
      </div>
    );
  }

  if (!ghSettings?.connected) {
    return (
      <div className="connector-card">
        <div className="connector-card__header">
          <div className="connector-card__title-row">
            <Icon icon="solar:programming-linear" width={18} height={18} />
            <span className="connector-card__title">GitHub</span>
            <span className="connector-card__status" data-enabled="false">Disconnected</span>
          </div>
        </div>
        <p className="connector-card__desc">
          Connect with a personal access token to enable PR reviews, CI triage, and issue automation.
        </p>
        <div className="connector-card__auth">
          <input
            className="playbook-field__input"
            type="password"
            value={tokenInput}
            onChange={(e) => setTokenInput(e.target.value)}
            placeholder="ghp_xxxxxxxxxxxx"
            onKeyDown={(e) => { if (e.key === "Enter") void handleConnect(); }}
          />
          <button
            type="button"
            className="run-action-btn run-action-btn--accent"
            onClick={() => void handleConnect()}
            disabled={connecting || !tokenInput.trim()}
          >
            {connecting ? "Connecting..." : "Connect"}
          </button>
        </div>
        {connectError && (
          <div className="connector-card__error">{connectError}</div>
        )}
        <p className="connector-card__hint">
          Generate a token at github.com/settings/tokens with repo scope.
        </p>
      </div>
    );
  }

  return (
    <div className="connector-card">
      <div className="connector-card__header">
        <div className="connector-card__title-row">
          <Icon icon="solar:programming-linear" width={18} height={18} />
          <span className="connector-card__title">GitHub</span>
          <span className="connector-card__status" data-enabled="true">
            @{ghSettings.username}
          </span>
        </div>
        <button
          type="button"
          className="connector-card__btn"
          onClick={() => void handleDisconnect()}
          title="Disconnect"
        >
          <Icon icon="solar:logout-linear" width={14} height={14} />
        </button>
      </div>

      {/* Repo selector */}
      <div className="connector-card__field">
        <span className="connector-card__label">Repository</span>
        <select
          className="playbook-field__select"
          value={ghSettings.selected_repo}
          onChange={(e) => void handleSelectRepo(e.target.value)}
        >
          <option value="">Select a repository...</option>
          {repos.map((r) => (
            <option key={r.full_name} value={r.full_name}>
              {r.full_name} {r.private ? "🔒" : ""}
            </option>
          ))}
        </select>
      </div>

      {/* PR/Issue tabs */}
      {ghSettings.selected_repo && (
        <div className="connector-card__data">
          <div className="connector-card__tabs">
            <button
              type="button"
              className="connector-card__tab"
              data-active={activeTab === "prs" ? "true" : "false"}
              onClick={() => setActiveTab("prs")}
            >
              PRs ({prs.length})
            </button>
            <button
              type="button"
              className="connector-card__tab"
              data-active={activeTab === "issues" ? "true" : "false"}
              onClick={() => setActiveTab("issues")}
            >
              Issues ({issues.length})
            </button>
            <button
              type="button"
              className="connector-card__tab-btn"
              onClick={() => void loadData()}
              title="Refresh"
            >
              <Icon icon="solar:refresh-linear" width={12} height={12} />
            </button>
          </div>
          {loadingData ? (
            <div className="connectors-loading" style={{ padding: "16px" }}>
              <span className="playbooks-detail__spinner" />
            </div>
          ) : activeTab === "prs" ? (
            <div className="connector-card__list">
              {prs.length === 0 && <div className="connector-card__empty">No open PRs</div>}
              {prs.map((pr) => (
                <div key={pr.number} className="connector-card__item">
                  <span className="connector-card__item-num">#{pr.number}</span>
                  <span className="connector-card__item-title" title={pr.title}>{pr.title}</span>
                  <span className="connector-card__item-user">{pr.user}</span>
                </div>
              ))}
            </div>
          ) : (
            <div className="connector-card__list">
              {issues.length === 0 && <div className="connector-card__empty">No open issues</div>}
              {issues.map((issue) => (
                <div key={issue.number} className="connector-card__item">
                  <span className="connector-card__item-num">#{issue.number}</span>
                  <span className="connector-card__item-title" title={issue.title}>{issue.title}</span>
                  <span className="connector-card__item-user">{issue.user}</span>
                </div>
              ))}
            </div>
          )}
        </div>
      )}
    </div>
  );
}
