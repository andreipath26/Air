//! Resource-bounded local SLM inference and escalation for AIR.
pub mod grammar;
#[cfg(feature = "llama-cpp-ffi")]
pub mod native_ffi;
pub mod patch_protocol;
pub mod prompt;
pub mod repair_adapter;
pub mod routing;
pub mod runner;
pub use grammar::OutputGrammar;
pub use prompt::{StablePrompt, StablePromptBuilder, STABLE_SYSTEM_PROMPT};
pub use routing::{route_fuzzy, route_prompt, EscalationReason, FuzzyRoute, RouteDecision};
pub use runner::{
    route_and_run_verified, run_verified, Completion, CompletionBackend, DeterministicMock,
    GenerationOptions, LlamaCppRunner, ModelFamily, ResourceLimits, RoutedAnswer,
    SpeculativeConfig, ThinkingMode, VerifiedCompletion,
};
pub mod github_tool;
pub use github_tool::{
    validate_tool_call, ArgumentKind, ArgumentSpec, ToolSpec, ValidatedToolCall,
    GITHUB_TOOL_CALL_GBNF,
};

pub mod openset;
pub use openset::OpenSetBackend;
