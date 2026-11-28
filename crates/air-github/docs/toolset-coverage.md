# GitHub toolset coverage matrix

This matrix reports implemented AIR operations, not every operation offered by GitHub REST or GraphQL. Permission checks and plan/feature availability remain server-authoritative. Partial means a stable API surface exists and the listed AIR operations work, while other stable operations remain out of scope. No entry claims complete domain coverage.

| Toolset | Implemented operations | Remaining stable gaps or unavailable endpoint |
| --- | --- | --- |
| repos | Repository lookup/create/fork, branch list/ref create, tree/file reads, repo/code search, GraphQL atomic multi-file commit | Full branch/tag lifecycle, repository settings/transfer, global commit search |
| git | Remote tree inspection; atomic GraphQL createCommitOnBranch | No local git execution; REST blobs/trees/commits/refs fallback and tags remain partial |
| issues | Create/edit/search/get, comments, events/timeline, assign/unassign, add/remove labels, lock/unlock, milestones list/create/edit/delete | Pinning and some issue subresources remain unimplemented |
| labels | List/create/edit/delete; issue label assignment/removal | Label migration and less common repository label operations remain partial |
| projects | User/org listing, get, fields/items, add/delete item, update field value/title | Archive/close and some field/custom workflow operations remain partial |
| pull_requests | Create, inspect, list files, submit reviews, line comments, update branch, merge | Full review-thread lifecycle and all PR field operations remain partial |
| actions | List workflows/runs, dispatch, cancel/rerun, list jobs/artifacts | Job logs, artifact bytes, caches, workflow enable/disable and all run controls remain partial/unimplemented |
| checks | List check runs/suites, create check run, create commit status | Check-suite creation and some filtering/update operations remain incomplete |
| code_security | List/dismiss code scanning alerts | SARIF upload and full alert lifecycle are not covered |
| code_quality | None | No stable general-purpose code-quality findings API is implemented |
| dependabot | List/update Dependabot alerts; request dependency SBOM | Full graph/version and every alert lifecycle control are not covered |
| secret_protection | List/update secret-scanning alerts | Push-protection bypass and all organization protection controls are not covered |
| security_advisories | List repository/public advisories | Advisory create/update/publish/CVE lifecycle is not included in this branch |
| governance | Repo/org ruleset CRUD; branch protection get/update/delete; deploy-key list/get/create/delete; repository custom-property get/set | Organization custom-property lifecycle and some ruleset/policy fields remain partial |
| releases | List/create/update release metadata; asset list/get/delete; upload up to 64 MiB | Larger streaming uploads and every release/asset operation remain unsupported |
| packages | Package listing; user/org package version list/get/delete/restore | Package grants, creation, and all registry-specific operations remain partial |
| deployments | Deployment list/create/status and status history; environment list/get/create-update/delete; environment branch-policy read | Environment secrets and branch-policy writes remain unimplemented |
| discussions | Categories/discussions list, create/reply, mark/unmark answers | Full pagination/moderation lifecycle remains partial |
| gists | CRUD, fork, list, comments | Global gist search has no stable public API |
| notifications | List, mark read, manage subscriptions | All notification filters/thread actions are not covered |
| users | Current/profile lookup and SSH/GPG key inspection | Private key CRUD and other account endpoints remain unimplemented |
| orgs | Organization/team membership reads and team repository queries | Full org/team mutation lifecycle remains partial |
| stargazers | Starred repositories and public activity reads | Full activity feeds remain partial |
| context | Authenticated user and selected repository/user context | GitHub has no universal context endpoint |
| copilot | Optional delegated assign/create/status operations through the configured AIR Copilot bridge | This opt-in bridge endpoint is not a general-purpose GitHub REST API; native delegation still depends on Copilot entitlement |
| copilot_automations | None | No stable public general-purpose automation endpoint |
| copilot_issue_intents | None | Issue intent metadata is not a stable general-purpose API |

## Safety boundaries

- JSON REST/GraphQL operations route through the shared client and honor read-only mode.
- Release asset upload uses only uploads.github.com, disables redirects, rejects CR/LF in name and content type, and caps the in-memory payload at 64 MiB.
- Capability entries distinguish scope availability from implementation coverage. OAuth scope status may be unknown; callers can supply fine-grained permission metadata.
- Unsupported endpoints are documented as gaps rather than represented by invented routes.
