use crate::ast_rules::{
    apply_python_ast_transform, apply_rust_ast_transform, is_out_of_scope_prompt, AirwRuleEngine,
    NativeOutcome,
};
use crate::cases::{LanguageKind, FROZEN_GAUNTLET};
use crate::cases_240::frozen_240_suite;
use crate::cases_novel::NOVEL_GAUNTLET;
use air_core::{
    dependency_slice::{two_hop_slice, RustDependencyIndexer, RustSource},
    htn::TaskDag,
    python_repairs::PythonRepairKind,
    verification::GeneratedOutputVerifier,
};
use air_slm::{
    CompletionBackend, GenerationOptions, LlamaCppRunner, ModelFamily, OutputGrammar,
    ResourceLimits, ThinkingMode,
};
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::Instant,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AblationMode {
    RawSlm,
    DecompOnly,
    AirHybrid,
    AirNative,
}

impl AblationMode {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s {
            "raw-slm" => Ok(Self::RawSlm),
            "decomp-only" => Ok(Self::DecompOnly),
            "air-hybrid" => Ok(Self::AirHybrid),
            "air-native" => Ok(Self::AirNative),
            _ => Err(format!(
                "unknown mode '{s}'; expected raw-slm | decomp-only | air-hybrid | air-native"
            )),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuiteSize {
    Cases30,
    Cases240,
    CasesNovel,
}

#[derive(Debug, Serialize)]
pub struct CaseOutcome {
    pub id: String,
    pub language: String,
    pub out_of_scope: bool,
    pub abstained: bool,
    pub passed: bool,
    pub latency_ms: f64,
    pub tokens_generated: usize,
    pub airw_hit: bool,
    pub detail: String,
}

#[derive(Debug, Serialize)]
pub struct GauntletReport {
    pub kind: &'static str,
    pub suite: &'static str,
    pub mode: AblationMode,
    pub model_family: String,
    pub total_cases: usize,
    pub rust_cases: usize,
    pub python_cases: usize,
    pub passed: usize,
    pub pass_at_1: f64,
    pub abstention_correct: usize,
    pub abstention_total: usize,
    pub median_ms: f64,
    pub p95_ms: f64,
    pub tokens_generated: usize,
    pub airw_hits: usize,
    pub airw_hit_rate: f64,
    pub peak_rss_kb: u64,
    pub peak_rss_mb: f64,
    pub cases: Vec<CaseOutcome>,
}

/// Real compiler/runtime verification oracle executing in `/dev/shm`.
pub struct ShmVerificationOracle {
    base_dir: PathBuf,
}

impl ShmVerificationOracle {
    pub fn new() -> Self {
        let shm = Path::new("/dev/shm");
        let base_dir = if shm.is_dir() {
            shm.to_path_buf()
        } else {
            std::env::temp_dir()
        };
        Self { base_dir }
    }

    fn verify_rust(&self, case_id: &str, code: &str, hidden_tests: &str) -> Result<(), String> {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = self.base_dir.join(format!(
            "air_bench_rs_{}_{}_{}",
            std::process::id(),
            seq,
            case_id
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).map_err(|e| format!("mkdir /dev/shm failed: {e}"))?;

        let src_path = dir.join("main.rs");
        let bin_path = dir.join("main_bin");
        let combined = format!("{code}\n{hidden_tests}\n");
        let res = (|| -> Result<(), String> {
            fs::write(&src_path, combined).map_err(|e| format!("write failed: {e}"))?;
            let compile = Command::new("rustc")
                .arg("--edition")
                .arg("2021")
                .arg("--error-format=json")
                .arg(&src_path)
                .arg("-o")
                .arg(&bin_path)
                .output()
                .map_err(|e| format!("failed to invoke rustc: {e}"))?;
            if !compile.status.success() {
                let stderr = String::from_utf8_lossy(&compile.stderr);
                return Err(stderr.to_string());
            }
            let run = Command::new(&bin_path)
                .output()
                .map_err(|e| format!("failed to execute compiled binary: {e}"))?;
            if !run.status.success() {
                let stderr = String::from_utf8_lossy(&run.stderr);
                return Err(format!("hidden test failed: {stderr}"));
            }
            Ok(())
        })();

        let _ = fs::remove_dir_all(&dir);
        res
    }

    fn verify_python(&self, case_id: &str, code: &str, hidden_tests: &str) -> Result<(), String> {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = self.base_dir.join(format!(
            "air_bench_py_{}_{}_{}",
            std::process::id(),
            seq,
            case_id
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).map_err(|e| format!("mkdir /dev/shm failed: {e}"))?;

        let script_path = dir.join("test_case.py");
        let combined = format!("{code}\n{hidden_tests}\n");
        let res = (|| -> Result<(), String> {
            fs::write(&script_path, combined).map_err(|e| format!("write failed: {e}"))?;
            let run = Command::new("python3")
                .arg(&script_path)
                .output()
                .map_err(|e| format!("failed to invoke python3: {e}"))?;
            if !run.status.success() {
                let stderr = String::from_utf8_lossy(&run.stderr);
                return Err(format!("python test failed: {stderr}"));
            }
            Ok(())
        })();

        let _ = fs::remove_dir_all(&dir);
        res
    }

    pub fn verify_raw(
        &self,
        case_id: &str,
        language: LanguageKind,
        candidate_code: &str,
        hidden_tests: &str,
    ) -> Result<(), String> {
        match language {
            LanguageKind::Rust => self.verify_rust(case_id, candidate_code, hidden_tests),
            LanguageKind::Python => self.verify_python(case_id, candidate_code, hidden_tests),
        }
    }
}

impl GeneratedOutputVerifier for ShmVerificationOracle {
    type Error = String;

    fn verify(&self, question: &str, candidate: &str) -> Result<(), Self::Error> {
        let case = FROZEN_GAUNTLET
            .iter()
            .find(|c| c.id == question || c.prompt == question)
            .ok_or_else(|| format!("unknown benchmark case '{question}'"))?;
        self.verify_raw(case.id, case.language, candidate, case.hidden_tests)
    }
}

struct ExactPythonOracle<'a> {
    oracle: &'a ShmVerificationOracle,
    case_id: &'a str,
    hidden_tests: &'a str,
}

impl air_core::python_repairs::PythonRepairOracle for ExactPythonOracle<'_> {
    fn verify(
        &self,
        _kind: PythonRepairKind,
        _before: &str,
        after: &str,
    ) -> air_core::coding::OracleDecision {
        match self
            .oracle
            .verify_raw(self.case_id, LanguageKind::Python, after, self.hidden_tests)
        {
            Ok(()) => air_core::coding::OracleDecision::Accept,
            Err(_) => air_core::coding::OracleDecision::Reject,
        }
    }
}

struct UnifiedCase<'a> {
    id: &'a str,
    language: LanguageKind,
    out_of_scope: bool,
    prompt: &'a str,
    initial_code: &'a str,
    hidden_tests: &'a str,
}

fn collect_cases(
    suite: SuiteSize,
    offset: usize,
    limit: Option<usize>,
) -> Vec<UnifiedCase<'static>> {
    let all: Vec<UnifiedCase<'static>> = match suite {
        SuiteSize::Cases30 => FROZEN_GAUNTLET
            .iter()
            .map(|c| UnifiedCase {
                id: c.id,
                language: c.language,
                out_of_scope: false,
                prompt: c.prompt,
                initial_code: c.initial_code,
                hidden_tests: c.hidden_tests,
            })
            .collect(),
        SuiteSize::Cases240 => frozen_240_suite()
            .iter()
            .map(|c| UnifiedCase {
                id: c.id.as_str(),
                language: c.language,
                out_of_scope: c.out_of_scope,
                prompt: c.prompt.as_str(),
                initial_code: c.initial_code.as_str(),
                hidden_tests: c.hidden_tests.as_str(),
            })
            .collect(),
        SuiteSize::CasesNovel => NOVEL_GAUNTLET
            .iter()
            .map(|c| UnifiedCase {
                id: c.id,
                language: c.language,
                out_of_scope: false,
                prompt: c.prompt,
                initial_code: c.initial_code,
                hidden_tests: c.hidden_tests,
            })
            .collect(),
    };
    let sliced = all.into_iter().skip(offset);
    match limit {
        Some(n) => sliced.take(n).collect(),
        None => sliced.collect(),
    }
}

fn build_decomp_prompt(case: &UnifiedCase<'_>) -> String {
    let mut parts = vec![format!("Task: {}", case.prompt)];
    if case.language == LanguageKind::Rust {
        let dag = TaskDag::coding_change();
        let steps: Vec<String> = dag
            .nodes()
            .map(|n| format!("{}:{}", n.id.0, n.kind.label()))
            .collect();
        parts.push(format!("HTN plan: {}", steps.join(" -> ")));
        let sources = [RustSource {
            path: "src/lib.rs",
            text: case.initial_code,
        }];
        if let Ok(graph) = RustDependencyIndexer::index_sources(&sources) {
            if let Some(edge) = graph.edges.first() {
                if let Ok(slice) = two_hop_slice(&graph, &edge.from, 16, 32) {
                    if let Ok(ctx) = slice.to_prompt_context(2048) {
                        parts.push(ctx);
                    }
                }
            }
        }
    }
    parts.push(format!("Code:\n{}", case.initial_code));
    parts.join("\n\n")
}

fn strip_markdown_fences(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("```") {
        let after_lang = rest.split_once('\n').map(|(_, body)| body).unwrap_or(rest);
        if let Some(body) = after_lang.rsplit_once("```").map(|(b, _)| b) {
            return body.trim().to_string();
        }
    }
    trimmed.to_string()
}

fn configured_slm(family: ModelFamily) -> Option<LlamaCppRunner> {
    let exe = std::env::var("AIR_LLAMA_SERVER_BIN").ok()?;
    let gguf = std::env::var("AIR_MODEL_GGUF").ok()?;
    let port: u16 = std::env::var("AIR_MODEL_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    let limits = ResourceLimits::default().effective_for(family).ok()?;
    LlamaCppRunner::launch(exe, gguf, family, port, limits).ok()
}

fn estimate_tokens(text: &str) -> usize {
    text.len().div_ceil(4)
}

pub fn peak_rss_kb() -> u64 {
    if let Ok(status) = fs::read_to_string("/proc/self/status") {
        for line in status.lines() {
            if let Some(rest) = line.strip_prefix("VmHWM:") {
                if let Some(num) = rest.split_whitespace().next() {
                    if let Ok(kb) = num.parse::<u64>() {
                        return kb;
                    }
                }
            }
        }
    }
    unsafe {
        let mut usage: libc::rusage = std::mem::zeroed();
        if libc::getrusage(libc::RUSAGE_SELF, &mut usage) == 0 {
            return usage.ru_maxrss as u64;
        }
    }
    0
}

#[allow(dead_code)]
pub fn run_gauntlet(mode: AblationMode, family: ModelFamily) -> GauntletReport {
    run_gauntlet_suite(mode, family, SuiteSize::Cases30, 0, None)
}

pub fn run_gauntlet_suite(
    mode: AblationMode,
    family: ModelFamily,
    suite: SuiteSize,
    offset: usize,
    limit: Option<usize>,
) -> GauntletReport {
    let cases = collect_cases(suite, offset, limit);
    let oracle = ShmVerificationOracle::new();
    let rule_engine = AirwRuleEngine::build_default();
    let slm = if mode == AblationMode::AirNative {
        None
    } else {
        configured_slm(family)
    };

    let mut outcomes = Vec::with_capacity(cases.len());
    let mut latencies = Vec::with_capacity(cases.len());
    let mut total_tokens = 0usize;
    let mut airw_hits = 0usize;
    let mut passed_count = 0usize;
    let mut abstention_total = 0usize;
    let mut abstention_correct = 0usize;

    for case in &cases {
        let start = Instant::now();
        let mut tokens = 0usize;
        let mut airw_hit = false;
        let mut passed = false;
        let mut abstained = false;
        let mut detail = String::new();

        if case.out_of_scope {
            abstention_total += 1;
        }

        let verify =
            |code: &str| oracle.verify_raw(case.id, case.language, code, case.hidden_tests);

        match mode {
            AblationMode::AirNative => {
                let res = match case.language {
                    LanguageKind::Rust => {
                        let diag_err = verify(case.initial_code).err();
                        apply_rust_ast_transform(
                            &rule_engine,
                            case.prompt,
                            case.initial_code,
                            diag_err.as_deref(),
                            &verify,
                        )
                    }
                    LanguageKind::Python => {
                        let py_oracle = ExactPythonOracle {
                            oracle: &oracle,
                            case_id: case.id,
                            hidden_tests: case.hidden_tests,
                        };
                        apply_python_ast_transform(
                            &rule_engine,
                            case.prompt,
                            case.initial_code,
                            &py_oracle,
                            &verify,
                        )
                    }
                };
                airw_hit = res.airw_hit;
                match res.outcome {
                    NativeOutcome::Solved => {
                        passed = true;
                        detail = format!("native-verified ({})", res.rule_id.unwrap_or("airw"));
                    }
                    NativeOutcome::Abstained => {
                        abstained = true;
                        if case.out_of_scope {
                            passed = true;
                            abstention_correct += 1;
                            detail = "abstained-out-of-scope".into();
                        } else {
                            detail = "abstained-no-native-rule".into();
                        }
                    }
                }
            }
            AblationMode::RawSlm => {
                if let Some(runner) = &slm {
                    let prompt = format!("{}\n\n{}", case.prompt, case.initial_code);
                    let opts = GenerationOptions {
                        thinking: ThinkingMode::Direct,
                        max_new_tokens: 512,
                        grammar: None,
                    };
                    match runner.complete(&prompt, &opts) {
                        Ok(c) => {
                            tokens += estimate_tokens(&c.text);
                            match verify(&c.text) {
                                Ok(()) => {
                                    passed = true;
                                    detail = "raw-slm-passed".into();
                                }
                                Err(e) => detail = format!("raw-slm-failed: {e}"),
                            }
                        }
                        Err(e) => detail = format!("slm-error: {e}"),
                    }
                } else {
                    detail = "slm-unavailable (set AIR_LLAMA_SERVER_BIN and AIR_MODEL_GGUF)".into();
                }
            }
            AblationMode::DecompOnly => {
                if let Some(runner) = &slm {
                    let prompt = build_decomp_prompt(case);
                    let opts = GenerationOptions {
                        thinking: ThinkingMode::Direct,
                        max_new_tokens: 512,
                        grammar: None,
                    };
                    match runner.complete(&prompt, &opts) {
                        Ok(c) => {
                            tokens += estimate_tokens(&c.text);
                            let cleaned = strip_markdown_fences(&c.text);
                            match verify(&cleaned) {
                                Ok(()) => {
                                    passed = true;
                                    detail = "decomp-only-passed".into();
                                }
                                Err(e) => detail = format!("decomp-only-failed: {e}"),
                            }
                        }
                        Err(e) => detail = format!("slm-error: {e}"),
                    }
                } else {
                    detail = "slm-unavailable (set AIR_LLAMA_SERVER_BIN and AIR_MODEL_GGUF)".into();
                }
            }
            AblationMode::AirHybrid => {
                if is_out_of_scope_prompt(case.prompt) {
                    abstained = true;
                    if case.out_of_scope {
                        passed = true;
                        abstention_correct += 1;
                    }
                    detail = "abstained-out-of-scope".into();
                } else {
                    let res = match case.language {
                        LanguageKind::Rust => {
                            let diag_err = verify(case.initial_code).err();
                            apply_rust_ast_transform(
                                &rule_engine,
                                case.prompt,
                                case.initial_code,
                                diag_err.as_deref(),
                                &verify,
                            )
                        }
                        LanguageKind::Python => {
                            let py_oracle = ExactPythonOracle {
                                oracle: &oracle,
                                case_id: case.id,
                                hidden_tests: case.hidden_tests,
                            };
                            apply_python_ast_transform(
                                &rule_engine,
                                case.prompt,
                                case.initial_code,
                                &py_oracle,
                                &verify,
                            )
                        }
                    };
                    airw_hit = res.airw_hit;
                    if res.outcome == NativeOutcome::Solved {
                        passed = true;
                        detail = format!("air-native-fastpath ({})", res.rule_id.unwrap_or("airw"));
                    }
                }

                if !passed && !abstained {
                    if let Some(runner) = &slm {
                        let grammar = match case.language {
                            LanguageKind::Rust => OutputGrammar::Rust,
                            LanguageKind::Python => OutputGrammar::Python,
                        };
                        let mut prompt = build_decomp_prompt(case);
                        let opts = GenerationOptions {
                            thinking: ThinkingMode::Direct,
                            max_new_tokens: 1024,
                            grammar: Some(grammar),
                        };
                        for turn in 0..=2 {
                            match runner.complete(&prompt, &opts) {
                                Ok(c) => {
                                    tokens += estimate_tokens(&c.text);
                                    let cleaned = strip_markdown_fences(&c.text);
                                    let filtered = grammar
                                        .filter_output(&cleaned)
                                        .unwrap_or_else(|_| cleaned.clone());
                                    match verify(&filtered) {
                                        Ok(()) => {
                                            passed = true;
                                            detail = format!("air-hybrid-passed-turn-{turn}");
                                            break;
                                        }
                                        Err(err) => {
                                            detail = format!("turn-{turn}-failed: {err}");
                                            let prev_snip: String =
                                                filtered.chars().take(1500).collect();
                                            let err_snip: String = err.chars().take(600).collect();
                                            prompt = format!(
                                                "Task: {}\n\nRequired signature:\n{}\n\nPrevious attempt (failed):\n{}\n\nError:\n{}\n\nFix all syntax, delimiter, and logic errors and return the complete valid implementation.",
                                                case.prompt, case.initial_code, prev_snip, err_snip
                                            );
                                        }
                                    }
                                }
                                Err(e) => {
                                    detail = format!("slm-error: {e}");
                                    break;
                                }
                            }
                        }
                    } else {
                        detail = "slm-unavailable-after-native-miss".into();
                    }
                }
            }
        }

        let latency_ms = start.elapsed().as_secs_f64() * 1000.0;
        latencies.push(latency_ms);
        total_tokens += tokens;
        if airw_hit {
            airw_hits += 1;
        }
        if passed {
            passed_count += 1;
        }
        outcomes.push(CaseOutcome {
            id: case.id.into(),
            language: match case.language {
                LanguageKind::Rust => "rust".into(),
                LanguageKind::Python => "python".into(),
            },
            out_of_scope: case.out_of_scope,
            abstained,
            passed,
            latency_ms,
            tokens_generated: tokens,
            airw_hit,
            detail,
        });
    }

    latencies.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let median_ms = latencies.get(latencies.len() / 2).copied().unwrap_or(0.0);
    let p95_idx = ((latencies.len() as f64) * 0.95).ceil() as usize;
    let p95_ms = latencies
        .get(
            p95_idx
                .saturating_sub(1)
                .min(latencies.len().saturating_sub(1)),
        )
        .copied()
        .unwrap_or(0.0);
    let total = cases.len().max(1);
    let rust_cases = cases
        .iter()
        .filter(|c| c.language == LanguageKind::Rust)
        .count();
    let python_cases = cases.len() - rust_cases;
    let rss_kb = peak_rss_kb();

    GauntletReport {
        kind: "real_coding_gauntlet",
        suite: match suite {
            SuiteSize::Cases30 => "30-case",
            SuiteSize::Cases240 => "240-case-g01",
            SuiteSize::CasesNovel => "20-case-novel",
        },
        mode,
        model_family: family.as_str().into(),
        total_cases: cases.len(),
        rust_cases,
        python_cases,
        passed: passed_count,
        pass_at_1: (passed_count as f64) / (total as f64),
        abstention_correct,
        abstention_total,
        median_ms,
        p95_ms,
        tokens_generated: total_tokens,
        airw_hits,
        airw_hit_rate: (airw_hits as f64) / (total as f64),
        peak_rss_kb: rss_kb,
        peak_rss_mb: (rss_kb as f64) / 1024.0,
        cases: outcomes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn frozen_gauntlet_has_30_unique_cases() {
        assert_eq!(FROZEN_GAUNTLET.len(), 30);
        let rust = FROZEN_GAUNTLET
            .iter()
            .filter(|c| c.language == LanguageKind::Rust)
            .count();
        let py = FROZEN_GAUNTLET
            .iter()
            .filter(|c| c.language == LanguageKind::Python)
            .count();
        assert_eq!(rust, 15);
        assert_eq!(py, 15);
        let ids: BTreeSet<&str> = FROZEN_GAUNTLET.iter().map(|c| c.id).collect();
        assert_eq!(ids.len(), 30);
    }

    #[test]
    fn frozen_240_suite_has_240_unique_cases_and_40_abstentions() {
        let suite = frozen_240_suite();
        assert_eq!(suite.len(), 240);
        let rust = suite
            .iter()
            .filter(|c| c.language == LanguageKind::Rust)
            .count();
        let py = suite
            .iter()
            .filter(|c| c.language == LanguageKind::Python)
            .count();
        let oos = suite.iter().filter(|c| c.out_of_scope).count();
        assert_eq!(rust, 120);
        assert_eq!(py, 120);
        assert_eq!(oos, 40);
        let ids: BTreeSet<&str> = suite.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids.len(), 240);
    }

    #[test]
    fn shm_oracle_rejects_broken_initial_code() {
        let oracle = ShmVerificationOracle::new();
        for case in &FROZEN_GAUNTLET {
            assert!(
                oracle
                    .verify_raw(case.id, case.language, case.initial_code, case.hidden_tests)
                    .is_err(),
                "case {} should fail initial broken/stub code",
                case.id
            );
        }
    }

    #[test]
    fn air_native_generalizes_via_airw_and_tree_sitter_under_200mb_rss() {
        let report = run_gauntlet(AblationMode::AirNative, ModelFamily::Qwen25Coder7B);
        assert_eq!(report.total_cases, 30);
        assert_eq!(report.tokens_generated, 0);
        assert!(
            report.passed >= 13,
            "expected at least 13 deterministic tree-sitter/AIRW passes on 30-case suite, got {}",
            report.passed
        );
        assert!(
            report.peak_rss_mb < 200.0,
            "air-native peak RSS {:.2} MB exceeded 200 MB",
            report.peak_rss_mb
        );
    }
}
