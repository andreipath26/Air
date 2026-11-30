use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MutationPolicy {
    Allow,
    ReadOnly,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Scope {
    Repo,
    ReadOrg,
    Workflow,
    SecurityEvents,
    Notifications,
    Gist,
    Project,
    Discussions,
}

impl Scope {
    pub const fn classic_name(self) -> &'static str {
        match self {
            Self::Repo => "repo",
            Self::ReadOrg => "read:org",
            Self::Workflow => "workflow",
            Self::SecurityEvents => "security_events",
            Self::Notifications => "notifications",
            Self::Gist => "gist",
            Self::Project => "project",
            Self::Discussions => "write:discussion",
        }
    }
}

/// Scope information exposed by classic OAuth/PAT headers. Fine-grained PATs
/// commonly omit X-OAuth-Scopes; in that case availability is Unknown rather
/// than incorrectly treating every permission as denied.
#[derive(Clone, Debug, Default)]
pub struct ScopeSnapshot {
    known: bool,
    granted: BTreeSet<String>,
}

impl ScopeSnapshot {
    pub fn from_header(value: Option<&str>) -> Self {
        let Some(value) = value else {
            return Self::default();
        };
        let granted = value
            .split(',')
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .map(str::to_owned)
            .collect();
        Self {
            known: true,
            granted,
        }
    }

    pub fn is_known(&self) -> bool {
        self.known
    }
    pub fn allows(&self, scope: Scope) -> Option<bool> {
        if !self.known {
            return None;
        }
        Some(
            self.granted.contains(scope.classic_name())
                || self.granted.contains("admin:org") && scope == Scope::ReadOrg,
        )
    }
    pub fn available(&self, scope: Scope) -> bool {
        self.allows(scope) != Some(false)
    }
    pub fn granted_names(&self) -> impl Iterator<Item = &str> {
        self.granted.iter().map(String::as_str)
    }
}
