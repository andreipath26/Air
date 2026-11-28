# GitHub collaboration and social API module

The additive `collab` module provides typed REST helpers and GraphQL helpers on top
of `GitHubClient`. It deliberately uses the shared authenticated transport so
token handling, scope filtering, API version headers, and mutation policy stay
centralized.

## Current operation coverage

| Domain | Implemented operations |
| --- | --- |
| Discussions | List categories; list one page of discussions with optional category and cursor; create discussion; reply; mark or unmark an answer |
| Gists | Create multi-file public or secret gist; read/list; edit/delete; fork; list/create/edit/delete comments |
| Notifications | List notification threads; mark one or all read; inspect/set/delete a thread subscription |
| Users | Read authenticated or public profile; inspect SSH and GPG public-key metadata |
| Organizations and teams | Read organization; list current user's organizations and membership; list teams, members, and team repositories |
| Stars and activity | List a user's starred repositories; list repository stargazers; read public user events |

Each list call returns at most one API page; callers should request subsequent pages
using the returned GraphQL cursor or REST page number. REST page sizes are clamped to
1–100.

## Scope and access requirements

GitHub enforces permissions per endpoint. This module does not treat a successful
token lookup as proof of authorization. Expected fine-grained token permissions
include:

- Discussions: repository Discussions read or write permission; GraphQL access
  follows the repository permission.
- Gists: Gists read or write permission.
- Notifications: Notifications read or write permission.
- Authenticated profile and public-key metadata: user profile or public-key read
  permissions as applicable.
- Organization and team data: organization members/team read permissions; private
  membership information may require an organization-approved token.
- Private repository stars, stargazers, and team repositories: repository access.

Classic OAuth/PAT scope names and fine-grained permissions differ. The shared auth
and scope layer should hide or disable operations when it can positively determine
that a token lacks required access; GitHub remains authoritative when permission
cannot be inferred.

## Explicitly unavailable

- GitHub does not provide a supported complete Gist search endpoint in REST or
  GraphQL. Code search is not a substitute for enumerating/searching all gists.
- These methods are not implemented as GitHub REST/GraphQL calls. The separate
  `copilot_bridge` module provides explicitly experimental
  `assign_copilot_to_issue`, `create_pull_request_with_copilot`, and
  `get_copilot_job_status` helpers only through a caller-configured remote bridge,
  disabled by default, HTTPS-only, and restricted to an explicit repository
  allowlist. That bridge protocol is not a GitHub API; see
  `docs/copilot-bridge.md` for its contract and limits.
- SSH/GPG endpoints return public-key records. They do not expose private key
  material.

## Safety notes

The module percent-encodes user-controlled REST path components and leaves GraphQL
values in the variables object. Write operations are passed through the shared
client, where read-only policy must reject mutations before network dispatch.

## Consolidated integration boundary
The coding development branch integrates the typed GitHub policy/routing and CI diagnostics changes from PR #53. The capability catalog distinguishes partial, experimental and catalog-only entries; permission discovery does not imply exhaustive endpoint coverage. See [current implementation status](../../../docs/architecture/current-state.md). No live-service acceptance or exhaustive API coverage is claimed.
