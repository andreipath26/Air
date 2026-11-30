# AIR Coding Benchmarks

**Status: Verified on 2-vCPU Linux cloud VM (`llama-server` + `gemma-4-E2B-it-Q4_K_M.gguf` + `/dev/shm` `rustc`/`python3`) and GitHub Actions CI. Dell Latitude 7490 + `Qwen2.5-Coder-7B-Instruct` `Q4_K_M` + RAPL energy measurements remain required for final `G01-Code` / `G02-Code` hardware sign-off.**

This report separates current CI checks and cloud-VM real-model gauntlet runs from historical pre-loss model results.

## Real-model 30-case ablation & 240-case G01-Code gauntlet (2-vCPU cloud VM) — 2026-11-30

Executed in `/dev/shm` with real `rustc --edition 2021` and `python3` compilation/unit-test verification (no mocks) and real `llama.cpp` (`llama-server`) inference using `unsloth/gemma-4-E2B-it-GGUF` (`gemma-4-E2B-it-Q4_K_M.gguf`) on a 2-vCPU Linux cloud VM (NOT Dell Latitude 7490 hardware; no RAPL energy telemetry available).

### 30-case Rust & Python `/dev/shm` gauntlet (`air-bench gauntlet`)

| Mode | Passed | `pass@1` | Median (ms) | p95 (ms) | Tokens generated | `.airw` hit rate | Bench proc peak RSS (MB) | Notes |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| `raw-slm` (`gemma-4-e2b`) | 0/30 | 0.000 | — | — | 2,321 | 0.000 | — | Baseline before GBNF fix; Markdown backtick fence failures |
| `decomp-only` (`gemma-4-e2b`) | 19/30 | 0.633 | 10,438.42 | 35,171.31 | 2,401 | 0.000 | — | HTN decomposition + 2-hop slice, no oracle retries |
| `air-hybrid` (pre-GBNF fix, `gemma-4-e2b`) | 19/30 | 0.633 | 11,939.56 | 124,180.82 | 7,902 | 0.467 | — | Rigid single-line GBNF caused retry token bloat |
| `air-native` (zero-LLM, `.airw` + `tree-sitter` synth) | 15/30 | 0.500 | 181.34 | 329.21 | 0 | 0.500 | 4.03 | Deterministic AST repair + signature-guided synthesis |
| **`air-hybrid` (post-GBNF fix + `.airw` synth, `gemma-4-e2b`)** | **27/30** | **0.900** | **2,549.40** | **121,270.58** | **3,358** | **0.500** | **4.03** | Multi-line GBNF (`crates/air-slm/src/grammar.rs`) + `.airw` synth; 57.5% fewer tokens vs pre-fix; batched (`0..15`, `15..23`, `23..30`) |

### 240-case `G01-Code` `/dev/shm` gauntlet (`air-bench gauntlet-240`)

| Mode | Passed | `pass@1` | Abstention | Median (ms) | p95 (ms) | Tokens generated | `.airw` hit rate | Bench proc peak RSS (MB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `air-native` (zero-LLM) | 230/240 | 0.958 | 40/40 | 287.87 | 352.96 | 0 | 0.792 | 4.16 |

### 20-case held-out novel `/dev/shm` gauntlet (`air-bench gauntlet-novel`, zero `.airw` matches)

10 novel Rust + 10 novel Python algorithmic/synthesis tasks with **zero** matching `.airw` or `tree-sitter` rules, testing out-of-distribution generalization and SLM fallback:

| Mode | Passed | Rust | Python | `pass@1` | Median (ms) | p95 (ms) | Tokens generated | `.airw` hit rate | Bench proc peak RSS (MB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `air-native` (zero-LLM) | 0/20 | 0/10 | 0/10 | 0.000 | 241.00 | 557.58 | 0 | 0.000 | 3.93 |
| `raw-slm` (`gemma-4-e2b`) | 0/20 | 0/10 | 0/10 | 0.000 | 33,898.88 | 35,546.90 | 3,942 | 0.000 | 2.61 |
| `decomp-only` (`gemma-4-e2b`) | 7/20 | 2/10 | 5/10 | 0.350 | 33,911.76 | 35,765.48 | 3,821 | 0.000 | 3.86 |
| **`air-hybrid` (`gemma-4-e2b`)** | **8/20** | **2/10** | **6/10** | **0.400** | **105,611.43** | **136,494.49** | **9,548** | **0.000** | **3.90** |

> [!NOTE]
> These measurements were collected on a 2-vCPU cloud VM with `gemma-4-E2B-it-Q4_K_M.gguf` and measure `air-bench` process peak RSS (the `llama-server` child process holds the ~3.0 GB quantized model weights separately). Acceptance gates `G01-Code`, `G02-Code`, and coding `P22` still require physical Dell Latitude 7490 hardware runs with `Qwen2.5-Coder-7B-Instruct` (`Q4_K_M`) and RAPL energy measurements.

## Consolidated validation — 2026-11-28 (latest)

The consolidated coding development branch `feat/neuro-symbolic-dual-gauntlet` contains all 13 integration PRs; source baseline `a23763c538d005283eb0997fe6d00274cd62007e`. No open PRs remained at consolidation. The final validated PR head was `fd235c58afcc1e9aa9841e03e5e2f3d6424b57cc`: [full CI](https://github.com/andreipath26/Air/actions/runs/46194958240), [pipeline smoke](https://github.com/andreipath26/Air/actions/runs/46194958194), [Linux candidates](https://github.com/andreipath26/Air/actions/runs/46194958198) and [branch CI](https://github.com/andreipath26/Air/actions/runs/46194954540) passed. Smoke: 292 workspace tests, zero failures; fuzzy routing 6/6; deterministic Mode A and mock Mode B each 12/12. This is not a real-model or hardware acceptance run. G01-Code, G02-Code and coding P22 remain open.

See [current implementation and deployment boundaries](docs/architecture/current-state.md).


Core tests: 159 passed. Workspace count: 292 passed, 0 failed across 13 libtest summaries. The smoke gate now counts standalone libtest summaries only; intentionally failing nested harnesses remain tested. The final run covers real sandboxed Rust compilation and adversarial tests, but its coding pipeline Mode B uses a deterministic mock. No frozen held-out workload or real-model Dell measurement was executed. The earlier measurements below remain historical development evidence, not current performance claims.

## Earlier engine-upgrade validation — 2026-11-28

This fresh GitHub Actions session tested the merged AVX2/BITCOS, grammar/speculative decoding, compiler-repair, and AIRW distillation/AST-index changes on source commit `0ab2ad9fdd1a3da8646348108c38de84577e79f4`.

- Full CI: [run 46131736305](https://github.com/andreipath26/Air/actions/runs/46131736305) — all six CI jobs passed.
- Workspace and pipeline benchmark: [Rust Coding Pipeline Smoke run 46131736271](https://github.com/andreipath26/Air/actions/runs/46131736271) — **150 passed, 0 failed** across 11 libtest summaries; fuzzy routing **6/6**.
- The Mode B step also ran the focused `air-core` compiler-repair tests and `air-slm` repair-adapter tests successfully.
- Raw logs, per-case tables, resource measurements, and summaries: [artifact rust-pipeline-smoke-46131736271](https://github.com/andreipath26/Air/actions/runs/46131736271/artifacts/15258451615).

| Mode | Cases passed | Failed | Mean case latency (ms) | CI smoke elapsed (ms) | Peak process RSS (MB) |
|---|---:|---:|---:|---:|---:|
| A: neuro-symbolic pipeline smoke | 12/12 | 0 | 2.094 | 60.0 | 196.70 |
| B: dual + diagnostic repair + DeterministicMock SLM | 12/12 | 0 | 2.070 | 60.0 | 196.79 |

Mode B was **0.024 ms (1.1%) faster per case** than Mode A in this run. The measured RSS differed by 0.09 MB (Mode B higher). This small difference is a GitHub-runner smoke result, not evidence of a stable performance gain. These are GitHub-hosted runner smoke measurements. The SLM backend was deterministic mock output; no live llama.cpp model inference or Dell Latitude 7490 measurement was performed.

Merged engine PRs into `feat/neuro-symbolic-dual-gauntlet`:

| PR | Merge commit |
|---|---|
| [#30 Grammar-constrained and n-gram speculative SLM decoding](https://github.com/andreipath26/Air/pull/30) | `9f74903bb9ac1a9a3a59edcf877bee752cf48ec1` |
| [#28 Online distillation and AST symbol indexing](https://github.com/andreipath26/Air/pull/28) | `3bb1edd9f01f9a3c1ab2fe50f5d14728faaaa099` |
| [#31 AVX2 HDC and BITCOS sparse ternary packing](https://github.com/andreipath26/Air/pull/31) | `f00496abe9c5bb5c5c5fb5c0262d45c5c1b6fb00` |
| [#29 Compiler-in-the-loop diagnostic repair](https://github.com/andreipath26/Air/pull/29) | `4e49c604dc5d1656257890d377614b814dca90ac` |

## Local SLM capability boundary — Qwen family

The local `air-slm` adapter now identifies caller-provided local GGUFs as Gemma 4 E2B, SmolLM3 3B, or Qwen2.5-Coder 7B. For the Dell CPU-first profile, Qwen requests are clamped to a **2,048-token hard context ceiling**, with generation budget reduced to fit. This records a model-family/configuration path only: no Qwen, Gemma, or SmolLM weights were downloaded or run.

- The Qwen integration's [CI workflow run #252](https://github.com/andreipath26/Air/actions/runs/46097252808) and [Rust Coding Pipeline Smoke run #7](https://github.com/andreipath26/Air/actions/runs/46097252832) both passed on PR head `28666737b13a080fcf6233e908e787914d559e5e`.
- These checks verify the code path, context-clamp assertions, and deterministic test pipeline only. They do not validate model loading/inference, model output quality, or Dell runtime performance.

## Earlier CI verification — 2026-11-28

- CI workflow [run #243](https://github.com/andreipath26/Air/actions/runs/46096786108) completed successfully for head `77c185253b21d37cfadd9f70e88be9e95f5c42c5` (PR merge-ref checkout `da486ae1865e7a31223faf1cdbb518b5d4c74710`). The run summary reports **116 passed, 0 failed**; fuzzy routing passed **6/6**.
- This validates the tested PR merge ref and its included workspace checks; it does not establish a 12-case hidden-gauntlet score or a combined `>=82/92` acceptance threshold for other branch states.

## Pipeline smoke — 2026-11-28

- Workflow [Rust Coding Pipeline Smoke run #3](https://github.com/andreipath26/Air/actions/runs/46096786107) completed successfully on head `77c185253b21d37cfadd9f70e88be9e95f5c42c5` (PR merge-ref checkout `da486ae1865e7a31223faf1cdbb518b5d4c74710`).
- The 12 entries are fixed static smoke snippets. They exercise the pipeline path and Rust metadata compilation; they are not the missing original 12-case benchmark or its hidden evaluators. Mode B uses `DeterministicMock` (**no model inference**).

| Mode | Smoke cases passed | Failed | Mean case time (ms) | CI command wall time (ms) | Peak process RSS (MB) |
|---|---:|---:|---:|---:|---:|
| A: neuro-symbolic pipeline smoke | 12/12 | 0 | 2.443 | 80 | 196.67 |
| B: dual pipeline with `DeterministicMock` (no model) | 12/12 | 0 | 2.451 | 70 | 196.73 |

These timing and RSS values come from a GitHub-hosted Actions runner. They are not Dell Latitude 7490 measurements, do not measure real inference, and provide no TTFT or tokens/second. They do not establish coding quality against Qwen, Gemma, or SmolLM.

## Earlier GitHub Actions session — 2026-11-28

- Workflow: [Rust Dual Gauntlet Benchmark run 13](https://github.com/andreipath26/Air/actions/runs/46096546657), successful on `feat/neuro-symbolic-dual-gauntlet` at `89102418c3ea42d8a91bb2f44426b2d9e38ed3aa`.
- Workspace tests: **110 passed, 0 failed** across 11 libtest summaries; fuzzy routing: **6/6 passed**.
- The same 12 Rust challenges passed through AIR core verification and `rustc --emit=metadata` in both modes. Cases: ownership, borrowing, lifetime, trait, generic, display, async, concurrency, result, option, macro, iterator.
- Mode B uses explicit `deep`/`!` triggers, `DeterministicMock`, and `GeneratedOutputVerifier`; it does not measure real model inference.
- [Actions artifact rust-dual-gauntlet-46096546657](https://api.github.com/repos/andreipath26/Air/actions/artifacts/15243790532) contains raw logs, per-case tables, resource files, and the job summary. The job log was fetched from GitHub Actions API job `140829080436`.

| Mode | Cases passed | Cases failed | Mean case latency (ms) | Wall latency (ms) | Peak Rust test-process RSS (MB) | Peak cargo-invocation RSS (MB) |
|---|---:|---:|---:|---:|---:|---:|
| A: neuro-symbolic only | 12/12 | 0 | 2.748 | 90.0 | 4.00 | 196.75 |
| B: dual + mock SLM escalation | 12/12 | 0 | 2.713 | 90.0 | 4.00 | 196.72 |

RSS boundaries: per-case values read `VmHWM` for the Rust test process and round up to MB. Cargo-invocation values are `/usr/bin/time` maximum RSS (`%M`) converted from KiB to MiB. These are GitHub-hosted runner measurements and do not establish Tier 0 hardware performance or native-model memory use.

## Pre-loss asset audit snapshot

The following inventory records the earlier pre-loss audit, before the current `air-slm` crate and gauntlet implementation were added. It describes missing historical benchmark inputs, not the current workspace state. Checked `main` and `feat/neuro-symbolic-dual-gauntlet` at that earlier point; the original frozen archive and evaluator assets were not present:

- `weights/core.airw` and the original frozen benchmark archive
- `air-neural` and `air-slm` implementations (now added separately; they do not recreate the old frozen benchmark inputs)
- `benchmarks/g01-code-gauntlet/` case packages and runner
- the reported 52 frozen input files, 12 hidden evaluator files, and per-arm raw benchmark outputs

At that time the workspace manifest listed only `crates/air-core`, `crates/air-cli`, and `crates/air-bench`. Searches for the historical `.airw` and gauntlet paths returned no indexed files; direct reads returned 404. The current runtime-generated fixture suite is new work and does not restore those original artifacts.

Because the input packages, hidden graders, executable runner, archive, and Gemma GGUF are missing, this task cannot truthfully report fresh Mode A/Mode B pass rates, TTFT, tokens/second, peak RSS, or model wake counts. Reconstructing new fixtures would create a new benchmark, not recover or rerun the frozen benchmark, so none were fabricated.

## Historical results recovered from ROADMAP.md

These are **unverified historical reports transcribed from the attached conversation**, not results reproduced from files in the current repository. They are not acceptance evidence and were not run on the Dell Latitude 7490.

| Reported run | AIR-only | Qwen 7B Q4_K_M | Qwen 3B Q4_K_M | Evidence boundary |
|---|---:|---:|---:|---|
| 8-case mechanical Rust smoke set | 8/8; 0.062 s median/case | 7/8; 16.45 s | 6/8; 8.65 s | Synthetic supported repairs; no hidden tests or held-out repos; shared AMD EPYC host; inconsistent RSS boundaries; no energy. |
| First 12-case gauntlet, unified-diff interface | 3/12; 0.13 s; 0.27 GiB | 3/12; 33.99 s; 5.22 GiB | 3/12; 9.74 s; 4.46 GiB | All AIR passes were Tier 4 abstentions. Qwen patch-format failures confounded the coding comparison. Shared AMD EPYC, not Dell; energy unavailable. |
| Later 12-case run after Search/Replace and Tier 1 rules | 6/12; 0.152 s; 282.8 MiB | 4/12; 5.14 GiB | 3/12; 4.52 GiB | AIR repaired E0382, E0502, E0277 and abstained on all three traps. Same-author development set; AMD EPYC; no energy. |
| Neuro-symbolic `.airw` v2 report | 6/12; 183.9 ms; 279.4 MiB | Not rerun | Not rerun | Reported archive 41,096 bytes, 16 nodes/15 edges, 15 HDC prototypes, 60,024 ternary parameters; HDC+router 18,014 μs. Archive and tests are absent from checked branches. |

The 12 cases were reported as: E0382 ownership; E0502 borrow conflict; E0277 trait bound; multi-file `Option`→`Result` migration; iterator refactor; shared validation trait; borrowed lifetime; RefCell/state invariant; MutexGuard/thread boundary; missing private dependency; contradictory specification; undocumented unsafe FFI. In the later Tier 1 run, cases 01–03 passed and cases 10–12 were correctly abstained; cases 04–09 were not solved.

Reported integrity identifiers (not re-verified because the corresponding files are missing):

- Frozen input manifest: `c8fb7bb2dcb6c48832cd47ab9193432093e7bdceb0ab4b12d69a2e6febacc445`
- Hidden evaluator manifest: `a574c94eaa94023a0e6dcffc31a8c45a10c82c80dc6345fd41240d99e79c7128`
- `weights/core.airw` v2: `09697b685d1bcb61c8d64d6419bd02a4d5b4679dca19b4dc85d51c16294f377b`

## Remaining work for reproducing historical model benchmarks

1. Restore the exact frozen benchmark source, hidden evaluator files, and original manifests if the goal is to compare directly with the pre-loss reports.
2. Provide pinned Gemma 4 E2B and/or SmolLM3 3B GGUF files plus the llama.cpp runtime for native Mode B. The CI mock intentionally downloads no model.
3. Run the real-model paths on the Latitude 7490 and capture task outcomes, TTFT, generation throughput, process-tree RSS, cold/warm timings, and SLM invocation counts.

The new CI comparison above is valid for deterministic routing, verification, compilation, and fixture-path behavior. It is not comparable to the historical real-model runs.
