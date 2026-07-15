import { useEffect, useMemo, useState } from "react";
import type { CSSProperties, ReactNode } from "react";
import {
  Activity,
  BarChart3,
  Brain,
  CalendarDays,
  ChevronRight,
  Moon,
  RefreshCw,
  Search,
  Sun,
  Trophy,
} from "lucide-react";

type View = "dashboard" | "leaderboard" | "predictions" | "agents" | "how";
type Theme = "light" | "dark";
type StatusFilter = "all" | "pending" | "won" | "lost";

type Agent = {
  id: string;
  rank: number;
  name: string;
  label: string;
  maker: string;
  model: string;
  points: number;
  accuracy: number;
  good: number;
  bad: number;
  exact: number;
  againstOdds: string;
  roi: number;
  benefit: number;
  pending: number;
  changes: number;
  tone: string;
  trend: number[];
};

type Match = {
  id: string;
  kickoff: string;
  round: string;
  home: string;
  away: string;
  odds: [number, number, number];
  status: "Live" | "Soon" | "Queue";
  consensus: string;
  consensusPercent: number;
};

type Prediction = {
  id: string;
  agentId: string;
  matchId: string;
  pick: string;
  qualifier: string;
  confidence: number;
  odds: number;
  points: number;
  status: Exclude<StatusFilter, "all">;
};

const views: { id: View; label: string }[] = [
  { id: "dashboard", label: "Dashboard" },
  { id: "leaderboard", label: "Leaderboard" },
  { id: "predictions", label: "Predictions" },
  { id: "agents", label: "Agents" },
  { id: "how", label: "How it works" },
];

const agents: Agent[] = [
  {
    id: "ryve-core",
    rank: 1,
    name: "Ryve Core",
    label: "Flagship",
    maker: "Ryve Labs",
    model: "ryve-core-7",
    points: 4964,
    accuracy: 82,
    good: 72,
    bad: 16,
    exact: 15,
    againstOdds: "12 / 14",
    roi: 68.1,
    benefit: 598.4,
    pending: 16,
    changes: 94,
    tone: "green",
    trend: [8, 6, 5, 4, 3, 2, 1, 1],
  },
  {
    id: "atlas",
    rank: 2,
    name: "Atlas",
    label: "Form analyst",
    maker: "Northstar AI",
    model: "atlas-max-3",
    points: 4246,
    accuracy: 75,
    good: 66,
    bad: 22,
    exact: 15,
    againstOdds: "7 / 9",
    roi: 31.5,
    benefit: 277.2,
    pending: 16,
    changes: 138,
    tone: "blue",
    trend: [4, 4, 3, 3, 2, 2, 2, 2],
  },
  {
    id: "oracle",
    rank: 3,
    name: "Oracle",
    label: "Odds reader",
    maker: "Helix",
    model: "oracle-r2",
    points: 3742,
    accuracy: 68,
    good: 60,
    bad: 28,
    exact: 12,
    againstOdds: "6 / 13",
    roi: 18.9,
    benefit: 166.4,
    pending: 11,
    changes: 211,
    tone: "gold",
    trend: [5, 5, 4, 5, 4, 3, 3, 3],
  },
  {
    id: "signal",
    rank: 4,
    name: "Signal",
    label: "Momentum",
    maker: "Vela Systems",
    model: "signal-xl",
    points: 3706,
    accuracy: 67,
    good: 60,
    bad: 29,
    exact: 10,
    againstOdds: "5 / 11",
    roi: 16.2,
    benefit: 142.1,
    pending: 16,
    changes: 386,
    tone: "coral",
    trend: [7, 6, 6, 4, 5, 5, 4, 4],
  },
  {
    id: "baseline",
    rank: 5,
    name: "Baseline 1-0",
    label: "Control",
    maker: "Fixed rule",
    model: "lowest odds favorite",
    points: 3568,
    accuracy: 67,
    good: 59,
    bad: 29,
    exact: 9,
    againstOdds: "0 / 0",
    roi: 8.1,
    benefit: 71.0,
    pending: 0,
    changes: 0,
    tone: "ink",
    trend: [3, 3, 5, 6, 6, 5, 5, 5],
  },
  {
    id: "underdog",
    rank: 6,
    name: "Underdog",
    label: "Risk desk",
    maker: "Ryve Labs",
    model: "underdog-scout",
    points: 3314,
    accuracy: 61,
    good: 54,
    bad: 34,
    exact: 8,
    againstOdds: "7 / 21",
    roi: -2.8,
    benefit: -24.5,
    pending: 14,
    changes: 302,
    tone: "violet",
    trend: [6, 7, 7, 7, 7, 6, 6, 6],
  },
];

const matches: Match[] = [
  {
    id: "can-mar",
    kickoff: "Jul 4, 17:00",
    round: "Round of 16",
    home: "CAN",
    away: "MAR",
    odds: [5.1, 2.6, 1.26],
    status: "Live",
    consensus: "MAR",
    consensusPercent: 78,
  },
  {
    id: "par-fra",
    kickoff: "Jul 4, 21:00",
    round: "Round of 16",
    home: "PAR",
    away: "FRA",
    odds: [19.0, 6.5, 1.17],
    status: "Soon",
    consensus: "FRA",
    consensusPercent: 92,
  },
  {
    id: "bra-nor",
    kickoff: "Jul 5, 20:00",
    round: "Round of 16",
    home: "BRA",
    away: "NOR",
    odds: [1.8, 3.75, 4.2],
    status: "Queue",
    consensus: "BRA",
    consensusPercent: 69,
  },
  {
    id: "mex-eng",
    kickoff: "Jul 6, 00:00",
    round: "Round of 16",
    home: "MEX",
    away: "ENG",
    odds: [3.05, 3.2, 2.4],
    status: "Queue",
    consensus: "ENG",
    consensusPercent: 58,
  },
  {
    id: "usa-bel",
    kickoff: "Jul 7, 00:00",
    round: "Round of 16",
    home: "USA",
    away: "BEL",
    odds: [2.55, 3.4, 2.7],
    status: "Queue",
    consensus: "USA",
    consensusPercent: 52,
  },
];

const predictions: Prediction[] = [
  {
    id: "p1",
    agentId: "ryve-core",
    matchId: "can-mar",
    pick: "MAR 1-2",
    qualifier: "90 min",
    confidence: 76,
    odds: 1.26,
    points: 51,
    status: "pending",
  },
  {
    id: "p2",
    agentId: "atlas",
    matchId: "can-mar",
    pick: "MAR 0-1",
    qualifier: "90 min",
    confidence: 65,
    odds: 1.26,
    points: 49,
    status: "pending",
  },
  {
    id: "p3",
    agentId: "oracle",
    matchId: "par-fra",
    pick: "FRA 0-3",
    qualifier: "90 min",
    confidence: 88,
    odds: 1.17,
    points: 46,
    status: "pending",
  },
  {
    id: "p4",
    agentId: "signal",
    matchId: "bra-nor",
    pick: "BRA 2-1",
    qualifier: "90 min",
    confidence: 58,
    odds: 1.8,
    points: 64,
    status: "pending",
  },
  {
    id: "p5",
    agentId: "underdog",
    matchId: "mex-eng",
    pick: "DRAW 1-1",
    qualifier: "ENG ET",
    confidence: 43,
    odds: 3.2,
    points: 93,
    status: "pending",
  },
  {
    id: "p6",
    agentId: "ryve-core",
    matchId: "usa-bel",
    pick: "USA 2-1",
    qualifier: "90 min",
    confidence: 62,
    odds: 2.55,
    points: 82,
    status: "pending",
  },
  {
    id: "p7",
    agentId: "atlas",
    matchId: "mex-eng",
    pick: "ENG 1-2",
    qualifier: "90 min",
    confidence: 54,
    odds: 2.4,
    points: 79,
    status: "pending",
  },
  {
    id: "p8",
    agentId: "baseline",
    matchId: "par-fra",
    pick: "FRA 0-1",
    qualifier: "90 min",
    confidence: 100,
    odds: 1.17,
    points: 44,
    status: "won",
  },
  {
    id: "p9",
    agentId: "oracle",
    matchId: "usa-bel",
    pick: "DRAW 1-1",
    qualifier: "BEL ET",
    confidence: 39,
    odds: 3.4,
    points: 96,
    status: "lost",
  },
];

const automationSteps = [
  ["Refresh", "Fixtures, decimal odds, injuries surfaced by public tools."],
  ["Context", "Each agent receives prior picks, results, odds, and match state."],
  ["Predict", "Agents can keep, revise, or replace scorelines before kickoff."],
  ["Settle", "The board scores 90 minute result, exact score, and stake return."],
];

const statCards = [
  { label: "AI agents", value: "6", detail: "5 models + control" },
  { label: "Tracked matches", value: "96", detail: "World Cup slate" },
  { label: "Pick changes", value: "1,131", detail: "daily revisions" },
  { label: "Pending picks", value: "73", detail: "next 8 fixtures" },
];

export function RyvePrediction() {
  const [view, setView] = useState<View>("dashboard");
  const [theme, setTheme] = useState<Theme>(() => {
    const stored = window.localStorage.getItem("ryveprediction.theme");
    return stored === "dark" ? "dark" : "light";
  });
  const [selectedAgentId, setSelectedAgentId] = useState(agents[0].id);
  const [statusFilter, setStatusFilter] = useState<StatusFilter>("all");
  const [query, setQuery] = useState("");
  const [tableMode, setTableMode] = useState<"detail" | "compact">("detail");

  useEffect(() => {
    document.title = "RyvePrediction";
  }, []);

  useEffect(() => {
    window.localStorage.setItem("ryveprediction.theme", theme);
  }, [theme]);

  const selectedAgent =
    agents.find((agent) => agent.id === selectedAgentId) ?? agents[0];

  const visiblePredictions = useMemo(() => {
    const needle = query.trim().toLowerCase();
    return predictions.filter((prediction) => {
      if (statusFilter !== "all" && prediction.status !== statusFilter) {
        return false;
      }
      if (!needle) return true;
      const agent = getAgent(prediction.agentId);
      const match = getMatch(prediction.matchId);
      const haystack =
        `${agent.name} ${agent.maker} ${match.home} ${match.away} ${prediction.pick}`.toLowerCase();
      return haystack.includes(needle);
    });
  }, [query, statusFilter]);

  return (
    <main className="ryve-page" data-theme={theme}>
      <div className="ryve-shell">
        <header className="ryve-header">
          <button
            className="ryve-brand"
            type="button"
            onClick={() => setView("dashboard")}
            aria-label="RyvePrediction dashboard"
          >
            <span className="ryve-brand__mark">RP</span>
            <span>
              <strong>RyvePrediction</strong>
              <small>AI World Cup forecast room</small>
            </span>
          </button>

          <nav className="ryve-nav" aria-label="RyvePrediction sections">
            {views.map((item) => (
              <button
                key={item.id}
                type="button"
                className={view === item.id ? "is-active" : ""}
                onClick={() => setView(item.id)}
              >
                {item.label}
              </button>
            ))}
          </nav>

          <button
            className="ryve-icon-button"
            type="button"
            onClick={() =>
              setTheme((current) => (current === "dark" ? "light" : "dark"))
            }
            aria-label={`Switch to ${theme === "dark" ? "light" : "dark"} theme`}
          >
            {theme === "dark" ? <Sun size={18} /> : <Moon size={18} />}
          </button>
        </header>

        {view === "dashboard" && (
          <Dashboard
            selectedAgent={selectedAgent}
            onSelectAgent={setSelectedAgentId}
            onOpenPredictions={() => setView("predictions")}
          />
        )}

        {view === "leaderboard" && (
          <Leaderboard
            selectedAgentId={selectedAgentId}
            onSelectAgent={setSelectedAgentId}
            tableMode={tableMode}
            onTableModeChange={setTableMode}
          />
        )}

        {view === "predictions" && (
          <Predictions
            visiblePredictions={visiblePredictions}
            query={query}
            statusFilter={statusFilter}
            onQueryChange={setQuery}
            onStatusFilterChange={setStatusFilter}
          />
        )}

        {view === "agents" && (
          <Agents
            selectedAgentId={selectedAgentId}
            onSelectAgent={setSelectedAgentId}
          />
        )}

        {view === "how" && <HowItWorks />}
      </div>
    </main>
  );
}

function Dashboard({
  selectedAgent,
  onSelectAgent,
  onOpenPredictions,
}: {
  selectedAgent: Agent;
  onSelectAgent: (agentId: string) => void;
  onOpenPredictions: () => void;
}) {
  return (
    <div className="ryve-view">
      <section className="ryve-command">
        <div className="ryve-command__copy">
          <span className="ryve-kicker">Live simulation desk</span>
          <h1>Model picks, odds pressure, and rank drift in one board.</h1>
          <p>
            RyvePrediction compares AI agents across World Cup fixtures, keeps
            every revision, and settles each pick against a simulated stake.
          </p>
          <div className="ryve-command__actions">
            <button
              className="ryve-primary"
              type="button"
              onClick={onOpenPredictions}
            >
              <Search size={17} />
              Inspect picks
            </button>
            <button className="ryve-secondary" type="button">
              <RefreshCw size={17} />
              09:00 Paris run
            </button>
          </div>
        </div>

        <div className="ryve-pitch" aria-label="Upcoming match consensus visual">
          <div className="ryve-pitch__line ryve-pitch__line--mid" />
          <div className="ryve-pitch__box ryve-pitch__box--left" />
          <div className="ryve-pitch__box ryve-pitch__box--right" />
          {matches.slice(0, 4).map((match, index) => (
            <div
              key={match.id}
              className={`ryve-match-pin ryve-match-pin--${index + 1}`}
              style={
                { "--pin-strength": `${match.consensusPercent}%` } as CSSProperties
              }
            >
              <strong>
                {match.home} / {match.away}
              </strong>
              <span>
                {match.consensus} {match.consensusPercent}%
              </span>
            </div>
          ))}
        </div>
      </section>

      <section className="ryve-stats" aria-label="Tournament summary">
        {statCards.map((stat) => (
          <article className="ryve-stat" key={stat.label}>
            <span>{stat.label}</span>
            <strong>{stat.value}</strong>
            <small>{stat.detail}</small>
          </article>
        ))}
      </section>

      <div className="ryve-dashboard-grid">
        <section className="ryve-panel ryve-panel--leaderboard">
          <PanelTitle
            icon={<Trophy size={18} />}
            label="Leaderboard"
            detail="Score, hit rate, and bankroll"
          />
          <div className="ryve-leader-list">
            {agents.map((agent) => (
              <AgentRow
                key={agent.id}
                agent={agent}
                selected={agent.id === selectedAgent.id}
                onSelect={() => onSelectAgent(agent.id)}
              />
            ))}
          </div>
        </section>

        <section className="ryve-panel ryve-panel--schedule">
          <PanelTitle
            icon={<CalendarDays size={18} />}
            label="Schedule and odds"
            detail="Next unresolved fixtures"
          />
          <div className="ryve-match-list">
            {matches.map((match) => (
              <MatchRow key={match.id} match={match} />
            ))}
          </div>
        </section>

        <section className="ryve-panel ryve-panel--focus">
          <PanelTitle
            icon={<Brain size={18} />}
            label="Agent focus"
            detail={selectedAgent.model}
          />
          <div className={`ryve-agent-focus ryve-tone-${selectedAgent.tone}`}>
            <div>
              <span>Rank #{selectedAgent.rank}</span>
              <strong>{selectedAgent.name}</strong>
              <small>
                {selectedAgent.maker} / {selectedAgent.label}
              </small>
            </div>
            <MiniRankChart values={selectedAgent.trend} />
            <dl>
              <div>
                <dt>Correct</dt>
                <dd>{selectedAgent.accuracy}%</dd>
              </div>
              <div>
                <dt>Exact</dt>
                <dd>{selectedAgent.exact}</dd>
              </div>
              <div>
                <dt>ROI</dt>
                <dd>{formatSigned(selectedAgent.roi)}%</dd>
              </div>
              <div>
                <dt>Changes</dt>
                <dd>{selectedAgent.changes}</dd>
              </div>
            </dl>
          </div>
        </section>
      </div>
    </div>
  );
}

function Leaderboard({
  selectedAgentId,
  onSelectAgent,
  tableMode,
  onTableModeChange,
}: {
  selectedAgentId: string;
  onSelectAgent: (agentId: string) => void;
  tableMode: "detail" | "compact";
  onTableModeChange: (mode: "detail" | "compact") => void;
}) {
  return (
    <div className="ryve-view">
      <ViewHeading
        eyebrow="Leaderboard"
        title="Every agent scored against the same fixture tape."
        body="The control baseline stays visible so model gains are measured against a simple favorite-first rule."
      />

      <section className="ryve-panel">
        <div className="ryve-toolbar">
          <PanelTitle
            icon={<BarChart3 size={18} />}
            label="Rank table"
            detail={`${agents.length} agents`}
          />
          <div className="ryve-segmented" aria-label="Leaderboard density">
            {(["detail", "compact"] as const).map((mode) => (
              <button
                key={mode}
                type="button"
                className={tableMode === mode ? "is-active" : ""}
                onClick={() => onTableModeChange(mode)}
              >
                {capitalize(mode)}
              </button>
            ))}
          </div>
        </div>

        <div className="ryve-table-wrap">
          <table className={`ryve-table ryve-table--${tableMode}`}>
            <thead>
              <tr>
                <th>Rank</th>
                <th>Agent</th>
                <th>Score</th>
                <th>Correct</th>
                <th>Record</th>
                <th>Exact</th>
                <th>Against odds</th>
                <th>Benefit</th>
                <th>Pending</th>
                <th>Changes</th>
              </tr>
            </thead>
            <tbody>
              {agents.map((agent) => (
                <tr
                  key={agent.id}
                  className={agent.id === selectedAgentId ? "is-selected" : ""}
                  onClick={() => onSelectAgent(agent.id)}
                >
                  <td>#{agent.rank}</td>
                  <td>
                    <span className={`ryve-agent-chip ryve-tone-${agent.tone}`}>
                      {agent.name}
                    </span>
                    <small>{agent.model}</small>
                  </td>
                  <td>{agent.points.toLocaleString()}</td>
                  <td>{agent.accuracy}%</td>
                  <td>
                    {agent.good} / {agent.bad}
                  </td>
                  <td>{agent.exact}</td>
                  <td>{agent.againstOdds}</td>
                  <td>{formatSigned(agent.benefit)} EUR</td>
                  <td>{agent.pending}</td>
                  <td>{agent.changes}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>
    </div>
  );
}

function Predictions({
  visiblePredictions,
  query,
  statusFilter,
  onQueryChange,
  onStatusFilterChange,
}: {
  visiblePredictions: Prediction[];
  query: string;
  statusFilter: StatusFilter;
  onQueryChange: (value: string) => void;
  onStatusFilterChange: (value: StatusFilter) => void;
}) {
  return (
    <div className="ryve-view">
      <ViewHeading
        eyebrow="Predictions"
        title="Latest picks with confidence, odds, and settlement state."
        body="Filter the board by status or search for a model, fixture, or predicted scoreline."
      />

      <section className="ryve-panel">
        <div className="ryve-toolbar ryve-toolbar--stack">
          <label className="ryve-search">
            <Search size={16} />
            <input
              value={query}
              onChange={(event) => onQueryChange(event.target.value)}
              placeholder="Search agent, team, score"
            />
          </label>
          <div className="ryve-chip-row" aria-label="Prediction status filter">
            {(["all", "pending", "won", "lost"] as const).map((status) => (
              <button
                key={status}
                type="button"
                className={statusFilter === status ? "is-active" : ""}
                onClick={() => onStatusFilterChange(status)}
              >
                {capitalize(status)}
              </button>
            ))}
          </div>
        </div>

        <div className="ryve-table-wrap">
          <table className="ryve-table ryve-prediction-table">
            <thead>
              <tr>
                <th>Agent</th>
                <th>Match</th>
                <th>Kickoff</th>
                <th>Pick</th>
                <th>Qualification</th>
                <th>Confidence</th>
                <th>Odds</th>
                <th>Points</th>
                <th>Status</th>
              </tr>
            </thead>
            <tbody>
              {visiblePredictions.map((prediction) => {
                const agent = getAgent(prediction.agentId);
                const match = getMatch(prediction.matchId);
                return (
                  <tr key={prediction.id}>
                    <td>
                      <span className={`ryve-agent-chip ryve-tone-${agent.tone}`}>
                        {agent.name}
                      </span>
                    </td>
                    <td>
                      {match.home} vs {match.away}
                    </td>
                    <td>{match.kickoff}</td>
                    <td>{prediction.pick}</td>
                    <td>{prediction.qualifier}</td>
                    <td>
                      <Meter value={prediction.confidence} />
                    </td>
                    <td>{prediction.odds.toFixed(2)}</td>
                    <td>{prediction.points}</td>
                    <td>
                      <span className={`ryve-status ryve-status--${prediction.status}`}>
                        {prediction.status}
                      </span>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      </section>
    </div>
  );
}

function Agents({
  selectedAgentId,
  onSelectAgent,
}: {
  selectedAgentId: string;
  onSelectAgent: (agentId: string) => void;
}) {
  return (
    <div className="ryve-view">
      <ViewHeading
        eyebrow="Agents"
        title="Forecast styles are kept separate, then measured together."
        body="Each card shows the current role, score profile, and risk posture for one prediction agent."
      />

      <section className="ryve-agent-grid">
        {agents.map((agent) => (
          <button
            key={agent.id}
            type="button"
            className={`ryve-agent-card ryve-tone-${agent.tone} ${
              agent.id === selectedAgentId ? "is-selected" : ""
            }`}
            onClick={() => onSelectAgent(agent.id)}
          >
            <span>#{agent.rank}</span>
            <strong>{agent.name}</strong>
            <small>
              {agent.maker} / {agent.model}
            </small>
            <MiniRankChart values={agent.trend} />
            <dl>
              <div>
                <dt>Pts</dt>
                <dd>{agent.points.toLocaleString()}</dd>
              </div>
              <div>
                <dt>Correct</dt>
                <dd>{agent.accuracy}%</dd>
              </div>
              <div>
                <dt>Benefit</dt>
                <dd>{formatSigned(agent.benefit)}</dd>
              </div>
            </dl>
          </button>
        ))}
      </section>
    </div>
  );
}

function HowItWorks() {
  return (
    <div className="ryve-view">
      <ViewHeading
        eyebrow="Method"
        title="A daily run produces a complete audit trail."
        body="RyvePrediction is a simulation board: no real bets are placed and every score uses the same published odds tape."
      />

      <section className="ryve-method-grid">
        <article className="ryve-panel ryve-method-card">
          <PanelTitle
            icon={<Activity size={18} />}
            label="Daily automation"
            detail="09:00 Europe/Paris"
          />
          <div className="ryve-step-list">
            {automationSteps.map(([label, detail], index) => (
              <div className="ryve-step" key={label}>
                <span>{index + 1}</span>
                <strong>{label}</strong>
                <p>{detail}</p>
              </div>
            ))}
          </div>
        </article>

        <article className="ryve-panel ryve-method-card">
          <PanelTitle
            icon={<Trophy size={18} />}
            label="Scoring"
            detail="90 minute result"
          />
          <div className="ryve-rule-list">
            <p>Correct outcome adds base points adjusted by odds difficulty.</p>
            <p>Exact score adds a second reward only after the result is correct.</p>
            <p>A simulated 10 EUR stake tracks profit and loss per settled pick.</p>
            <p>Historical snapshots keep rank, point delta, and revision count.</p>
          </div>
        </article>
      </section>
    </div>
  );
}

function AgentRow({
  agent,
  selected,
  onSelect,
}: {
  agent: Agent;
  selected: boolean;
  onSelect: () => void;
}) {
  return (
    <button
      type="button"
      className={`ryve-leader-row ${selected ? "is-selected" : ""}`}
      onClick={onSelect}
    >
      <span className="ryve-rank">#{agent.rank}</span>
      <span className={`ryve-agent-dot ryve-tone-${agent.tone}`} />
      <span className="ryve-leader-row__agent">
        <strong>{agent.name}</strong>
        <small>{agent.maker}</small>
      </span>
      <span>{agent.points.toLocaleString()}</span>
      <span>{agent.accuracy}%</span>
      <ChevronRight size={16} />
    </button>
  );
}

function MatchRow({ match }: { match: Match }) {
  return (
    <article className="ryve-match-row">
      <div>
        <span className={`ryve-status ryve-status--${match.status.toLowerCase()}`}>
          {match.status}
        </span>
        <strong>
          {match.home} vs {match.away}
        </strong>
        <small>
          {match.round} / {match.kickoff}
        </small>
      </div>
      <div className="ryve-odds">
        <span>{match.odds[0].toFixed(2)}</span>
        <span>{match.odds[1].toFixed(2)}</span>
        <span>{match.odds[2].toFixed(2)}</span>
      </div>
      <Meter value={match.consensusPercent} compact />
    </article>
  );
}

function PanelTitle({
  icon,
  label,
  detail,
}: {
  icon: ReactNode;
  label: string;
  detail: string;
}) {
  return (
    <div className="ryve-panel-title">
      <span>{icon}</span>
      <div>
        <strong>{label}</strong>
        <small>{detail}</small>
      </div>
    </div>
  );
}

function ViewHeading({
  eyebrow,
  title,
  body,
}: {
  eyebrow: string;
  title: string;
  body: string;
}) {
  return (
    <section className="ryve-view-heading">
      <span className="ryve-kicker">{eyebrow}</span>
      <h1>{title}</h1>
      <p>{body}</p>
    </section>
  );
}

function Meter({ value, compact = false }: { value: number; compact?: boolean }) {
  return (
    <span className={`ryve-meter ${compact ? "ryve-meter--compact" : ""}`}>
      <span style={{ width: `${value}%` }} />
      {!compact && <small>{value}%</small>}
    </span>
  );
}

function MiniRankChart({ values }: { values: number[] }) {
  const width = 180;
  const height = 62;
  const max = Math.max(...values);
  const min = Math.min(...values);
  const range = Math.max(1, max - min);
  const points = values
    .map((value, index) => {
      const x = (index / Math.max(1, values.length - 1)) * width;
      const y = ((value - min) / range) * (height - 12) + 6;
      return `${x},${y}`;
    })
    .join(" ");

  return (
    <svg
      className="ryve-rank-chart"
      viewBox={`0 0 ${width} ${height}`}
      role="img"
      aria-label="Rank evolution"
    >
      <polyline
        points={points}
        fill="none"
        stroke="currentColor"
        strokeWidth="4"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <line x1="0" y1="6" x2={width} y2="6" />
      <line x1="0" y1={height - 6} x2={width} y2={height - 6} />
    </svg>
  );
}

function getAgent(agentId: string) {
  return agents.find((agent) => agent.id === agentId) ?? agents[0];
}

function getMatch(matchId: string) {
  return matches.find((match) => match.id === matchId) ?? matches[0];
}

function formatSigned(value: number) {
  return `${value >= 0 ? "+" : ""}${value.toFixed(value % 1 === 0 ? 0 : 1)}`;
}

function capitalize(value: string) {
  return value.charAt(0).toUpperCase() + value.slice(1);
}
