# Actions, security, governance, release and deployment coverage

This file describes the current air-github extension module in
`src/actions_security.rs`. It records the API actions implemented by this module
and the boundaries that still need a transport or API addition.

## Implemented REST operations

| Domain | Implemented operations | Notes |
| --- | --- | --- |
| Actions | List workflows and runs; dispatch; cancel and rerun a run; list run jobs and artifacts | Job logs and artifact bytes require redirect and binary handling, which the JSON client does not expose. |
| Checks | List check runs and suites; create a check run; create a commit status | Check run details are passed through as JSON to preserve the evolving API schema. |
| Code scanning | List and dismiss alerts | Requires Code Scanning access and enabled analysis. |
| Dependabot | List/update alerts; request dependency graph SBOM | Feature enablement and repo permissions control availability. |
| Secret scanning | List and update alerts | Alert content is sensitive; consumers must avoid leaking it to logs. |
| Security advisories | List repository advisories and public advisories | Draft/private advisory changes are not yet implemented. |
| Governance | List/create repository rulesets; list deploy keys; read repository custom-property values | Branch protection writes, key lifecycle, org rulesets and org-wide custom-property updates remain unimplemented. |
| Releases | List, create and update release metadata | Binary asset upload requires a dedicated upload host and byte-stream transport. |
| Packages | List user or organization packages | Package version operations and package deletion are not implemented. |
| Deployments | List/create deployments and create deployment statuses | Environment lifecycle endpoints and status history controls remain unimplemented. |

All mutations use `GitHubClient::rest`; the shared client must enforce the
read-only policy at the transport layer. GitHub remains authoritative for permission
checks and may return 403/404 when scopes, repository settings, plan, or installation
permissions do not allow an operation. The module does not infer that an empty list
means a feature is disabled.

## Explicit gaps

* GitHub Code Quality has no general stable REST resource corresponding to the
  product feature in the API surface used here. This module does not fabricate a
  code-quality endpoint. Existing check runs, commit statuses and code-scanning
  alerts can be read as separate sources.
* Workflow job logs, artifact downloads and release asset uploads are not JSON
  operations. Add these after the transport supports bounded streaming downloads,
  redirect validation, and binary uploads.
* Environment management, branch-protection writes, full ruleset lifecycle,
  deploy-key lifecycle, package versions, and repository advisory creation/update
  are not implemented in this module.
* Scope discovery and dynamic tool hiding belong in the shared auth/capability
  registry. This module only surfaces GitHub's normal authorization response.

## Scope and safety notes

Use the narrowest token permissions possible. Typical repository operations need
Actions read/write, Checks read/write, and the relevant security feature permission.
Governance mutations commonly require administration permissions. Package endpoints
may need packages access plus organization policy approval. Secret scanning responses
should be redacted before recording or presenting them. The caller should also enforce
repository allowlists; API authorization alone does not enforce an Air-specific trust
policy.
