# Experimental Copilot bridge adapter

This adapter is an experimental opt-in integration with a remote bridge that the
caller operates or explicitly configures. It does not call undocumented GitHub
REST or GraphQL endpoints and it does not imply that GitHub provides these API
operations.

## Safe defaults

- `CopilotBridgeConfig::default()` leaves the feature disabled and has no endpoint.
- Enabling requires an HTTPS endpoint and a nonempty repository allowlist.
- Every operation checks the allowlist before network dispatch.
- The bridge token is separate from the GitHub token. The adapter never reads or
  forwards `GITHUB_TOKEN`, a PAT, or the credential used by `GitHubClient`.
- HTTP redirects are disabled to prevent a configured bridge from forwarding
  bridge credentials to a redirected host.
- Requests have bounded user intent and metadata sizes; response bodies are capped
  at 1 MiB. Caller metadata must be a JSON object.
- The caller must treat the configured bridge as an external processor of issue,
  repository, and task-intent data.

## Bridge protocol implemented by this adapter

The endpoint is a base URL, for example `https://bridge.example/api/`. The bridge
must implement these caller-defined routes:

| Operation | Request | Expected JSON response |
| --- | --- | --- |
| Assign issue work | `POST /v1/copilot/assignments` | `{"job_id":"…","status":"queued"}` |
| Create PR | `POST /v1/copilot/pull-requests` | `{"job_id":"…","status":"queued"}` |
| Job status | `GET /v1/copilot/repos/{owner}/{repo}/jobs/{job_id}` | `{"job_id":"…","status":"running"}` |

The POST bodies include an `operation` name, `repository`, `base_ref` when
provided or required, and `intent` plus `intent_metadata`. Create-PR requests
require an explicit `base_ref`. The route names and payloads are this adapter's
bridge contract, not GitHub API routes. The bridge is responsible for its own
authentication to GitHub and Copilot, permission checks, job lifecycle, and
validation.

## Example configuration

```rust
use air_github::copilot_bridge::{CopilotBridge, CopilotBridgeConfig};

let config = CopilotBridgeConfig::new(
    "https://bridge.example/api/",
    vec!["andreipath26/Air".to_owned()],
)
.enable()
.with_bridge_token(std::env::var("AIR_COPILOT_BRIDGE_TOKEN")?);

let bridge = CopilotBridge::new(config)?;
let job = bridge.assign_copilot_to_issue(
    "andreipath26/Air",
    123,
    Some("feat/base"),
    "Implement the issue with tests",
    serde_json::json!({"intent_id": "task-123"}),
)?;
```

Leaving the default configuration in place makes all three operations fail closed
with `ApiError::Unsupported` before a request is sent. Network behavior can be
tested using an injected `CopilotBridgeTransport` mock without reaching a remote
service.

## Consolidated integration boundary
The coding development branch integrates the typed GitHub policy/routing and CI diagnostics changes from PR #53. The capability catalog distinguishes partial, experimental and catalog-only entries; permission discovery does not imply exhaustive endpoint coverage. See [current implementation status](../../../docs/architecture/current-state.md). No live-service acceptance or exhaustive API coverage is claimed.
