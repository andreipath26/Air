# Actions, security, governance, release and deployment coverage

This file describes the integrated air-github Actions/security extension and its current boundaries.

## Implemented operations

| Domain | Operations | Safety/permission notes |
| --- | --- | --- |
| Actions | List workflows, runs, jobs, artifacts, and caches; dispatch, cancel, rerun, delete cache; download job/run logs and artifacts | Binary downloads have a 64 MiB maximum, a three-hop redirect limit, HTTPS-only allowlisted storage hosts, and no GitHub token on redirected requests. |
| Checks | List/get/update Check Runs; list Check Suites; rerequest a Check Run or Suite; list annotations; create Check Runs; list/create commit statuses | Mutations flow through the shared client and honor read-only mode. |
| Code scanning | List/get alerts and locations; dismiss/reopen alerts; list/get/delete analyses; gzip+base64 upload SARIF; inspect SARIF upload status | SARIF source document cap is 10 MiB. GitHub enforces Advanced Security and code-scanning permissions and server-side SARIF limits. |
| Dependabot | List/update alerts; request dependency graph SBOM | Feature enablement and repository permissions control availability. |
| Secret scanning | List/update alerts; read/update organization pattern configurations for push protection; list/get/review delegated repository bypass requests and dismiss a review response | Secret alert values are sensitive. Pattern configuration requires organization administration access; delegated bypass requires reviewer status and relevant repository/org permissions. |
| Security advisories | List repository and public advisories | Creating/updating private draft advisories remains unimplemented. |
| Governance | List/create repository rulesets; list deploy keys; read repository custom-property values | Branch protection writes, full ruleset lifecycle, deploy-key lifecycle, and org-wide custom-property APIs remain unimplemented. |
| Releases | List, create/update metadata, upload one release asset | Upload goes only to the fixed uploads.github.com endpoint, does not follow redirects, and is capped at 64 MiB. |
| Packages | List packages owned by a user or organization | Package version operations and package deletion remain unimplemented. |
| Deployments | List/create deployments and create deployment statuses | Environment lifecycle endpoints and status history controls remain unimplemented. |

Every JSON operation uses GitHubClient::rest; every binary download/upload uses the dedicated bounded transport. Mutations honor the client's read-only policy. GitHub remains authoritative for token scopes, feature settings, plan, repository permissions, organization policy, and reviewer status; callers should surface 403/404 responses instead of treating them as empty results.

## Explicit gaps

* GitHub Code Quality has no general stable REST resource corresponding to the product feature. This module does not invent an endpoint. Check Runs, commit statuses, and code-scanning alerts remain distinct data sources.
* Log downloads return bounded bytes; ZIP extraction and diagnostic parsing are downstream operations.
* Release uploads support one bounded asset per request. Resume, multipart uploads, and assets above 64 MiB are unsupported.
* Environment management, branch protection mutation, full ruleset/deploy-key lifecycle, package versions, and repository advisory authoring remain unimplemented.
* Push-protection configuration endpoints are organization-level; per-repository pattern configuration is not exposed by the stable endpoint used here.

## Redirect and data handling

The binary client disables automatic redirects. It follows at most three Location responses, requires HTTPS on the final host, rejects userinfo and nonstandard ports, and accepts only GitHub asset hosts or approved GitHub artifact storage domains. It sends the bearer token only to the initial API path. Download reads are capped before returning a buffer; callers should still redact any secrets present in log or alert payloads.

## Consolidated integration boundary
The coding development branch integrates the typed GitHub policy/routing and CI diagnostics changes from PR #53. The capability catalog distinguishes partial, experimental and catalog-only entries; permission discovery does not imply exhaustive endpoint coverage. See [current implementation status](../../../docs/architecture/current-state.md). No live-service acceptance or exhaustive API coverage is claimed.
