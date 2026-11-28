# Current implementation and deployment status

Baseline: `a23763c538d005283eb0997fe6d00274cd62007e` (consolidated coding development branch, 2026-11-28). Main is not the consolidation target.

## Current implementation baseline — 2026-11-28

The consolidated coding development branch `feat/neuro-symbolic-dual-gauntlet` contains all 13 integration PRs; source baseline `a23763c538d005283eb0997fe6d00274cd62007e`. No open PRs remained at consolidation. The final validated PR head was `fd235c58afcc1e9aa9841e03e5e2f3d6424b57cc`: [full CI](https://github.com/andreipath26/Air/actions/runs/46194958240), [pipeline smoke](https://github.com/andreipath26/Air/actions/runs/46194958194), [Linux candidates](https://github.com/andreipath26/Air/actions/runs/46194958198) and [branch CI](https://github.com/andreipath26/Air/actions/runs/46194954540) passed. Smoke: 292 workspace tests, zero failures; fuzzy routing 6/6; deterministic Mode A and mock Mode B each 12/12. This is not a real-model or hardware acceptance run. G01-Code, G02-Code and coding P22 remain open.



| Subsystem | Evidence / boundary |
|---|---|
| CLI | Native and optional Hybrid release candidates build; JSON proposal or abstention, no automatic apply/test/learn. |
| AIRW | Archive inspection, compaction, dependency and overlay code; production learned coding package absent. |
| Neural | HDC, ternary, SIMD/BITCOS, ambiguity and GitHub routing primitives; no held-out generalization proof. |
| Language | 15 parser entries and diagnostic adapters; selected conditional enterprise probes and real Rust verification. |
| Planning | HTN and dependency slicing libraries; not universal autonomous planning. |
| Verification | Warm compiler and test harness, invariant heuristics, adversarial Rust probes, candidate-bound critic promotion API. |
| GitHub | Partial typed API coverage and policy; catalog-only domains and live permissions remain distinct. |
| CI | 292 workspace tests, 6/6 routing, 12/12 each deterministic Mode A/B. |
| Acceptance | G01-Code/G02-Code and coding P22 open; factual gates separate/deferred. |

## Deployment blockers

1. Build and license a production learned AIRW capability package; generalize beyond exact replay/lexical rule fixtures.
2. Connect native proposal generation, repository context, bounded repair, independent verification and safe promotion into an end-to-end CLI path.
3. Freeze the independent 240+ coding task workload and hidden evaluator, recover original historical artifacts if comparing historical results, and pin baseline models/toolchains.
4. Run AIR-only (no conventional weights), hybrid and baseline on the mandatory Dell Latitude 7490; measure quality, abstention, cold/warm time, whole-system RAM and energy per correct task.
5. Complete operational hardening, packaging, licensing and independent review. Do not call an experimental artifact deployment-ready.

## Consolidation provenance

PRs #33/#51 (warm verifier), #35/#49/#54 (critic), #38 (entropy), #39 (HTN), #40 (invariants), #42 (compaction), #50 (web/data languages), #53 (GitHub policy), #56 (enterprise languages) and #58 (CLI) are integrated. Historical branch PR ancestry is preserved. The final critic fix removes an invalid file-valued Landlock directory rule and adds a pre-launch rejection regression.
