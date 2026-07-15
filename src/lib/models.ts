import type {
  AgentMode,
  ModeModelSettings,
  ModelRef,
  OpenRouterModel,
  OpenAiCompatibleProvider,
  ThinkingLevel,
} from "../types";

export type ModelId = string;
export type ProviderId = string;
export type ModeModelSelection = { model: ModelId; thinking: ThinkingLevel };
export type ModeModelSelections = Record<AgentMode, ModeModelSelection>;

export type ModelRole = "orchestrator" | "executor" | "both";

export type ModelEntry = {
  value: ModelId;
  provider: ProviderId;
  label: string;
  thinking: readonly ThinkingLevel[];
  defaultThinking: ThinkingLevel;
  /** Preferred role in an orchestrated pipeline (Daedalus Orchestrator). */
  role: ModelRole;
  supportsFast?: boolean;
};

export const PROVIDERS: {
  value: ProviderId;
  label: string;
  icon: string;
}[] = [
  {
    value: "anthropic",
    label: "Anthropic",
    icon: "simple-icons:anthropic",
  },
  {
    value: "openai",
    label: "OpenAI",
    icon: "simple-icons:openai",
  },
  {
    value: "google",
    label: "Google",
    icon: "simple-icons:google",
  },
  {
    value: "kimi",
    label: "Kimi",
    icon: "local:kimi",
  },
  {
    value: "mimo",
    label: "Mimo",
    icon: "solar:server-square-linear",
  },
  {
    value: "openrouter",
    label: "OpenRouter",
    icon: "simple-icons:openrouter",
  },
];

export const THINKING_LEVELS: { value: ThinkingLevel; label: string }[] = [
  { value: "off", label: "Off" },
  { value: "minimal", label: "Minimal" },
  { value: "low", label: "Low" },
  { value: "medium", label: "Medium" },
  { value: "high", label: "High" },
  { value: "xhigh", label: "XHigh" },
  { value: "max", label: "Max" },
];

export const MODELS: ModelEntry[] = [
  {
    value: "anthropic:claude-fable-5",
    provider: "anthropic",
    label: "Fable 5",
    thinking: ["off", "low", "medium", "high", "xhigh", "max"],
    defaultThinking: "medium",
    role: "orchestrator",
  },
  {
    value: "anthropic:claude-opus-4-8",
    provider: "anthropic",
    label: "Opus 4.8",
    thinking: ["off", "low", "medium", "high", "xhigh", "max"],
    defaultThinking: "medium",
    role: "orchestrator",
  },
  {
    value: "anthropic:claude-opus-4-7",
    provider: "anthropic",
    label: "Opus 4.7",
    thinking: ["off", "low", "medium", "high", "xhigh", "max"],
    defaultThinking: "medium",
    role: "orchestrator",
  },
  {
    value: "anthropic:claude-opus-4-6",
    provider: "anthropic",
    label: "Opus 4.6",
    thinking: ["off", "low", "medium", "high", "max"],
    defaultThinking: "medium",
    role: "both",
  },
  {
    value: "anthropic:claude-sonnet-5",
    provider: "anthropic",
    label: "Sonnet 5",
    thinking: ["off", "low", "medium", "high", "xhigh", "max"],
    defaultThinking: "medium",
    role: "orchestrator",
  },
  {
    value: "anthropic:claude-sonnet-4-6",
    provider: "anthropic",
    label: "Sonnet 4.6",
    thinking: ["off", "low", "medium", "high", "max"],
    defaultThinking: "medium",
    role: "both",
  },
  {
    value: "anthropic:claude-haiku-4-5",
    provider: "anthropic",
    label: "Haiku 4.5",
    thinking: ["off", "low", "medium", "high"],
    defaultThinking: "medium",
    role: "executor",
  },
  {
    value: "openai:gpt-5.6-sol",
    provider: "openai",
    label: "GPT-5.6 Sol",
    thinking: ["off", "low", "medium", "high", "xhigh", "max"],
    defaultThinking: "medium",
    role: "orchestrator",
    supportsFast: true,
  },
  {
    value: "openai:gpt-5.6-terra",
    provider: "openai",
    label: "GPT-5.6 Terra",
    thinking: ["off", "low", "medium", "high", "xhigh", "max"],
    defaultThinking: "medium",
    role: "orchestrator",
    supportsFast: true,
  },
  {
    value: "openai:gpt-5.6-luna",
    provider: "openai",
    label: "GPT-5.6 Luna",
    thinking: ["off", "low", "medium", "high", "xhigh", "max"],
    defaultThinking: "medium",
    role: "orchestrator",
    supportsFast: true,
  },
  {
    value: "openai:gpt-5.5",
    provider: "openai",
    label: "GPT-5.5",
    thinking: ["off", "low", "medium", "high", "xhigh"],
    defaultThinking: "medium",
    role: "both",
    supportsFast: true,
  },
  {
    value: "google:gemini-3.1-pro",
    provider: "google",
    label: "Gemini 3.1 Pro",
    thinking: ["low", "medium", "high"],
    defaultThinking: "high",
    role: "orchestrator",
  },
  {
    value: "google:gemini-3-flash",
    provider: "google",
    label: "Gemini 3 Flash",
    thinking: ["minimal", "low", "medium", "high"],
    defaultThinking: "high",
    role: "executor",
  },
  {
    value: "google:gemini-3.5-flash",
    provider: "google",
    label: "Gemini 3.5 Flash",
    thinking: ["minimal", "low", "medium", "high"],
    defaultThinking: "high",
    role: "executor",
  },
  {
    value: "kimi:kimi-k2.7-code",
    provider: "kimi",
    label: "Kimi K2.7 Code",
    thinking: ["high"],
    defaultThinking: "high",
    role: "executor",
  },
  {
    value: "kimi:kimi-for-coding",
    provider: "kimi",
    label: "Kimi K2.6",
    thinking: ["off", "high"],
    defaultThinking: "high",
    role: "executor",
  },
  {
    value: "mimo:mimo-v2.5-pro",
    provider: "mimo",
    label: "MiMo V2.5 Pro",
    thinking: ["off"],
    defaultThinking: "off",
    role: "executor",
  },
  {
    value: "mimo:mimo-v2.5",
    provider: "mimo",
    label: "MiMo V2.5",
    thinking: ["off"],
    defaultThinking: "off",
    role: "executor",
  },
];

const OPENROUTER_THINKING: readonly ThinkingLevel[] = ["off", "low", "medium", "high", "xhigh"];
const OPENROUTER_NO_THINKING: readonly ThinkingLevel[] = ["off"];

export function sanitizeOpenRouterName(name: string | null | undefined): string {
  const raw = (name ?? "").trim();
  if (!raw) return "";
  // OpenRouter prefixes most names with the underlying provider, e.g. "OpenAI: GPT-4o".
  // The provider icon already conveys that information in Daedalus, so drop the prefix.
  const colon = raw.indexOf(":");
  if (colon <= 0) return raw;
  const tail = raw.slice(colon + 1).trim();
  return tail || raw;
}

export function modelsWithOpenRouter(
  openRouterModels: readonly OpenRouterModel[] = [],
  compatibleProviders: readonly OpenAiCompatibleProvider[] = [],
): ModelEntry[] {
  return [
    ...MODELS,
    ...openRouterModelEntries(openRouterModels),
    ...openAiCompatibleModelEntries(compatibleProviders),
  ];
}

export function availableModelsForProviders(
  configuredProviders: readonly string[],
  openRouterModels: readonly OpenRouterModel[] = [],
  compatibleProviders: readonly OpenAiCompatibleProvider[] = [],
): ModelEntry[] {
  const configured = new Set(configuredProviders);
  return [
    ...MODELS.filter((model) => configured.has(model.provider)),
    ...(configured.has("openrouter") ? openRouterModelEntries(openRouterModels) : []),
    ...openAiCompatibleModelEntries(compatibleProviders).filter((model) =>
      configured.has(model.provider),
    ),
  ];
}

function openRouterModelEntries(
  openRouterModels: readonly OpenRouterModel[],
): ModelEntry[] {
  return openRouterModels.map((model) => ({
    value: modelId("openrouter", model.id),
    provider: "openrouter",
    label: sanitizeOpenRouterName(model.name) || model.id,
    thinking: model.supportsThinking ? OPENROUTER_THINKING : OPENROUTER_NO_THINKING,
    defaultThinking: model.supportsThinking ? "medium" : "off",
    role: "both" as const,
  }));
}

export function modelIdFromRef(model: ModelRef | null | undefined): ModelId {
  if (model?.provider && model.name) {
    return modelId(model.provider, normalizedModelName(model.provider, model.name));
  }
  return MODELS[0].value;
}

function openAiCompatibleModelEntries(
  providers: readonly OpenAiCompatibleProvider[],
): ModelEntry[] {
  return providers.flatMap((provider) =>
    provider.models.map((model) => ({
      value: modelId(provider.id, model.id),
      provider: provider.id,
      label: model.name || model.id,
      thinking: model.supportsThinking ? OPENROUTER_THINKING : OPENROUTER_NO_THINKING,
      defaultThinking: model.supportsThinking ? "medium" : "off",
      role: "both" as const,
    })),
  );
}

export function modelProviderLabel(providerId: string): string {
  return PROVIDERS.find((provider) => provider.value === providerId)?.label ?? providerId;
}
export function modelRefFromId(model: ModelId): ModelRef {
  const separator = model.indexOf(":");
  if (separator < 0) return { provider: "anthropic", name: model };
  const provider = model.slice(0, separator);
  const name = model.slice(separator + 1);
  return { provider, name };
}

export function thinkingFromRef(
  model: ModelRef | null | undefined,
): ThinkingLevel {
  if (model?.provider === "google") {
    if (model.name.endsWith("-low")) return "low";
    if (model.name.endsWith("-medium")) return "medium";
    if (model.name.endsWith("-high")) return "high";
    if (model.effort === "low" || model.effort === "medium" || model.effort === "high") {
      return model.effort;
    }
    if (model.effort === "none") {
      // Pro variants don't support `minimal`; clamp to low so we never send
      // an invalid thinking level for those models.
      return model.name.includes("-pro") ? "low" : "minimal";
    }
    return "high";
  }
  if (model?.provider === "kimi") {
    if (model.name === "kimi-k2.7-code") return "high";
    if (model.effort === "none") return "off";
    return "high";
  }
  if (model?.provider === "openrouter" || isOpenAiCompatibleProvider(model?.provider)) {
    const effort = model?.effort;
    if (effort === "none") return "off";
    if (
      effort === "low" ||
      effort === "medium" ||
      effort === "high" ||
      effort === "xhigh"
    ) {
      return effort;
    }
    if (effort === "max") {
      return "xhigh";
    }
    return "medium";
  }
  if (model?.effort === "none") return "off";
  if (model?.effort === "xhigh") return "xhigh";
  if (
    model?.provider === "openai" &&
    model.effort === "max" &&
    !supportsOpenAiMaxEffort(model.name)
  ) {
    return "xhigh";
  }
  if (
    model?.effort === "low" ||
    model?.effort === "medium" ||
    model?.effort === "high" ||
    model?.effort === "max"
  ) {
    return model.effort;
  }
  return "medium";
}

export function modelRefWithThinking(
  model: ModelRef,
  thinking: ThinkingLevel,
): ModelRef {
  if (model.provider === "google") {
    const name = normalizedGoogleModelName(model.name);
    if (thinking === "off") return { ...model, name, effort: "low" };
    if (thinking === "minimal") {
      // Pro variants reject `minimal` server-side; clamp to low.
      return name.includes("-pro")
        ? { ...model, name, effort: "low" }
        : { ...model, name, effort: "none" };
    }
    if (thinking === "xhigh" || thinking === "max") return { ...model, name, effort: "high" };
    return { ...model, name, effort: thinking };
  }
  if (model.provider === "kimi" && model.name === "kimi-k2.7-code") {
    return { ...model, effort: "high" };
  }
  if (thinking === "off") return { ...model, effort: "none" };
  if (model.provider === "kimi") return { ...model, effort: "high" };
  if (
    (model.provider === "openrouter" || isOpenAiCompatibleProvider(model.provider)) &&
    thinking === "max"
  ) {
    return { ...model, effort: "xhigh" };
  }
  // `minimal` is Gemini-only on the backend. The Google branch above already
  // handled it; for any other provider that ever surfaces it, clamp to low.
  if (thinking === "minimal") return { ...model, effort: "low" };
  return { ...model, effort: thinking };
}

export function selectionFromRef(
  model: ModelRef | null | undefined,
): ModeModelSelection {
  return {
    model: modelIdFromRef(model),
    thinking: thinkingFromRef(model),
  };
}

function modelId(provider: string, name: string): ModelId {
  return `${provider}:${name}`;
}

/**
 * Whether an OpenAI model natively supports the `max` reasoning effort.
 * Only the GPT-5.6 family (sol/terra/luna) exposes this tier; older models
 * clamp `max` down to `xhigh`. Mirrors the Rust `supports_max_effort` gate.
 */
export function supportsOpenAiMaxEffort(modelName: string): boolean {
  return modelName === "gpt-5.6" || modelName.startsWith("gpt-5.6-");
}

/** Static models that can drive the orchestrator role (plan + prompt). */
export function orchestratorModels(): ModelEntry[] {
  return MODELS.filter((m) => m.role === "orchestrator" || m.role === "both");
}

/** Static models that can drive the executor role (follow prompts, produce output). */
export function executorModels(): ModelEntry[] {
  return MODELS.filter((m) => m.role === "executor" || m.role === "both");
}

/** Default orchestrated pairing: smart orchestrator + cheap executor. */
export const DEFAULT_ORCHESTRATOR_ID = "openai:gpt-5.6-luna";
export const DEFAULT_EXECUTOR_ID = "openai:gpt-5.6-luna";

function normalizedModelName(provider: string, name: string): string {
  if (provider === "google") return normalizedGoogleModelName(name);
  return name;
}

function normalizedGoogleModelName(name: string): string {
  if (name === "gemini-3.1-pro-preview") return "gemini-3.1-pro";
  if (name === "gemini-3-flash-preview") return "gemini-3-flash";
  if (name === "gemini-3.1-pro-low" || name === "gemini-3.1-pro-high") {
    return "gemini-3.1-pro";
  }
  if (
    name === "gemini-3.5-flash-low" ||
    name === "gemini-3.5-flash-medium" ||
    name === "gemini-3.5-flash-high"
  ) {
    return "gemini-3.5-flash";
  }
  return name;
}

function isOpenAiCompatibleProvider(provider: string | null | undefined): boolean {
  return Boolean(
    provider && !["anthropic", "openai", "google", "kimi", "mimo", "openrouter"].includes(provider),
  );
}

export function selectionsFromSettings(
  settings: ModeModelSettings | null | undefined,
  fallback: ModelRef,
): ModeModelSelections {
  return {
    act: selectionFromRef(settings?.act ?? fallback),
    plan: selectionFromRef(settings?.plan ?? fallback),
    goal: selectionFromRef(settings?.goal ?? settings?.act ?? fallback),
    daedalus: selectionFromRef(settings?.daedalus ?? settings?.act ?? fallback),
  };
}
