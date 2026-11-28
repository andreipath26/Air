# Architecture

AIR's research objective is compiled reusable coding behavior without conventional LLM weights at runtime. The consolidated branch implements building blocks, not an end-to-end learned replacement yet.

## Current paths

- Offline acquisition: teacher/curator, AMT experiments, typed knowledge, procedures and candidate archive generation; verified behavior and licensing remain essential.
- AIRW: archive sections, mmap reads, overlay and compaction; coding CLI consumes exact replay and lexical rules.
- Native coding CLI: request + bounded optional context → archive lookup/rule ranking → unverified proposal or abstention.
- Hybrid CLI: native first → optional bounded local llama.cpp fallback → unverified proposal or abstention.
- Library infrastructure: AST index, language adapters, HTN planning, neural primitives, compiler repair, warm Rust verification, invariant scans and adversarial critic.
- Promotion: explicit candidate-bound critic path in distillation; do not infer that every existing writer or CLI uses it.
- GitHub: separate typed policy-constrained integration, not AIR-native intelligence.

The verified library components are not yet all connected into the proposal CLI. See [current state](current-state.md), [CLI](coding-cli.md), [model transcompiler](model-transcompiler.md) and [roadmap](../../ROADMAP.md). The earlier factual/knowledge runtime remains preserved as deferred Track B.

