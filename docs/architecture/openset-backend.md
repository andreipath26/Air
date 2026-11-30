# OpenSet local backend (experimental)

AIR can use an operator-managed OpenAI-compatible loopback server as an alternative to its managed llama.cpp runner. This is a protocol adapter, not a validated OpenSet/Qwen runtime or acceleration claim. Use a server that has already loaded the exact intended model and listen only on 127.0.0.1. Obtain the advertised model ID from /v1/models. OpenSet's specialized ternary kernels do not imply acceleration of Qwen2.5-Coder 7B Q4_K_M.

```sh
cargo build --release -p air-cli --features hybrid
target/release/air-cli coding openset-check 8080 YOUR_ADVERTISED_MODEL_ID
target/release/air-cli coding init-empty control.airw rust
target/release/air-cli coding openset control.airw rust "write a function adding two integers" 8080 YOUR_ADVERTISED_MODEL_ID
target/release/air-cli coding openset-chat control.airw rust 8080 YOUR_ADVERTISED_MODEL_ID
```

The empty control archive contains no learned capabilities and always abstains natively. Replace it with a legitimate AIRW package for native-first routing. An archive hit does not connect to the model unless explicitly escalated. Outputs remain unverified proposals. The adapter uses numeric loopback, no environment proxy or redirects, exact advertised/returned model IDs, bounded response and token requests, a conservative prompt byte budget and rejects truncated responses. Grammar checks are local output filters, not server-side constrained decoding. Server ownership, model hash, context configuration, CPU/Vulkan selection, memory enforcement and energy measurements are the operator's responsibility. Do not expose the server remotely.

## Acceptance sequence

Pin runtime revision, executable hash, model GGUF hash and quantization. Test loading and known outputs with standard llama.cpp and OpenSet separately; compare CPU and optional Vulkan, then AIR-native and hybrid on identical held-out tasks. Record cold/warm latency, tokens/s, whole-system RAM/energy, model calls and verified task outcomes on the Latitude 7490. CI loopback fixtures establish protocol behavior only. Repository-aware synthesis, automatic verification and generalized capability learning remain subsequent implementation work.

## Source response normalization
For Rust and Python only, a single complete matching Markdown code wrapper (or unlabelled wrapper) is stripped before local output filtering. Wrong language, surrounding prose, multiple fences, empty output, oversized output, and non-stop completions remain rejected. This is formatting normalization, not behavioral verification.

## Adaptive OpenSet budgets
The external server path uses an operator-side context ceiling of 4096 tokens and respects a smaller advertised meta.n_ctx when present. It conservatively reserves prompt bytes plus chat overhead, then caps generation to remaining context. CLI defaults: 512 simple, 1024 implementation/repair, 3072 complete application; AIR_MAX_TOKENS (1–4096) and AIR_TIMEOUT_SECONDS (1–3600) override. Timeout defaults to twice requested tokens plus 60 seconds, capped at one hour. JSON answers include server-reported token counts and timing when available; null means unreported. The managed CPU runner retains its separate resource profile. Truncation still fails closed; streaming and multi-request continuation are not implemented.
