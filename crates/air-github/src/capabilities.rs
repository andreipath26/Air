//! Explicit inventory of the official GitHub MCP toolsets referenced by AIR.
//! Registry entries separate endpoint coverage from permission discovery: an
//! enabled permission does not claim every endpoint in that domain is implemented.

use crate::policy::{MutationPolicy, ScopeSnapshot};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Coverage {
    Partial,
    CatalogOnly,
    Experimental,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CapabilityState {
    Enabled,
    Disabled,
    Unknown,
}

#[derive(Clone, Copy, Debug)]
pub struct CapabilityDescriptor {
    pub name: &'static str,
    /// Any one of these classic OAuth scopes can grant some access in this domain.
    pub classic_scopes_any_of: &'static [&'static str],
    /// Fine-grained repository or organization permissions, represented as
    /// `permission:access` (for example `contents:read`).
    pub fine_grained_permissions_any_of: &'static [&'static str],
    pub coverage: Coverage,
    pub note: &'static str,
    /// False means GitHub exposes no stable, generally available API for this
    /// capability in the current registry; availability is therefore Unknown.
    pub stable_api: bool,
}

#[derive(Clone, Debug)]
pub struct CapabilityView {
    pub name: &'static str,
    pub state: CapabilityState,
    pub mutation_enabled: bool,
    pub coverage: Coverage,
    pub note: &'static str,
}

pub const OFFICIAL_TOOLSETS: &[CapabilityDescriptor] = &[
    CapabilityDescriptor { name:"repos", classic_scopes_any_of:&["repo","public_repo"], fine_grained_permissions_any_of:&["metadata:read","contents:read"], coverage:Coverage::Partial, note:"Repository metadata, file/tree inspection, and selected writes.", stable_api:true },
    CapabilityDescriptor { name:"git", classic_scopes_any_of:&["repo","public_repo"], fine_grained_permissions_any_of:&["contents:read","contents:write"], coverage:Coverage::Partial, note:"Remote Git database operations only; no local git execution.", stable_api:true },
    CapabilityDescriptor { name:"issues", classic_scopes_any_of:&["repo","public_repo"], fine_grained_permissions_any_of:&["issues:read","issues:write"], coverage:Coverage::Partial, note:"Core issue CRUD and comments; some issue subresources remain unimplemented.", stable_api:true },
    CapabilityDescriptor { name:"labels", classic_scopes_any_of:&["repo","public_repo"], fine_grained_permissions_any_of:&["issues:read","issues:write"], coverage:Coverage::Partial, note:"Repository label CRUD.", stable_api:true },
    CapabilityDescriptor { name:"projects", classic_scopes_any_of:&["project"], fine_grained_permissions_any_of:&["organization_projects:read","organization_projects:write","repository_projects:read","repository_projects:write"], coverage:Coverage::Partial, note:"Selected Projects v2 reads and title updates; owner and field operations are incomplete.", stable_api:true },
    CapabilityDescriptor { name:"pull_requests", classic_scopes_any_of:&["repo","public_repo"], fine_grained_permissions_any_of:&["pull_requests:read","pull_requests:write"], coverage:Coverage::Partial, note:"PR creation, inspect, review, comments, update branch, and merge helpers.", stable_api:true },
    CapabilityDescriptor { name:"actions", classic_scopes_any_of:&["repo","workflow"], fine_grained_permissions_any_of:&["actions:read","actions:write"], coverage:Coverage::Partial, note:"Workflow and run operations are partial; check the module inventory before relying on a specific operation.", stable_api:true },
    CapabilityDescriptor { name:"checks", classic_scopes_any_of:&["repo"], fine_grained_permissions_any_of:&["checks:read","checks:write"], coverage:Coverage::CatalogOnly, note:"Check Runs, Check Suites, and commit statuses are not fully implemented in this crate.", stable_api:true },
    CapabilityDescriptor { name:"code_security", classic_scopes_any_of:&["security_events","repo"], fine_grained_permissions_any_of:&["code_scanning_alerts:read","code_scanning_alerts:write"], coverage:Coverage::Partial, note:"SARIF/code-scanning coverage is partial and permission dependent.", stable_api:true },
    CapabilityDescriptor { name:"code_quality", classic_scopes_any_of:&["repo"], fine_grained_permissions_any_of:&["code_scanning_alerts:read"], coverage:Coverage::CatalogOnly, note:"No stable general-purpose code-quality findings API is implemented.", stable_api:false },
    CapabilityDescriptor { name:"dependabot", classic_scopes_any_of:&["security_events","repo"], fine_grained_permissions_any_of:&["dependabot_alerts:read","dependabot_alerts:write"], coverage:Coverage::Partial, note:"Dependabot alert and dependency-graph coverage is partial.", stable_api:true },
    CapabilityDescriptor { name:"secret_protection", classic_scopes_any_of:&["security_events","repo"], fine_grained_permissions_any_of:&["secret_scanning_alerts:read","secret_scanning_alerts:write"], coverage:Coverage::CatalogOnly, note:"Secret scanning/push-protection coverage is not complete; provider access may require organization policy.", stable_api:true },
    CapabilityDescriptor { name:"security_advisories", classic_scopes_any_of:&["security_events","repo"], fine_grained_permissions_any_of:&["security_events:read","security_events:write"], coverage:Coverage::CatalogOnly, note:"Repository/global advisory endpoints are permission gated and not fully implemented.", stable_api:true },
    CapabilityDescriptor { name:"governance", classic_scopes_any_of:&["repo","admin:org"], fine_grained_permissions_any_of:&["administration:read","administration:write"], coverage:Coverage::CatalogOnly, note:"Rulesets, branch protection, deploy keys, and properties require elevated repository/org permissions.", stable_api:true },
    CapabilityDescriptor { name:"releases", classic_scopes_any_of:&["repo","public_repo"], fine_grained_permissions_any_of:&["contents:read","contents:write"], coverage:Coverage::CatalogOnly, note:"Release and asset lifecycle is not fully implemented.", stable_api:true },
    CapabilityDescriptor { name:"packages", classic_scopes_any_of:&["read:packages","write:packages","delete:packages"], fine_grained_permissions_any_of:&["packages:read","packages:write"], coverage:Coverage::CatalogOnly, note:"Package metadata and package access remain incomplete.", stable_api:true },
    CapabilityDescriptor { name:"deployments", classic_scopes_any_of:&["repo","public_repo"], fine_grained_permissions_any_of:&["deployments:read","deployments:write","environments:read"], coverage:Coverage::CatalogOnly, note:"Deployment/environment status lifecycle is not fully implemented.", stable_api:true },
    CapabilityDescriptor { name:"discussions", classic_scopes_any_of:&["write:discussion"], fine_grained_permissions_any_of:&["discussions:read","discussions:write"], coverage:Coverage::Partial, note:"GraphQL discussion reads/writes are partial and repository feature dependent.", stable_api:true },
    CapabilityDescriptor { name:"gists", classic_scopes_any_of:&["gist"], fine_grained_permissions_any_of:&["gists:read","gists:write"], coverage:Coverage::Partial, note:"Gist CRUD and comments are partial; global gist search is not a stable public API.", stable_api:true },
    CapabilityDescriptor { name:"notifications", classic_scopes_any_of:&["notifications"], fine_grained_permissions_any_of:&["notifications:read"], coverage:Coverage::Partial, note:"Notification inbox and thread triage are partial.", stable_api:true },
    CapabilityDescriptor { name:"users", classic_scopes_any_of:&["read:user","user"], fine_grained_permissions_any_of:&["profile:read"], coverage:Coverage::Partial, note:"Authenticated profile and selected user metadata; private key APIs require narrower grants.", stable_api:true },
    CapabilityDescriptor { name:"orgs", classic_scopes_any_of:&["read:org","admin:org"], fine_grained_permissions_any_of:&["members:read","members:write"], coverage:Coverage::Partial, note:"Organization/team membership reads are partial and organization policy gated.", stable_api:true },
    CapabilityDescriptor { name:"stargazers", classic_scopes_any_of:&["repo","public_repo"], fine_grained_permissions_any_of:&["starring:read"], coverage:Coverage::Partial, note:"Stargazer and activity reads are partial.", stable_api:true },
    CapabilityDescriptor { name:"context", classic_scopes_any_of:&["read:user","user","repo"], fine_grained_permissions_any_of:&["metadata:read","profile:read"], coverage:Coverage::Partial, note:"Authenticated user context and repository context only.", stable_api:true },
    CapabilityDescriptor { name:"copilot", classic_scopes_any_of:&[], fine_grained_permissions_any_of:&[], coverage:Coverage::Experimental, note:"Copilot delegation availability depends on organization/enterprise entitlement and evolving endpoints; cannot be determined from OAuth scopes.", stable_api:false },
    CapabilityDescriptor { name:"copilot_automations", classic_scopes_any_of:&[], fine_grained_permissions_any_of:&[], coverage:Coverage::Experimental, note:"No stable public general-purpose automation endpoint; entitlement and endpoint availability are unknown.", stable_api:false },
    CapabilityDescriptor { name:"copilot_issue_intents", classic_scopes_any_of:&[], fine_grained_permissions_any_of:&[], coverage:Coverage::Experimental, note:"Issue-intent metadata is not a stable general-purpose GitHub API; availability is unknown.", stable_api:false },
];

pub fn capability_catalog() -> &'static [CapabilityDescriptor] {
    OFFICIAL_TOOLSETS
}

/// Evaluate available toolsets against scopes and optional fine-grained permissions.
/// Missing data yields Unknown. Read-only mode keeps read visibility but disables
/// every mutating tool path at the transport layer.
pub fn evaluate_capabilities(
    scopes: &ScopeSnapshot,
    fine_grained_permissions: Option<&BTreeSet<String>>,
    mutation_policy: MutationPolicy,
) -> Vec<CapabilityView> {
    OFFICIAL_TOOLSETS
        .iter()
        .map(|descriptor| {
            let scope_state = permission_state(descriptor, scopes, fine_grained_permissions);
            let state = if !descriptor.stable_api && descriptor.coverage == Coverage::Experimental {
                CapabilityState::Unknown
            } else {
                scope_state
            };
            CapabilityView {
                name: descriptor.name,
                state,
                mutation_enabled: mutation_policy == MutationPolicy::Allow
                    && descriptor.coverage != Coverage::CatalogOnly
                    && descriptor.stable_api,
                coverage: descriptor.coverage,
                note: descriptor.note,
            }
        })
        .collect()
}

fn permission_state(
    descriptor: &CapabilityDescriptor,
    scopes: &ScopeSnapshot,
    fine_grained_permissions: Option<&BTreeSet<String>>,
) -> CapabilityState {
    if descriptor.classic_scopes_any_of.is_empty()
        && descriptor.fine_grained_permissions_any_of.is_empty()
    {
        return CapabilityState::Unknown;
    }
    if let Some(permissions) = fine_grained_permissions {
        if descriptor
            .fine_grained_permissions_any_of
            .iter()
            .any(|required| permissions.contains(*required))
        {
            return CapabilityState::Enabled;
        }
        if scopes.is_known()
            && descriptor
                .classic_scopes_any_of
                .iter()
                .any(|required| scopes.granted_names().any(|granted| granted == *required))
        {
            return CapabilityState::Enabled;
        }
        return CapabilityState::Disabled;
    }
    if scopes.is_known() {
        return if descriptor
            .classic_scopes_any_of
            .iter()
            .any(|required| scopes.granted_names().any(|granted| granted == *required))
        {
            CapabilityState::Enabled
        } else {
            CapabilityState::Disabled
        };
    }
    CapabilityState::Unknown
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view<'a>(views: &'a [CapabilityView], name: &str) -> &'a CapabilityView {
        views.iter().find(|entry| entry.name == name).unwrap()
    }

    #[test]
    fn catalog_covers_every_requested_toolset_and_no_claims_of_full_coverage() {
        let names: BTreeSet<_> = OFFICIAL_TOOLSETS.iter().map(|entry| entry.name).collect();
        assert_eq!(names.len(), 27);
        for name in [
            "repos",
            "git",
            "issues",
            "labels",
            "projects",
            "pull_requests",
            "actions",
            "checks",
            "code_security",
            "code_quality",
            "dependabot",
            "secret_protection",
            "security_advisories",
            "governance",
            "releases",
            "packages",
            "deployments",
            "discussions",
            "gists",
            "notifications",
            "users",
            "orgs",
            "stargazers",
            "context",
            "copilot",
            "copilot_automations",
            "copilot_issue_intents",
        ] {
            assert!(names.contains(name), "missing toolset {name}");
        }
        assert!(OFFICIAL_TOOLSETS
            .iter()
            .all(|entry| entry.coverage != Coverage::CatalogOnly || !entry.note.is_empty()));
    }

    #[test]
    fn classic_scope_filter_enables_granted_and_disables_missing_toolsets() {
        let scopes = ScopeSnapshot::from_header(Some("repo, read:user"));
        let views = evaluate_capabilities(&scopes, None, MutationPolicy::Allow);
        assert_eq!(view(&views, "issues").state, CapabilityState::Enabled);
        assert_eq!(view(&views, "users").state, CapabilityState::Enabled);
        assert_eq!(view(&views, "gists").state, CapabilityState::Disabled);
        assert_eq!(view(&views, "copilot").state, CapabilityState::Unknown);
    }

    #[test]
    fn fine_grained_permissions_filter_toolsets_and_readonly_blocks_mutations() {
        let scopes = ScopeSnapshot::default();
        let permissions = ["actions:read".to_string()].into_iter().collect();
        let views = evaluate_capabilities(&scopes, Some(&permissions), MutationPolicy::ReadOnly);
        assert_eq!(view(&views, "actions").state, CapabilityState::Enabled);
        assert!(!view(&views, "actions").mutation_enabled);
        assert_eq!(view(&views, "issues").state, CapabilityState::Disabled);
    }

    #[test]
    fn missing_scope_metadata_is_unknown_not_enabled_or_disabled() {
        let views = evaluate_capabilities(&ScopeSnapshot::default(), None, MutationPolicy::Allow);
        assert_eq!(view(&views, "repos").state, CapabilityState::Unknown);
        assert_eq!(
            view(&views, "copilot_issue_intents").state,
            CapabilityState::Unknown
        );
    }
}
