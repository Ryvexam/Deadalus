use daedalus_core::{EffortMode, ModelCapabilities, ModelRef};

pub const PROVIDER_ID: &str = "mimo";

/// Default Mimo Token Plan model.
pub const MODEL_ID: &str = "mimo-v2.5-pro";
pub const MODEL_WINDOW: u32 = 1_048_576;
pub const MODEL_MAX_OUTPUT: u32 = 131_072;

/// Every Mimo Token Plan model exposed by this provider.
pub const MODEL_IDS: &[&str] = &["mimo-v2.5-pro", "mimo-v2.5"];

struct MimoModelInfo {
    id: &'static str,
    context_window: u32,
    preferred_window: u32,
    max_output_tokens: u32,
    supports_images: bool,
}

const MODELS: &[MimoModelInfo] = &[
    MimoModelInfo {
        id: "mimo-v2.5-pro",
        context_window: MODEL_WINDOW,
        preferred_window: 943_718,
        max_output_tokens: MODEL_MAX_OUTPUT,
        supports_images: false,
    },
    MimoModelInfo {
        id: "mimo-v2.5",
        context_window: MODEL_WINDOW,
        preferred_window: 943_718,
        max_output_tokens: MODEL_MAX_OUTPUT,
        supports_images: true,
    },
];

fn model_info(model_id: &str) -> &'static MimoModelInfo {
    MODELS
        .iter()
        .find(|info| info.id == model_id)
        .unwrap_or(&MODELS[0])
}

pub fn capabilities(model: &ModelRef) -> ModelCapabilities {
    let info = model_info(&model.name);
    ModelCapabilities {
        model: model.clone(),
        context_window: info.context_window,
        preferred_window: info.preferred_window,
        max_output_tokens: info.max_output_tokens,
        supports_thinking: true,
        visible_thinking: true,
        supports_tools: true,
        supports_images: info.supports_images,
        effort_mode: EffortMode::None,
    }
}
