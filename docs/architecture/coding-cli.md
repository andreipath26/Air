# Experimental AIR Native and AIR Hybrid CLI

Both binaries are built from one Rust workspace. Native omits the optional air-slm dependency. Hybrid enables it and starts a caller-provided llama.cpp server only when AIR abstains or the task explicitly requests escalation. No model is bundled or downloaded.

```sh
cargo build --release -p air-cli
cargo run -p air-cli -- coding --help
cargo run -p air-cli -- coding inspect /path/to/weights.airw
cargo run -p air-cli -- coding native /path/to/weights.airw rust "your task"
cargo run -p air-cli -- coding native-chat /path/to/weights.airw rust
cargo run -p air-cli --features hybrid -- coding hybrid /path/to/weights.airw rust "your task" /path/to/llama-server /path/to/Qwen2.5-Coder-7B-Instruct-Q4_K_M.gguf 18080
```

An optional context file (4 KiB maximum) is the last argument. Chat consumes one task per line; /exit terminates. Output is JSON with mode, origin, candidate, model_calls and verification. It is proposal-only: no automatic file writes, execution, compilation, or learning. Native supports exact archived examples and deterministic token-rule selection from a coding.rules JSON section (not generalization evidence). Hybrid requires Linux, prlimit, a compatible llama.cpp build and local GGUF. It uses the existing 2048-token context ceiling; startup and inference performance on the Dell remain unmeasured. The binary artifact workflow is experimental, not a public release.

A production AIRW package, semantic synthesis, real sandboxed behavior checks, repository-aware context, verified promotion and hardware acceptance are still required. G01-Code/G02-Code remain open. Do not count archived template replay as successful weight replacement.

## Consolidated baseline
The library now contains warm Rust verification, candidate-bound adversarial proof, invariant scanning, HTN planning and 15 language parser entries. None of these additions changes the proposal-only CLI contract above. The final Linux candidate workflow [46194958198](https://github.com/andreipath26/Air/actions/runs/46194958198) passed. See [current state](current-state.md) for acceptance blockers.
