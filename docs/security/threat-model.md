# Threat model and implemented safeguards

Untrusted inputs include documents, model outputs, archives, source code, diagnostics, remote API responses and generated tests. Treat these as data, not instructions.

## Implemented on the consolidated development branch

- Linux sandbox uses Landlock, seccomp, resource limits, bounded captured output and wall deadlines. The critic requires all three enforcement reports. Compiler-only subprocess permissions are separate from generated executable restrictions.
- Read-only Landlock rules must be directories; invalid file rules are rejected before launch. Scratch writes are restricted to the configured workspace where Landlock is enforced.
- Warm Rust verifier and adversarial tests exercise compiler diagnostics, test success/failure and boundary probes. Candidate-bound proof is available through explicit critic promotion; invariant scanning is heuristic.
- GitHub typed mutation policies, permission inventory, bounded binary transfers and redirect allowlists; external service permissions remain authoritative.
- Optional local model process is bounded and loopback-only by design; generated outputs remain proposals.

## Limits and outstanding work

Not a formal security proof or production audit. Landlock availability is kernel-dependent; callers must require enforcement for untrusted execution. Compiler/test fixtures do not prove arbitrary-code safety. CLI proposal generation does not automatically execute or promote outputs. Environment inheritance, process-tree lifecycle, isolation of toolchains and archives, authorization coverage and rollback require continued review. Verify provenance, licenses and hashes before importing artifacts; never grant broad remote permissions or execute unverified generated code outside the sandbox.

See [invariant gate](../architecture/formal-invariant-gate.md) and [current state](../architecture/current-state.md).
