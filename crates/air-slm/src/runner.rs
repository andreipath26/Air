//! CPU llama.cpp server integration, resource bounds, and verified escalation.
use crate::grammar::OutputGrammar;
use crate::prompt::{StablePrompt, StablePromptBuilder, STABLE_SYSTEM_PROMPT};
use air_core::verification::GeneratedOutputVerifier;
use serde_json::{json, Value};
use std::{
    fs,
    io::Read,
    path::Path,
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
const MAX_PROMPT_BYTES: usize = 16 * 1024;
const MAX_SYSTEM_PROMPT_BYTES: usize = 8 * 1024;
const CODE_TEMPERATURE: f32 = 0.2;
const CODE_TOP_P: f32 = 0.95;
const MAX_OUTPUT_BYTES: usize = 32 * 1024;
const MAX_RSS_BYTES: u64 = 8 * 1024 * 1024 * 1024;
const MAX_CONTEXT_TOKENS: u32 = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelFamily {
    Gemma4E2b,
    SmolLm3B,
    /// Compatibility label for a caller-provided local Qwen2.5-Coder 7B GGUF.
    /// It does not imply that this model was downloaded or executed.
    Qwen25Coder7B,
}
impl ModelFamily {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Gemma4E2b => "Gemma 4 E2B",
            Self::SmolLm3B => "SmolLM3 3B",
            Self::Qwen25Coder7B => "Qwen2.5-Coder 7B",
        }
    }
    /// Conservative context recommendation for the Dell CPU-first profile.
    pub fn recommended_context(self) -> u32 {
        match self {
            Self::Qwen25Coder7B => 2048,
            _ => 4096,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThinkingMode {
    Direct,
    Budgeted { reasoning_tokens: u16 },
}
impl ThinkingMode {
    fn budget(self) -> Result<u16, String> {
        match self {
            Self::Direct => Ok(0),
            Self::Budgeted { reasoning_tokens } if (1..=1024).contains(&reasoning_tokens) => {
                Ok(reasoning_tokens)
            }
            _ => Err("thinking budget must be in 1..=1024".into()),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceLimits {
    pub max_rss_bytes: u64,
    pub context_tokens: u32,
    pub max_new_tokens: u32,
}
impl Default for ResourceLimits {
    fn default() -> Self {
        Self {
            max_rss_bytes: 6 * 1024 * 1024 * 1024,
            context_tokens: 2048,
            max_new_tokens: 256,
        }
    }
}
impl ResourceLimits {
    pub fn validate(self) -> Result<Self, String> {
        if self.max_rss_bytes == 0 || self.max_rss_bytes > MAX_RSS_BYTES {
            return Err(format!("RSS cap must be in 1..={MAX_RSS_BYTES} bytes"));
        }
        if self.context_tokens == 0 || self.context_tokens > MAX_CONTEXT_TOKENS {
            return Err(format!(
                "context cap must be in 1..={MAX_CONTEXT_TOKENS} tokens"
            ));
        }
        if self.max_new_tokens == 0 || self.max_new_tokens > self.context_tokens {
            return Err("generation cap must fit within context cap".into());
        }
        Ok(self)
    }
    /// Resolve requested limits against a model-specific hard context ceiling.
    /// Qwen 2.5 Coder uses the conservative 2,048-token ceiling on the Dell profile.
    pub fn effective_for(self, family: ModelFamily) -> Result<Self, String> {
        let mut limits = self.validate()?;
        limits.context_tokens = limits.context_tokens.min(family.recommended_context());
        limits.max_new_tokens = limits.max_new_tokens.min(limits.context_tokens);
        Ok(limits)
    }
}
/// Token-free self-speculative n-gram drafting for llama.cpp's CPU server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpeculativeConfig {
    pub enabled: bool,
    pub min_draft_tokens: u32,
    pub max_draft_tokens: u32,
    pub ngram_size_n: u32,
    pub ngram_size_m: u32,
    pub min_hits: u32,
}
impl Default for SpeculativeConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            min_draft_tokens: 0,
            max_draft_tokens: 3,
            ngram_size_n: 12,
            ngram_size_m: 48,
            min_hits: 1,
        }
    }
}
impl SpeculativeConfig {
    pub fn validate(self) -> Result<Self, String> {
        if !self.enabled {
            return Ok(self);
        }
        if self.max_draft_tokens == 0
            || self.max_draft_tokens > 32
            || self.min_draft_tokens > self.max_draft_tokens
            || self.ngram_size_n == 0
            || self.ngram_size_n > 64
            || self.ngram_size_m < self.ngram_size_n
            || self.ngram_size_m > 256
            || self.min_hits == 0
            || self.min_hits > 32
        {
            return Err("invalid ngram-simple speculative configuration".into());
        }
        Ok(self)
    }
    fn append_server_args(self, args: &mut Vec<std::ffi::OsString>) {
        if !self.enabled {
            return;
        }
        args.extend([
            format!("--spec-type=ngram-simple").into(),
            format!("--spec-ngram-simple-size-n={}", self.ngram_size_n).into(),
            format!("--spec-ngram-simple-size-m={}", self.ngram_size_m).into(),
            format!("--spec-ngram-simple-min-hits={}", self.min_hits).into(),
            format!("--spec-draft-n-min={}", self.min_draft_tokens).into(),
            format!("--spec-draft-n-max={}", self.max_draft_tokens).into(),
        ]);
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenerationOptions {
    pub thinking: ThinkingMode,
    pub max_new_tokens: u32,
    /// Apply server-side GBNF token constraints and a filler-free output check.
    pub grammar: Option<OutputGrammar>,
}
impl Default for GenerationOptions {
    fn default() -> Self {
        Self {
            thinking: ThinkingMode::Direct,
            max_new_tokens: 256,
            grammar: None,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Completion {
    pub text: String,
    pub elapsed: Duration,
}
pub trait CompletionBackend: Send + Sync {
    fn complete(&self, prompt: &str, options: &GenerationOptions) -> Result<Completion, String>;
}

/// Construct the Linux prlimit invocation. RLIMIT_AS is applied before llama.cpp
/// executes or maps the GGUF; the RSS watchdog remains a secondary guard.
fn prlimit_command_args(
    executable: &Path,
    model: &Path,
    port: u16,
    limits: ResourceLimits,
    threads: usize,
    speculative: SpeculativeConfig,
) -> Vec<std::ffi::OsString> {
    use std::ffi::OsString;
    let mut args = vec![
        OsString::from(format!("--as={}", limits.max_rss_bytes)),
        OsString::from("--"),
        executable.as_os_str().to_owned(),
        OsString::from("--model"),
        model.as_os_str().to_owned(),
        OsString::from("--host"),
        OsString::from("127.0.0.1"),
        OsString::from("--port"),
        OsString::from(port.to_string()),
        OsString::from("--ctx-size"),
        OsString::from(limits.context_tokens.to_string()),
        OsString::from("--n-gpu-layers"),
        OsString::from("0"),
        OsString::from("--threads"),
        OsString::from(threads.to_string()),
        OsString::from("--threads-batch"),
        OsString::from(threads.to_string()),
        OsString::from("--load-mode=mmap"),
        OsString::from("--cache-prompt"),
        OsString::from("--cache-reuse=64"),
        OsString::from("--cache-type-k=q8_0"),
        OsString::from("--cache-type-v=q8_0"),
        OsString::from("--no-webui"),
    ];
    speculative.append_server_args(&mut args);
    args
}

/// Owns a CPU-only llama.cpp loopback server loading a local GGUF file.
/// An RSS watchdog polls every 10ms and terminates the server when it crosses
/// the configured cap; context and generation are also bounded per request.
pub struct LlamaCppRunner {
    child: Arc<Mutex<Child>>,
    endpoint: String,
    model_name: String,
    limits: ResourceLimits,
    watchdog_active: Arc<AtomicBool>,
    rss_exceeded: Arc<AtomicBool>,
    watchdog: Mutex<Option<JoinHandle<()>>>,
}
impl LlamaCppRunner {
    pub fn launch(
        executable: impl AsRef<Path>,
        gguf: impl AsRef<Path>,
        family: ModelFamily,
        port: u16,
        limits: ResourceLimits,
    ) -> Result<Self, String> {
        Self::launch_with_speculative(
            executable,
            gguf,
            family,
            port,
            limits,
            SpeculativeConfig::default(),
        )
    }
    /// Launch llama.cpp with optional zero-extra-model ngram-simple drafting.
    pub fn launch_with_speculative(
        executable: impl AsRef<Path>,
        gguf: impl AsRef<Path>,
        family: ModelFamily,
        port: u16,
        limits: ResourceLimits,
        speculative: SpeculativeConfig,
    ) -> Result<Self, String> {
        let speculative = speculative.validate()?;
        let limits = limits.effective_for(family)?;
        if port == 0 {
            return Err("port must be nonzero".into());
        }
        let file = gguf.as_ref();
        if !file.is_file() || file.extension().and_then(|x| x.to_str()) != Some("gguf") {
            return Err("model must be an existing GGUF file".into());
        }
        let file = fs::canonicalize(file).map_err(|e| format!("GGUF path: {e}"))?;
        let threads = thread::available_parallelism()
            .map_or(2, usize::from)
            .min(4);
        let args = prlimit_command_args(
            executable.as_ref(),
            &file,
            port,
            limits,
            threads,
            speculative,
        );
        let child = Command::new("prlimit")
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| {
                format!("prlimit is required to enforce the AIR SLM address-space cap: {e}")
            })?;
        let child = Arc::new(Mutex::new(child));
        let active = Arc::new(AtomicBool::new(true));
        let exceeded = Arc::new(AtomicBool::new(false));
        let watch_child = Arc::clone(&child);
        let watch_active = Arc::clone(&active);
        let watch_exceeded = Arc::clone(&exceeded);
        let rss_cap = limits.max_rss_bytes;
        let watchdog = thread::spawn(move || {
            while watch_active.load(Ordering::Acquire) {
                let mut should_stop = false;
                if let Ok(mut process) = watch_child.lock() {
                    match fs::read_to_string(format!("/proc/{}/status", process.id())) {
                        Ok(status) => {
                            let rss = status
                                .lines()
                                .find(|line| line.starts_with("VmRSS:"))
                                .and_then(|line| line.split_whitespace().nth(1))
                                .and_then(|kb| kb.parse::<u64>().ok())
                                .map(|kb| kb.saturating_mul(1024));
                            if rss.is_none() || rss.is_some_and(|bytes| bytes > rss_cap) {
                                watch_exceeded.store(true, Ordering::Release);
                                should_stop = true;
                            }
                        }
                        Err(_) => {
                            if process.try_wait().ok().flatten().is_none() {
                                watch_exceeded.store(true, Ordering::Release);
                                should_stop = true;
                            } else {
                                break;
                            }
                        }
                    }
                    if should_stop {
                        let _ = process.kill();
                        let _ = process.wait();
                        break;
                    }
                } else {
                    watch_exceeded.store(true, Ordering::Release);
                    break;
                }
                thread::sleep(Duration::from_millis(10));
            }
        });
        let runner = Self {
            child,
            endpoint: format!("http://127.0.0.1:{port}/v1/chat/completions"),
            model_name: family.as_str().into(),
            limits,
            watchdog_active: active,
            rss_exceeded: exceeded,
            watchdog: Mutex::new(Some(watchdog)),
        };
        runner.wait_ready()?;
        Ok(runner)
    }
    fn wait_ready(&self) -> Result<(), String> {
        let health = self.endpoint.replace("/v1/chat/completions", "/health");
        let agent = ureq::AgentBuilder::new()
            .redirects(0)
            .timeout_connect(Duration::from_millis(500))
            .timeout(Duration::from_secs(1))
            .build();
        let deadline = Instant::now() + Duration::from_secs(180);
        loop {
            if self.rss_exceeded.load(Ordering::Acquire) {
                self.stop();
                return Err("llama.cpp exceeded its RSS cap during startup".into());
            }
            let exited = match self.child.lock() {
                Ok(mut child) => match child.try_wait() {
                    Ok(status) => status.is_some(),
                    Err(_) => true,
                },
                Err(_) => true,
            };
            if exited {
                self.stop();
                return Err("llama.cpp exited before its health endpoint became ready".into());
            }
            if agent.get(&health).call().is_ok() {
                return Ok(());
            }
            if Instant::now() >= deadline {
                self.stop();
                return Err("timed out waiting 180 seconds for llama.cpp health endpoint".into());
            }
            thread::sleep(Duration::from_millis(100));
        }
    }
    pub fn limits(&self) -> ResourceLimits {
        self.limits
    }
    fn stop(&self) {
        self.watchdog_active.store(false, Ordering::Release);
        if let Ok(mut c) = self.child.lock() {
            let _ = c.kill();
            let _ = c.wait();
        }
        if let Ok(mut w) = self.watchdog.lock() {
            if let Some(handle) = w.take() {
                let _ = handle.join();
            }
        }
    }
    fn request(
        &self,
        system_prompt: &str,
        prompt: &str,
        options: &GenerationOptions,
    ) -> Result<Completion, String> {
        if self.rss_exceeded.load(Ordering::Acquire) {
            return Err(
                "llama.cpp RSS watchdog terminated the server at its configured cap".into(),
            );
        }
        if system_prompt.is_empty()
            || system_prompt.len() > MAX_SYSTEM_PROMPT_BYTES
            || prompt.is_empty()
            || prompt.len() > MAX_PROMPT_BYTES
        {
            return Err("stable system/user prompt exceeds byte limits".into());
        }
        let token_cap = options.max_new_tokens.min(self.limits.max_new_tokens);
        if token_cap == 0 || token_cap > self.limits.context_tokens {
            return Err("invalid output token budget".into());
        }
        let thinking = options.thinking.budget()?;
        let started = Instant::now();
        let mut body = json!({"model":self.model_name,"messages":[{"role":"system","content":system_prompt},{"role":"user","content":prompt}],
            "temperature":CODE_TEMPERATURE,"top_p":CODE_TOP_P,"max_tokens":token_cap,"stream":false,
            "chat_template_kwargs":{"enable_thinking":thinking>0,"reasoning_budget":thinking}});
        if let Some(grammar) = options.grammar {
            body["grammar"] = Value::String(grammar.gbnf().to_owned());
        }
        let agent = ureq::AgentBuilder::new()
            .redirects(0)
            .timeout_connect(Duration::from_secs(2))
            .timeout(Duration::from_secs(120))
            .build();
        let response = agent
            .post(&self.endpoint)
            .send_json(body)
            .map_err(|e| e.to_string())?;
        let mut raw = String::new();
        response
            .into_reader()
            .take((MAX_OUTPUT_BYTES * 4 + 1) as u64)
            .read_to_string(&mut raw)
            .map_err(|e| e.to_string())?;
        if self.rss_exceeded.load(Ordering::Acquire) {
            return Err(
                "llama.cpp RSS watchdog terminated the server at its configured cap".into(),
            );
        }
        if raw.len() > MAX_OUTPUT_BYTES * 4 {
            return Err("llama.cpp response exceeds byte cap".into());
        }
        let value: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
        let text = value
            .pointer("/choices/0/message/content")
            .and_then(Value::as_str)
            .ok_or("missing llama.cpp message content")?;
        if text.len() > MAX_OUTPUT_BYTES {
            return Err("generated output exceeds byte cap".into());
        }
        Ok(Completion {
            text: text.to_owned(),
            elapsed: started.elapsed(),
        })
    }
}
impl LlamaCppRunner {
    /// Run with a byte-stable system/symbol prefix while allowing the user task to vary.
    pub fn complete_with_stable_prompt(
        &self,
        prompt: &StablePrompt,
        options: &GenerationOptions,
    ) -> Result<Completion, String> {
        self.request(prompt.system_prefix(), prompt.user_prompt(), options)
    }
}
impl CompletionBackend for LlamaCppRunner {
    fn complete(&self, prompt: &str, options: &GenerationOptions) -> Result<Completion, String> {
        if prompt.is_empty() || prompt.len() > MAX_PROMPT_BYTES {
            return Err("prompt is empty or exceeds byte cap".into());
        }
        let stable = StablePromptBuilder::default().build(prompt)?;
        self.complete_with_stable_prompt(&stable, options)
    }
}
impl Drop for LlamaCppRunner {
    fn drop(&mut self) {
        self.stop()
    }
}

/// Stable headless backend; every request returns the same configured result.
pub struct DeterministicMock {
    response: String,
}
impl DeterministicMock {
    pub fn new(response: impl Into<String>) -> Self {
        Self {
            response: response.into(),
        }
    }
}
impl Default for DeterministicMock {
    fn default() -> Self {
        Self::new("mock completion")
    }
}
impl CompletionBackend for DeterministicMock {
    fn complete(&self, prompt: &str, options: &GenerationOptions) -> Result<Completion, String> {
        if prompt.is_empty() || prompt.len() > MAX_PROMPT_BYTES {
            return Err("prompt is empty or exceeds byte cap".into());
        }
        options.thinking.budget()?;
        Ok(Completion {
            text: self.response.clone(),
            elapsed: Duration::ZERO,
        })
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedCompletion {
    pub completion: Completion,
}
/// Never returns an accepted SLM answer unless AIR core's task-specific verifier passes it.
pub fn run_verified<B: CompletionBackend, V: GeneratedOutputVerifier>(
    backend: &B,
    verifier: &V,
    prompt: &str,
    options: &GenerationOptions,
) -> Result<VerifiedCompletion, String> {
    let mut completion = backend.complete(prompt, options)?;
    if let Some(grammar) = options.grammar {
        completion.text = grammar.filter_output(&completion.text)?;
    }
    if completion.text.trim().is_empty() || completion.text.len() > MAX_OUTPUT_BYTES {
        return Err("candidate output is empty or exceeds output cap".into());
    }
    verifier
        .verify(prompt, &completion.text)
        .map_err(|e| format!("air-core verification rejected candidate: {e}"))?;
    Ok(VerifiedCompletion { completion })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoutedAnswer {
    NeuroSymbolic { output: String },
    VerifiedSlm { output: String, elapsed: Duration },
}
/// Run the AIR answer path first. Confident requests return that result; low
/// confidence or explicit deep/! requests escalate and require AIR-core verification.
pub fn route_and_run_verified<B, V, F>(
    backend: &B,
    verifier: &V,
    prompt: &str,
    confidence: f32,
    threshold: f32,
    options: &GenerationOptions,
    neuro_symbolic: F,
) -> Result<RoutedAnswer, String>
where
    B: CompletionBackend,
    V: GeneratedOutputVerifier,
    F: FnOnce() -> Result<String, String>,
{
    match crate::routing::route_prompt(prompt, confidence, threshold) {
        crate::routing::RouteDecision::NeuroSymbolicOnly => {
            let output = neuro_symbolic()?;
            if output.trim().is_empty() || output.len() > MAX_OUTPUT_BYTES {
                return Err("AIR core output is empty or exceeds output cap".into());
            }
            Ok(RoutedAnswer::NeuroSymbolic { output })
        }
        crate::routing::RouteDecision::EscalateToSlm { .. } => {
            let user_prompt = prompt.trim_start();
            let clean = if let Some(rest) = user_prompt.strip_prefix('!') {
                rest.trim_start()
            } else if user_prompt
                .split_whitespace()
                .next()
                .is_some_and(|w| w.eq_ignore_ascii_case("deep"))
            {
                user_prompt
                    .split_once(char::is_whitespace)
                    .map_or("", |(_, rest)| rest.trim_start())
            } else {
                user_prompt
            };
            let verified = run_verified(backend, verifier, clean, options)?;
            Ok(RoutedAnswer::VerifiedSlm {
                output: verified.completion.text,
                elapsed: verified.completion.elapsed,
            })
        }
    }
}

#[cfg(test)]
mod behavior_tests {
    use super::*;
    struct Accept;
    impl GeneratedOutputVerifier for Accept {
        type Error = &'static str;
        fn verify(&self, q: &str, c: &str) -> Result<(), Self::Error> {
            if q == "task" && c == "answer" {
                Ok(())
            } else {
                Err("mismatch")
            }
        }
    }
    struct Reject;
    impl GeneratedOutputVerifier for Reject {
        type Error = &'static str;
        fn verify(&self, _: &str, _: &str) -> Result<(), Self::Error> {
            Err("rejected")
        }
    }
    #[test]
    fn model_names_and_recommended_context() {
        assert_eq!(ModelFamily::Gemma4E2b.as_str(), "Gemma 4 E2B");
        assert_eq!(ModelFamily::SmolLm3B.as_str(), "SmolLM3 3B");
        assert_eq!(ModelFamily::Qwen25Coder7B.as_str(), "Qwen2.5-Coder 7B");
        assert_eq!(ModelFamily::Gemma4E2b.recommended_context(), 4096);
        assert_eq!(ModelFamily::SmolLm3B.recommended_context(), 4096);
        assert_eq!(ModelFamily::Qwen25Coder7B.recommended_context(), 2048);
    }
    #[test]
    fn rss_can_lower_but_not_raise_cap() {
        assert!(ResourceLimits {
            max_rss_bytes: 1024,
            ..Default::default()
        }
        .validate()
        .is_ok());
        assert!(ResourceLimits {
            max_rss_bytes: MAX_RSS_BYTES,
            ..Default::default()
        }
        .validate()
        .is_ok());
        assert!(ResourceLimits {
            max_rss_bytes: MAX_RSS_BYTES + 1,
            ..Default::default()
        }
        .validate()
        .is_err());
        assert!(ResourceLimits {
            max_rss_bytes: 0,
            ..Default::default()
        }
        .validate()
        .is_err());
    }
    #[test]
    fn qwen_context_is_hard_capped_for_dell_profile() {
        let requested = ResourceLimits {
            context_tokens: 4096,
            max_new_tokens: 256,
            ..ResourceLimits::default()
        };
        let effective = requested.effective_for(ModelFamily::Qwen25Coder7B).unwrap();
        assert_eq!(effective.context_tokens, 2048);
        assert_eq!(effective.max_new_tokens, 256);
        assert_eq!(
            effective.max_rss_bytes,
            ResourceLimits::default().max_rss_bytes
        );
        assert_eq!(
            requested
                .effective_for(ModelFamily::Gemma4E2b)
                .unwrap()
                .context_tokens,
            4096
        );
    }
    #[test]
    fn context_and_generation_caps() {
        assert!(ResourceLimits {
            context_tokens: 1,
            max_new_tokens: 1,
            ..Default::default()
        }
        .validate()
        .is_ok());
        assert!(ResourceLimits {
            context_tokens: MAX_CONTEXT_TOKENS,
            max_new_tokens: 1,
            ..Default::default()
        }
        .validate()
        .is_ok());
        assert!(ResourceLimits {
            context_tokens: MAX_CONTEXT_TOKENS + 1,
            ..Default::default()
        }
        .validate()
        .is_err());
        assert!(ResourceLimits {
            context_tokens: 128,
            max_new_tokens: 129,
            ..Default::default()
        }
        .validate()
        .is_err());
        assert!(ResourceLimits {
            max_new_tokens: 0,
            ..Default::default()
        }
        .validate()
        .is_err());
    }
    #[test]
    fn reasoning_budget_toggle_is_bounded() {
        assert_eq!(ThinkingMode::Direct.budget().unwrap(), 0);
        assert_eq!(
            ThinkingMode::Budgeted {
                reasoning_tokens: 1
            }
            .budget()
            .unwrap(),
            1
        );
        assert_eq!(
            ThinkingMode::Budgeted {
                reasoning_tokens: 1024
            }
            .budget()
            .unwrap(),
            1024
        );
        assert!(ThinkingMode::Budgeted {
            reasoning_tokens: 0
        }
        .budget()
        .is_err());
        assert!(ThinkingMode::Budgeted {
            reasoning_tokens: 1025
        }
        .budget()
        .is_err());
    }
    #[test]
    fn mock_is_repeatable_and_zero_latency() {
        let m = DeterministicMock::new("fixed");
        let a = m.complete("same", &GenerationOptions::default()).unwrap();
        let b = m.complete("same", &GenerationOptions::default()).unwrap();
        assert_eq!(a.text, "fixed");
        assert_eq!(a, b);
        assert_eq!(a.elapsed, Duration::ZERO);
    }
    #[test]
    fn mock_rejects_empty_large_prompt_and_invalid_mode() {
        let m = DeterministicMock::default();
        assert!(m.complete("", &GenerationOptions::default()).is_err());
        assert!(m
            .complete(
                &"x".repeat(MAX_PROMPT_BYTES + 1),
                &GenerationOptions::default()
            )
            .is_err());
        assert!(m
            .complete(
                "q",
                &GenerationOptions {
                    thinking: ThinkingMode::Budgeted {
                        reasoning_tokens: 0
                    },
                    max_new_tokens: 1,
                    grammar: None
                }
            )
            .is_err());
    }
    #[test]
    fn air_core_verifier_accepts_exact_answer_and_rejects_other() {
        assert_eq!(
            run_verified(
                &DeterministicMock::new("answer"),
                &Accept,
                "task",
                &GenerationOptions::default()
            )
            .unwrap()
            .completion
            .text,
            "answer"
        );
        assert!(run_verified(
            &DeterministicMock::new("wrong"),
            &Accept,
            "task",
            &GenerationOptions::default()
        )
        .is_err());
        assert!(run_verified(
            &DeterministicMock::new("answer"),
            &Reject,
            "task",
            &GenerationOptions::default()
        )
        .is_err());
    }
    #[test]
    fn verifier_not_called_for_empty_or_oversized_candidate() {
        assert!(run_verified(
            &DeterministicMock::new(" "),
            &Reject,
            "task",
            &GenerationOptions::default()
        )
        .is_err());
        assert!(run_verified(
            &DeterministicMock::new("x".repeat(MAX_OUTPUT_BYTES + 1)),
            &Accept,
            "task",
            &GenerationOptions::default()
        )
        .is_err());
    }
    #[test]
    fn grammar_is_attached_to_verified_generation_and_filters_mock_output() {
        struct AcceptRust;
        impl GeneratedOutputVerifier for AcceptRust {
            type Error = &'static str;
            fn verify(&self, _: &str, candidate: &str) -> Result<(), Self::Error> {
                if candidate.starts_with("pub fn ") {
                    Ok(())
                } else {
                    Err("not Rust")
                }
            }
        }
        let options = GenerationOptions {
            thinking: ThinkingMode::Direct,
            max_new_tokens: 32,
            grammar: Some(OutputGrammar::Rust),
        };
        let answer = run_verified(
            &DeterministicMock::new("  pub fn answer() -> u32 { 42 }  "),
            &AcceptRust,
            "task",
            &options,
        )
        .unwrap();
        assert_eq!(answer.completion.text, "pub fn answer() -> u32 { 42 }");
        assert!(run_verified(
            &DeterministicMock::new("Here is the code: pub fn answer() {}"),
            &AcceptRust,
            "task",
            &options
        )
        .is_err());
    }
    #[test]
    fn mock_thinking_toggle_preserves_fixture_output() {
        let m = DeterministicMock::new("stable");
        let direct = GenerationOptions {
            thinking: ThinkingMode::Direct,
            max_new_tokens: 32,
            grammar: None,
        };
        let budgeted = GenerationOptions {
            thinking: ThinkingMode::Budgeted {
                reasoning_tokens: 32,
            },
            max_new_tokens: 32,
            grammar: None,
        };
        assert_eq!(
            m.complete("p", &direct).unwrap().text,
            m.complete("p", &budgeted).unwrap().text
        );
    }
    #[test]
    fn high_confidence_uses_neuro_symbolic_callback() {
        let a = route_and_run_verified(
            &DeterministicMock::new("unused"),
            &Accept,
            "task",
            0.9,
            0.3,
            &GenerationOptions::default(),
            || Ok("symbolic".into()),
        )
        .unwrap();
        assert_eq!(
            a,
            RoutedAnswer::NeuroSymbolic {
                output: "symbolic".into()
            }
        );
    }
    #[test]
    fn explicit_deep_uses_verified_slm_path() {
        let a = route_and_run_verified(
            &DeterministicMock::new("answer"),
            &Accept,
            "deep task",
            0.9,
            0.3,
            &GenerationOptions::default(),
            || panic!("should escalate"),
        )
        .unwrap();
        assert_eq!(
            a,
            RoutedAnswer::VerifiedSlm {
                output: "answer".into(),
                elapsed: Duration::ZERO
            }
        );
    }
    #[test]
    fn bang_trigger_strips_prefix_and_checks_output() {
        let a = route_and_run_verified(
            &DeterministicMock::new("answer"),
            &Accept,
            "! task",
            0.9,
            0.3,
            &GenerationOptions::default(),
            || panic!("should escalate"),
        )
        .unwrap();
        assert!(matches!(a,RoutedAnswer::VerifiedSlm{output,..} if output=="answer"));
    }
    #[test]
    fn uncertain_request_escalates_and_rejected_slm_never_returns() {
        let a = route_and_run_verified(
            &DeterministicMock::new("answer"),
            &Accept,
            "task",
            0.1,
            0.3,
            &GenerationOptions::default(),
            || panic!("should escalate"),
        )
        .unwrap();
        assert!(matches!(a, RoutedAnswer::VerifiedSlm { .. }));
        assert!(route_and_run_verified(
            &DeterministicMock::new("answer"),
            &Reject,
            "deep task",
            0.9,
            0.3,
            &GenerationOptions::default(),
            || Ok("unused".into())
        )
        .is_err());
    }
}

#[cfg(test)]
mod prlimit_tests {
    use super::*;
    #[test]
    fn speculative_flags_propagate_to_llama_server_without_extra_model() {
        let mut config = SpeculativeConfig::default();
        config.enabled = true;
        config.min_draft_tokens = 1;
        config.max_draft_tokens = 7;
        config.ngram_size_n = 8;
        config.ngram_size_m = 32;
        config.min_hits = 2;
        let args = prlimit_command_args(
            Path::new("/usr/bin/llama-server"),
            Path::new("/models/local.gguf"),
            8080,
            ResourceLimits::default(),
            4,
            config,
        )
        .into_iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect::<Vec<_>>();
        assert!(args.contains(&"--spec-type=ngram-simple".to_owned()));
        assert!(args.contains(&"--spec-ngram-simple-size-n=8".to_owned()));
        assert!(args.contains(&"--spec-ngram-simple-size-m=32".to_owned()));
        assert!(args.contains(&"--spec-ngram-simple-min-hits=2".to_owned()));
        assert!(args.contains(&"--spec-draft-n-min=1".to_owned()));
        assert!(args.contains(&"--spec-draft-n-max=7".to_owned()));
    }
    #[test]
    fn speculative_config_is_bounded_and_defaults_off() {
        assert!(!SpeculativeConfig::default().enabled);
        assert!(SpeculativeConfig {
            enabled: true,
            max_draft_tokens: 8,
            min_draft_tokens: 2,
            ..Default::default()
        }
        .validate()
        .is_ok());
        assert!(SpeculativeConfig {
            enabled: true,
            max_draft_tokens: 0,
            ..Default::default()
        }
        .validate()
        .is_err());
        assert!(SpeculativeConfig {
            enabled: true,
            min_draft_tokens: 9,
            max_draft_tokens: 8,
            ..Default::default()
        }
        .validate()
        .is_err());
    }
    #[test]
    fn prlimit_precedes_server_and_applies_configured_address_cap() {
        let limits = ResourceLimits {
            max_rss_bytes: 5 * 1024 * 1024 * 1024,
            context_tokens: 3072,
            max_new_tokens: 256,
        };
        let args = prlimit_command_args(
            Path::new("/usr/bin/llama-server"),
            Path::new("/models/local.gguf"),
            8080,
            limits,
            4,
            SpeculativeConfig::default(),
        );
        let text: Vec<_> = args
            .iter()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        assert_eq!(text[0], "--as=5368709120");
        assert_eq!(text[1], "--");
        assert_eq!(text[2], "/usr/bin/llama-server");
        assert!(text
            .windows(2)
            .any(|pair| pair[0] == "--ctx-size" && pair[1] == "3072"));
        assert!(text
            .windows(2)
            .any(|pair| pair[0] == "--n-gpu-layers" && pair[1] == "0"));
        assert!(
            text.contains(&"--threads=4".to_owned())
                || text
                    .windows(2)
                    .any(|pair| pair[0] == "--threads" && pair[1] == "4")
        );
        for flag in [
            "--load-mode=mmap",
            "--cache-prompt",
            "--cache-reuse=64",
            "--cache-type-k=q8_0",
            "--cache-type-v=q8_0",
        ] {
            assert!(
                text.contains(&flag.to_owned()),
                "missing runner cache flag {flag}"
            );
        }
    }
}
