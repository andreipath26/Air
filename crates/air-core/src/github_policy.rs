//! Deterministic authorization gate for GitHub mutations.
//!
//! Read-only mode is enforced here before a transport request is sent.
//! Mutating repository calls require exact repository/branch allowlist entries.
//! Commit and PR-merge calls additionally require bounded, successful sandbox
//! verification evidence for every Tier-1 language in the configured matrix.

use std::collections::{BTreeMap, BTreeSet};

pub const REQUIRED_LANGUAGES: [&str; 15] = [
    "python",
    "javascript",
    "typescript",
    "sql",
    "html_css",
    "java",
    "csharp",
    "cpp",
    "c",
    "bash",
    "go",
    "rust",
    "php",
    "kotlin",
    "swift",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GithubMutation {
    Other,
    CreateCommit,
    MergePullRequest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LandlockEvidence {
    Enforced,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerificationEvidence {
    pub language: String,
    pub passed: bool,
    pub sandboxed: bool,
    pub scratch_path: String,
    pub landlock: LandlockEvidence,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateError {
    ReadOnly,
    InvalidRepository,
    RepositoryNotAllowlisted,
    BranchRequired,
    BranchNotAllowlisted,
    MissingLanguageEvidence(String),
    FailedLanguageVerification(String),
    VerificationNotSandboxed(String),
    ScratchNotInSharedMemory(String),
    LandlockNotEnforced(String),
}
impl std::fmt::Display for GateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ReadOnly => f.write_str("GitHub mutation blocked by read-only mode"),
            Self::InvalidRepository => f.write_str("repository must be a canonical owner/name"),
            Self::RepositoryNotAllowlisted => f.write_str("repository is not allowlisted"),
            Self::BranchRequired => {
                f.write_str("commit and merge operations require a target branch")
            }
            Self::BranchNotAllowlisted => f.write_str("repository/branch pair is not allowlisted"),
            Self::MissingLanguageEvidence(language) => {
                write!(f, "verification evidence is missing for {language}")
            }
            Self::FailedLanguageVerification(language) => {
                write!(f, "verification failed for {language}")
            }
            Self::VerificationNotSandboxed(language) => {
                write!(f, "verification was not sandboxed for {language}")
            }
            Self::ScratchNotInSharedMemory(language) => write!(
                f,
                "verification scratch path is outside /dev/shm for {language}"
            ),
            Self::LandlockNotEnforced(language) => write!(
                f,
                "required Landlock isolation was not enforced for {language}"
            ),
        }
    }
}
impl std::error::Error for GateError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GithubMutationPolicy {
    readonly: bool,
    allowed_repositories: BTreeSet<String>,
    /// Canonical owner/name:branch keys.
    allowed_branches: BTreeSet<String>,
    require_landlock: bool,
}
impl Default for GithubMutationPolicy {
    fn default() -> Self {
        Self {
            readonly: false,
            allowed_repositories: BTreeSet::new(),
            allowed_branches: BTreeSet::new(),
            require_landlock: true,
        }
    }
}
impl GithubMutationPolicy {
    pub fn new(readonly: bool) -> Self {
        Self {
            readonly,
            ..Self::default()
        }
    }
    pub fn from_args<I, S>(args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut policy = Self::default();
        for arg in args {
            let arg = arg.as_ref();
            if arg == "--github-readonly" {
                policy.readonly = true;
            } else if let Some(value) = arg.strip_prefix("--github-allow-repo=") {
                if canonical_repository(value) {
                    policy
                        .allowed_repositories
                        .insert(value.to_ascii_lowercase());
                }
            } else if let Some(value) = arg.strip_prefix("--github-allow-branch=") {
                if let Some((repository, branch)) = value.split_once(':') {
                    if canonical_repository(repository) && valid_branch(branch) {
                        policy
                            .allowed_branches
                            .insert(format!("{}:{branch}", repository.to_ascii_lowercase()));
                    }
                }
            } else if arg == "--github-landlock-best-effort" {
                policy.require_landlock = false;
            }
        }
        policy
    }
    pub fn is_readonly(&self) -> bool {
        self.readonly
    }
    pub fn allow_repository(&mut self, repository: &str) -> Result<(), GateError> {
        if !canonical_repository(repository) {
            return Err(GateError::InvalidRepository);
        }
        self.allowed_repositories
            .insert(repository.to_ascii_lowercase());
        Ok(())
    }
    pub fn allow_branch(&mut self, repository: &str, branch: &str) -> Result<(), GateError> {
        if !canonical_repository(repository) {
            return Err(GateError::InvalidRepository);
        }
        if !valid_branch(branch) {
            return Err(GateError::BranchRequired);
        }
        self.allowed_branches
            .insert(format!("{}:{branch}", repository.to_ascii_lowercase()));
        Ok(())
    }

    /// Call immediately before every mutating REST or GraphQL operation.
    pub fn authorize(
        &self,
        operation: GithubMutation,
        repository: &str,
        branch: Option<&str>,
        evidence: &[VerificationEvidence],
    ) -> Result<(), GateError> {
        if self.readonly {
            return Err(GateError::ReadOnly);
        }
        if !canonical_repository(repository) {
            return Err(GateError::InvalidRepository);
        }
        if !self
            .allowed_repositories
            .contains(&repository.to_ascii_lowercase())
        {
            return Err(GateError::RepositoryNotAllowlisted);
        }
        if operation == GithubMutation::Other {
            return Ok(());
        }
        if matches!(
            operation,
            GithubMutation::CreateCommit | GithubMutation::MergePullRequest
        ) {
            let branch = branch
                .filter(|value| valid_branch(value))
                .ok_or(GateError::BranchRequired)?;
            let key = format!("{}:{branch}", repository.to_ascii_lowercase());
            if !self.allowed_branches.contains(&key) {
                return Err(GateError::BranchNotAllowlisted);
            }
            self.require_all_language_verification(evidence)?;
        }
        Ok(())
    }

    fn require_all_language_verification(
        &self,
        evidence: &[VerificationEvidence],
    ) -> Result<(), GateError> {
        let mut by_language = BTreeMap::new();
        for item in evidence {
            by_language.insert(item.language.to_ascii_lowercase(), item);
        }
        for language in REQUIRED_LANGUAGES {
            let item = by_language
                .get(language)
                .ok_or_else(|| GateError::MissingLanguageEvidence(language.into()))?;
            if !item.passed {
                return Err(GateError::FailedLanguageVerification(language.into()));
            }
            if !item.sandboxed {
                return Err(GateError::VerificationNotSandboxed(language.into()));
            }
            if !item.scratch_path.starts_with("/dev/shm/") {
                return Err(GateError::ScratchNotInSharedMemory(language.into()));
            }
            if self.require_landlock && item.landlock != LandlockEvidence::Enforced {
                return Err(GateError::LandlockNotEnforced(language.into()));
            }
        }
        Ok(())
    }
}

fn canonical_repository(value: &str) -> bool {
    let mut pieces = value.split('/');
    let Some(owner) = pieces.next() else {
        return false;
    };
    let Some(repo) = pieces.next() else {
        return false;
    };
    pieces.next().is_none() && valid_slug(owner) && valid_slug(repo)
}
fn valid_slug(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 100
        && !value.contains("..")
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.' || b == b'_')
}
fn valid_branch(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 255
        && !value.starts_with('-')
        && !value.ends_with('/')
        && !value.contains("..")
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_./".contains(&b))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn evidence() -> Vec<VerificationEvidence> {
        REQUIRED_LANGUAGES
            .iter()
            .map(|language| VerificationEvidence {
                language: (*language).into(),
                passed: true,
                sandboxed: true,
                scratch_path: format!("/dev/shm/air/{language}"),
                landlock: LandlockEvidence::Enforced,
            })
            .collect()
    }
    #[test]
    fn readonly_flag_blocks_all_mutations() {
        let policy = GithubMutationPolicy::from_args(["--github-readonly"]);
        assert_eq!(
            policy.authorize(GithubMutation::Other, "andreipath26/Air", None, &[]),
            Err(GateError::ReadOnly)
        );
        assert_eq!(
            policy.authorize(
                GithubMutation::CreateCommit,
                "andreipath26/Air",
                Some("main"),
                &evidence()
            ),
            Err(GateError::ReadOnly)
        );
    }
    #[test]
    fn commit_and_merge_require_repo_branch_and_all_fifteen_verifications() {
        let mut policy = GithubMutationPolicy::new(false);
        policy.allow_repository("andreipath26/Air").unwrap();
        policy
            .allow_branch("andreipath26/Air", "feat/work")
            .unwrap();
        assert_eq!(
            policy.authorize(
                GithubMutation::CreateCommit,
                "andreipath26/Air",
                Some("feat/work"),
                &[]
            ),
            Err(GateError::MissingLanguageEvidence("python".into()))
        );
        assert_eq!(
            policy.authorize(
                GithubMutation::CreateCommit,
                "andreipath26/Air",
                Some("main"),
                &evidence()
            ),
            Err(GateError::BranchNotAllowlisted)
        );
        let all = evidence();
        assert_eq!(
            policy.authorize(
                GithubMutation::CreateCommit,
                "andreipath26/Air",
                Some("feat/work"),
                &all
            ),
            Ok(())
        );
        assert_eq!(
            policy.authorize(
                GithubMutation::MergePullRequest,
                "andreipath26/Air",
                Some("feat/work"),
                &all
            ),
            Ok(())
        );
    }
    #[test]
    fn rejects_failed_unsandboxed_and_non_shm_evidence() {
        let policy = GithubMutationPolicy::from_args([
            "--github-allow-repo=andreipath26/Air",
            "--github-allow-branch=andreipath26/Air:main",
        ]);
        let mut items = evidence();
        items[2].passed = false;
        assert_eq!(
            policy.authorize(
                GithubMutation::MergePullRequest,
                "andreipath26/Air",
                Some("main"),
                &items
            ),
            Err(GateError::FailedLanguageVerification("typescript".into()))
        );
        let mut items = evidence();
        items[0].sandboxed = false;
        assert_eq!(
            policy.authorize(
                GithubMutation::MergePullRequest,
                "andreipath26/Air",
                Some("main"),
                &items
            ),
            Err(GateError::VerificationNotSandboxed("python".into()))
        );
        let mut items = evidence();
        items[0].scratch_path = "/tmp/air".into();
        assert_eq!(
            policy.authorize(
                GithubMutation::MergePullRequest,
                "andreipath26/Air",
                Some("main"),
                &items
            ),
            Err(GateError::ScratchNotInSharedMemory("python".into()))
        );
    }
    #[test]
    fn validates_repo_and_branch_allowlist_inputs() {
        let mut policy = GithubMutationPolicy::new(false);
        assert_eq!(
            policy.allow_repository("../Air"),
            Err(GateError::InvalidRepository)
        );
        assert_eq!(
            policy.allow_branch("andreipath26/Air", "bad branch"),
            Err(GateError::BranchRequired)
        );
    }
}
