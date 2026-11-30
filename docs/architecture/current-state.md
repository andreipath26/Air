# Current implementation and deployment status

Branch: `feat/neuro-symbolic-dual-gauntlet` (reconciled Track A integration, 2026-11-30).

## Current implementation baseline — 2026-11-30

Reconciles PRs #62 (`executable_coding`), #63 (`collection_coding`), #64 (`program_ir`), #65 (`track-b` feature isolation), #66–#69 (real `/dev/shm` `air-bench` 30/240/20-novel gauntlets, relaxed multi-line GBNF, `.airw` + `tree-sitter` synthesis rules), and `main`'s `docs/research/air-evidence-index.md` + `pipeline-smoke.yml` triggers.

| Subsystem | Evidence / boundary |
|---|---|
| CLI (`air-cli coding`) | Supports `inspect`, `verify-package` (integrity/checksum check), `native-verified` (zero-LLM proposal + `/dev/shm` `rustc`/`python3` verification + explicit abstention), `learn-procedure`, `compose`, `collect`, `ir-run`, `ir-decompose`, and optional `hybrid` / `ir-resolve`. |
| Executable IR (`air-core`) | `executable_coding` (learned checked `i64` procedures + composition), `collection_coding` (bounded collection pipelines), and `program_ir` (bounded predicates, branches, loops, state machines, partial escalation). |
| AIRW | Versioned archive, memory-mapped reads, dependency and overlay representations, compaction, and distillation primitives; production-scale learned coding package remains experimental. |
| Neural / SLM (`air-slm`) | Packed HDC, ternary routing, SIMD/BITCOS, and optional `llama.cpp` inference with relaxed multi-line Rust/Python GBNF. |
| Language & Verification | 15 parser entries, warm Rust compiler/cache, `/dev/shm` `rustc`/`python3` test harness, invariant heuristics, adversarial probes, and candidate-bound critic promotion API. |
| Benchmarks (`air-bench`) | Real `/dev/shm` `rustc`/`python3` execution (no mocks) across 30-case, 240-case `G01-Code`, and 20-case held-out novel suites. Cloud VM Gemma 4 E2B runs are development measurements only. |
| Acceptance | `G01-Code`, `G02-Code`, and `P22-Code` remain **OPEN**. |

## Deployment blockers

1. Physical **Dell Latitude 7490** (`i7-8650U`, 4C/8T, 16 GB RAM, NVMe, no dGPU) comparison runs with **AIR-only (zero conventional weights)**, pinned **`Qwen2.5-Coder-7B-Instruct` `Q4_K_M`**, and **Qwen 3B control**.
2. **Intel RAPL** whole-system energy per correct task and whole-system peak RAM measurements on the Dell Latitude 7490.
3. Independent human review and contamination audit of the 240+ coding benchmark cases (`research/g01-g02-manifest.json`).
4. Resolving `G01-Code`, `G02-Code`, and `P22-Code` thresholds before any deployment-readiness or weight-replacement claim.
