//! Deterministic HDC routing prototypes for GitHub actions and Tier-1 languages.
//!
//! This is a compact retrieval/router primitive, not a trained semantic model.
//! Candidate selection first uses explicit lexical aliases, then uses the
//! existing 10,000-bit hypervector similarity as a deterministic tie-breaker.

use crate::hdc::{HyperVector, HYPERVECTOR_BITS};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GithubDomain {
    RepoCode,
    PullRequestReview,
    CiLogs,
    SecurityAlerts,
    IssuesProjects,
    ReleasesGists,
}

impl GithubDomain {
    pub const ALL: [Self; 6] = [
        Self::RepoCode,
        Self::PullRequestReview,
        Self::CiLogs,
        Self::SecurityAlerts,
        Self::IssuesProjects,
        Self::ReleasesGists,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::RepoCode => "repo_code",
            Self::PullRequestReview => "pull_request_review",
            Self::CiLogs => "ci_logs",
            Self::SecurityAlerts => "security_alerts",
            Self::IssuesProjects => "issues_projects",
            Self::ReleasesGists => "releases_gists",
        }
    }

    fn prototype(self) -> &'static str {
        match self {
            Self::RepoCode => "repository repo code branch commit search files",
            Self::PullRequestReview => "pull request review diff comment merge",
            Self::CiLogs => "actions workflow ci check logs jobs artifacts",
            Self::SecurityAlerts => "security code scanning dependabot secrets vulnerabilities",
            Self::IssuesProjects => "issue label discussion project board",
            Self::ReleasesGists => "release package deployment gist",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    Python,
    JavaScript,
    TypeScript,
    Sql,
    HtmlCss,
    Java,
    CSharp,
    Cpp,
    C,
    Bash,
    Go,
    Rust,
    Php,
    Kotlin,
    Swift,
}

impl Language {
    pub const ALL: [Self; 15] = [
        Self::Python,
        Self::JavaScript,
        Self::TypeScript,
        Self::Sql,
        Self::HtmlCss,
        Self::Java,
        Self::CSharp,
        Self::Cpp,
        Self::C,
        Self::Bash,
        Self::Go,
        Self::Rust,
        Self::Php,
        Self::Kotlin,
        Self::Swift,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Python => "python",
            Self::JavaScript => "javascript",
            Self::TypeScript => "typescript",
            Self::Sql => "sql",
            Self::HtmlCss => "html_css",
            Self::Java => "java",
            Self::CSharp => "csharp",
            Self::Cpp => "cpp",
            Self::C => "c",
            Self::Bash => "bash",
            Self::Go => "go",
            Self::Rust => "rust",
            Self::Php => "php",
            Self::Kotlin => "kotlin",
            Self::Swift => "swift",
        }
    }

    fn prototype(self) -> &'static str {
        match self {
            Self::Python => "python py ruff pytest",
            Self::JavaScript => "javascript js eslint biome",
            Self::TypeScript => "typescript ts tsc",
            Self::Sql => "sql database query schema",
            Self::HtmlCss => "html css markup stylesheet",
            Self::Java => "java javac gradle",
            Self::CSharp => "csharp c sharp dotnet",
            Self::Cpp => "cpp c++ cxx clang++",
            Self::C => "c gcc clang",
            Self::Bash => "bash shell sh shellcheck",
            Self::Go => "go golang vet",
            Self::Rust => "rust rustc cargo",
            Self::Php => "php composer",
            Self::Kotlin => "kotlin kotlinc",
            Self::Swift => "swift swiftc",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteCandidate<T> {
    pub target: T,
    /// Hamming similarity in basis points, 0 through 10,000.
    pub hdc_similarity: u16,
    /// Count of matched explicit aliases; the router does not infer semantics.
    pub lexical_matches: u8,
}

fn tokens(input: &str) -> Vec<String> {
    input
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '+' || c == '#'))
        .filter(|s| !s.is_empty())
        .map(str::to_ascii_lowercase)
        .collect()
}

fn lexical_matches(input: &[String], prototype: &str) -> u8 {
    let choices = tokens(prototype);
    input
        .iter()
        .filter(|token| choices.iter().any(|choice| choice == *token))
        .count()
        .min(u8::MAX as usize) as u8
}

fn score<T: Copy>(input: &str, prototype: &str, target: T) -> RouteCandidate<T> {
    let input_tokens = tokens(input);
    let matched = lexical_matches(&input_tokens, prototype);
    let prompt = HyperVector::encode_text(input);
    let target_vector = HyperVector::encode_text(prototype);
    RouteCandidate {
        target,
        hdc_similarity: prompt.similarity_basis_points(&target_vector),
        lexical_matches: matched,
    }
}

/// Return the best explicit domain match; unrelated text returns None.
pub fn route_github_domain(prompt: &str) -> Option<RouteCandidate<GithubDomain>> {
    let mut best: Option<RouteCandidate<GithubDomain>> = None;
    for target in GithubDomain::ALL {
        let candidate = score(prompt, target.prototype(), target);
        if candidate.lexical_matches == 0 {
            continue;
        }
        if best.map_or(true, |current| {
            candidate.lexical_matches > current.lexical_matches
                || (candidate.lexical_matches == current.lexical_matches
                    && candidate.hdc_similarity > current.hdc_similarity)
        }) {
            best = Some(candidate);
        }
    }
    best
}

/// Return up to limit explicit language matches, sorted by aliases then HDC score.
pub fn route_languages(prompt: &str, limit: usize) -> Vec<RouteCandidate<Language>> {
    let mut candidates: Vec<_> = Language::ALL
        .into_iter()
        .map(|target| score(prompt, target.prototype(), target))
        .filter(|candidate| candidate.lexical_matches > 0)
        .collect();
    candidates.sort_by(|a, b| {
        b.lexical_matches
            .cmp(&a.lexical_matches)
            .then_with(|| b.hdc_similarity.cmp(&a.hdc_similarity))
            .then_with(|| a.target.name().cmp(b.target.name()))
    });
    candidates.truncate(limit);
    candidates
}

/// Report the fixed logical HDC dimension used by this router.
pub const fn routing_dimension() -> usize {
    HYPERVECTOR_BITS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_six_github_domains_and_all_fifteen_language_prototypes() {
        assert_eq!(GithubDomain::ALL.len(), 6);
        assert_eq!(Language::ALL.len(), 15);
        assert_eq!(routing_dimension(), 10_000);
    }

    #[test]
    fn routes_explicit_domain_and_language_aliases() {
        assert_eq!(
            route_github_domain("inspect workflow action logs")
                .unwrap()
                .target,
            GithubDomain::CiLogs
        );
        assert_eq!(
            route_github_domain("open a dependabot security alert")
                .unwrap()
                .target,
            GithubDomain::SecurityAlerts
        );
        assert_eq!(
            route_languages("fix this typescript tsc error", 3)[0].target,
            Language::TypeScript
        );
        assert_eq!(
            route_languages("swiftc reports error in Swift", 2)[0].target,
            Language::Swift
        );
        assert!(route_github_domain("what is the weather").is_none());
    }

    #[test]
    fn routing_is_stable_and_bounded() {
        let a = route_languages("rust cargo and python pytest", 1);
        let b = route_languages("rust cargo and python pytest", 1);
        assert_eq!(a, b);
        assert_eq!(a.len(), 1);
    }
}
