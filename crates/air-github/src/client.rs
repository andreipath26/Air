use crate::{
    auth::AuthToken,
    error::{ApiError, Result},
    policy::{MutationPolicy, Scope, ScopeSnapshot},
};
use air_core::github_policy::{GithubMutation, GithubMutationPolicy, VerificationEvidence};
use reqwest::{blocking::{Client, Response}, Method};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use std::{io::Read, time::Duration};

const API_ROOT: &str = "https://api.github.com";

#[derive(Clone)]
pub struct GitHubClient {
    http: Client,
    auth: AuthToken,
    scopes: ScopeSnapshot,
    mutation_policy: MutationPolicy,
    github_policy: GithubMutationPolicy,
    verification_evidence: Vec<VerificationEvidence>,
    api_root: String,
}

impl GitHubClient {
    /// Build an authenticated client and discover classic-token scopes from
    /// GitHub's X-OAuth-Scopes response header. Mutations are deny-by-default
    /// until a repository allowlist is configured through the AIR policy.
    pub fn new(token: Option<String>) -> Result<Self> {
        Self::with_policy(token, MutationPolicy::Allow)
    }

    pub fn with_policy(token: Option<String>, mutation_policy: MutationPolicy) -> Result<Self> {
        let auth = AuthToken::resolve(token)?;
        let http = Client::builder()
            .user_agent(concat!("air-github/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(30))
            .build()?;
        let response = http.get(format!("{API_ROOT}/user"))
            .bearer_auth(auth.expose())
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .send()?;
        let scopes = ScopeSnapshot::from_header(response.headers().get("x-oauth-scopes").and_then(|v| v.to_str().ok()));
        Self::check(response)?;
        Ok(Self {
            http, auth, scopes, mutation_policy,
            github_policy: GithubMutationPolicy::default(),
            verification_evidence: Vec::new(),
            api_root: API_ROOT.to_owned(),
        })
    }

    /// Install AIR's deterministic policy and evidence snapshot. An empty
    /// repository allowlist blocks every mutation; commit and merge additionally
    /// require a branch allowlist and all fifteen language verification records.
    pub fn with_github_mutation_policy(
        mut self,
        policy: GithubMutationPolicy,
        evidence: Vec<VerificationEvidence>,
    ) -> Self {
        self.github_policy = policy;
        self.verification_evidence = evidence;
        self
    }

    pub fn scope_snapshot(&self) -> &ScopeSnapshot { &self.scopes }
    pub fn token_source(&self) -> crate::auth::TokenSource { self.auth.source }
    pub fn mutation_policy(&self) -> MutationPolicy { self.mutation_policy }
    pub fn toolset_available(&self, required: Scope) -> bool { self.scopes.available(required) }

    pub fn rest<T: DeserializeOwned>(&self, method: Method, path: &str, body: Option<Value>) -> Result<T> {
        self.rest_inner(method, path, body, None)
    }

    /// Internal escape hatch for domain methods whose target branch is not
    /// carried in the REST URL (currently PR merge). The same transport policy
    /// still runs before any network request.
    pub(crate) fn rest_with_mutation_context<T: DeserializeOwned>(
        &self, method: Method, path: &str, body: Option<Value>,
        operation: GithubMutation, repository: &str, branch: Option<&str>,
    ) -> Result<T> {
        self.rest_inner(method, path, body, Some((operation, repository, branch)))
    }

    fn rest_inner<T: DeserializeOwned>(
        &self, method: Method, path: &str, body: Option<Value>,
        explicit: Option<(GithubMutation, &str, Option<&str>)>,
    ) -> Result<T> {
        validate_path(path)?;
        if is_mutation(&method) {
            if self.mutation_policy == MutationPolicy::ReadOnly { return Err(ApiError::ReadOnly); }
            let inferred;
            let (operation, repository, branch): (GithubMutation, String, Option<String>) = if let Some((operation, repository, branch)) = explicit {
                (operation, repository.to_owned(), branch.map(str::to_owned))
            } else {
                let repository = repository_from_path(path).ok_or_else(|| ApiError::Policy(
                    "mutating REST request must identify an allowlisted repository".into()
                ))?;
                inferred = classify_rest_mutation(path);
                (inferred, repository, branch_from_body(body.as_ref()).map(str::to_owned))
            };
            self.authorize(operation, &repository, branch.as_deref())?;
        }

        let url = format!("{}{path}", self.api_root);
        let mut request = self.http.request(method, url)
            .bearer_auth(self.auth.expose())
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28");
        if let Some(body) = body { request = request.json(&body); }
        let response = Self::check(request.send()?)?;
        let bytes = response.bytes()?;
        if bytes.is_empty() { return Ok(serde_json::from_value(Value::Null)?); }
        Ok(serde_json::from_slice(&bytes)?)
    }

    /// Execute a GraphQL v4 query or mutation. Mutations are gated using the
    /// repository and branch from the createCommitOnBranch input when present.
    pub fn graphql<T: DeserializeOwned>(&self, query: &str, variables: Value) -> Result<T> {
        let mutation = query.trim_start().starts_with("mutation");
        if mutation {
            if self.mutation_policy == MutationPolicy::ReadOnly { return Err(ApiError::ReadOnly); }
            let input = variables.get("input").unwrap_or(&variables);
            let repository = input.pointer("/branch/repositoryNameWithOwner")
                .and_then(Value::as_str).ok_or_else(|| ApiError::Policy(
                    "mutating GraphQL request must identify an allowlisted repository".into()
                ))?;
            let branch = input.pointer("/branch/branchName").and_then(Value::as_str);
            let operation = if query.contains("createCommitOnBranch") {
                GithubMutation::CreateCommit
            } else {
                GithubMutation::Other
            };
            self.authorize(operation, repository, branch)?;
        }
        let response = self.http.post(format!("{}/graphql", self.api_root))
            .bearer_auth(self.auth.expose())
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .json(&json!({"query": query, "variables": variables}))
            .send()?;
        let response = Self::check(response)?;
        let value: Value = response.json()?;
        if let Some(errors) = value.get("errors") { return Err(ApiError::GraphQl(errors.to_string())); }
        serde_json::from_value(value.get("data").cloned().unwrap_or(Value::Null)).map_err(ApiError::Decode)
    }

    /// Download a bounded byte response, used for Actions log archives. The
    /// configured reqwest client follows GitHub's temporary download redirect.
    pub(crate) fn get_bytes_bounded(&self, path: &str, max_bytes: usize) -> Result<Vec<u8>> {
        validate_path(path)?;
        let response = self.http.get(format!("{}{path}", self.api_root))
            .bearer_auth(self.auth.expose())
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .send()?;
        let mut response = Self::check(response)?;
        if response.content_length().is_some_and(|length| length > max_bytes as u64) {
            return Err(ApiError::InvalidInput("download exceeds configured byte limit".into()));
        }
        let mut bytes = Vec::with_capacity(max_bytes.min(64 * 1024));
        response.take(max_bytes as u64 + 1).read_to_end(&mut bytes)
            .map_err(|error| ApiError::InvalidInput(format!("bounded download failed: {error}")))?;
        if bytes.len() > max_bytes {
            return Err(ApiError::InvalidInput("download exceeds configured byte limit".into()));
        }
        Ok(bytes)
    }

    fn authorize(&self, operation: GithubMutation, repository: &str, branch: Option<&str>) -> Result<()> {
        self.github_policy.authorize(operation, repository, branch, &self.verification_evidence)
            .map_err(|error| ApiError::Policy(error.to_string()))
    }

    fn check(response: Response) -> Result<Response> {
        let status = response.status();
        if !status.is_success() {
            let message = response.text().unwrap_or_default();
            return Err(ApiError::Api { status: status.as_u16(), message });
        }
        Ok(response)
    }

    #[cfg(test)]
    pub(crate) fn test_client(api_root: String, policy: GithubMutationPolicy, evidence: Vec<VerificationEvidence>) -> Self {
        Self {
            http: Client::builder().timeout(Duration::from_secs(3)).build().unwrap(),
            auth: AuthToken::resolve(Some("test-token".into())).unwrap(),
            scopes: ScopeSnapshot::default(),
            mutation_policy: MutationPolicy::Allow,
            github_policy: policy,
            verification_evidence: evidence,
            api_root,
        }
    }
}

fn validate_path(path: &str) -> Result<()> {
    if !path.starts_with('/') || path.starts_with("//") || path.contains("://") {
        return Err(ApiError::InvalidPath);
    }
    Ok(())
}

fn repository_from_path(path: &str) -> Option<String> {
    let mut parts = path.trim_start_matches('/').split('/');
    if parts.next()? != "repos" { return None; }
    let owner = parts.next()?.split('?').next()?;
    let repo = parts.next()?.split('?').next()?;
    if owner.is_empty() || repo.is_empty() { return None; }
    Some(format!("{owner}/{repo}"))
}

fn classify_rest_mutation(path: &str) -> GithubMutation {
    let path = path.split('?').next().unwrap_or(path);
    if path.ends_with("/merge") && path.contains("/pulls/") {
        GithubMutation::MergePullRequest
    } else if path.ends_with("/git/commits") {
        GithubMutation::CreateCommit
    } else {
        GithubMutation::Other
    }
}

fn branch_from_body(body: Option<&Value>) -> Option<&str> {
    body.and_then(|value| value.get("branch")).and_then(Value::as_str)
        .or_else(|| body.and_then(|value| value.get("ref")).and_then(Value::as_str))
}

fn is_mutation(method: &Method) -> bool {
    method != Method::GET && method != Method::HEAD && method != Method::OPTIONS
}

#[cfg(test)]
mod tests {
    use super::*;
    use air_core::github_policy::{LandlockEvidence, REQUIRED_LANGUAGES};
    use std::{io::{Read, Write}, net::TcpListener, thread};

    fn policy() -> GithubMutationPolicy {
        let mut policy = GithubMutationPolicy::new(false);
        policy.allow_repository("owner/repo").unwrap();
        policy.allow_branch("owner/repo", "main").unwrap();
        policy
    }
    fn evidence() -> Vec<VerificationEvidence> {
        REQUIRED_LANGUAGES.iter().map(|language| VerificationEvidence {
            language: (*language).into(), passed: true, sandboxed: true,
            scratch_path: "/dev/shm/air-test".into(), landlock: LandlockEvidence::Enforced,
        }).collect()
    }
    fn mock() -> (String, thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let worker = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0u8; 4096];
            let size = stream.read(&mut request).unwrap();
            let text = String::from_utf8_lossy(&request[..size]).to_string();
            stream.write_all(b"HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: 11\r\nconnection: close\r\n\r\n{\"ok\":true}").unwrap();
            text
        });
        (format!("http://{address}"), worker)
    }

    #[test]
    fn mutating_rest_request_uses_repo_allowlist_before_mock_transport() {
        let (root, worker) = mock();
        let client = GitHubClient::test_client(root, policy(), evidence());
        let value: Value = client.rest(Method::POST, "/repos/owner/repo/issues", Some(json!({"title":"x"}))).unwrap();
        assert_eq!(value["ok"], true);
        assert!(worker.join().unwrap().starts_with("POST /repos/owner/repo/issues"));
    }

    #[test]
    fn commit_and_merge_need_all_fifteen_records_and_branch() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let root = format!("http://{}", listener.local_addr().unwrap());
        let client = GitHubClient::test_client(root, policy(), Vec::new());
        let result: Result<Value> = client.rest(Method::PUT, "/repos/owner/repo/pulls/7/merge", Some(json!({})));
        assert!(matches!(result, Err(ApiError::Policy(message)) if message.contains("branch")));
        listener.set_nonblocking(true).unwrap();
        assert!(listener.accept().is_err(), "policy rejection must occur before transport");
    }

    #[test]
    fn readonly_transport_rejects_mutations_before_mock_request() {
        let mut readonly = GithubMutationPolicy::new(true);
        readonly.allow_repository("owner/repo").unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let client = GitHubClient::test_client(format!("http://{}", listener.local_addr().unwrap()), readonly, evidence());
        let result: Result<Value> = client.rest(Method::POST, "/repos/owner/repo/issues", Some(json!({})));
        assert!(matches!(result, Err(ApiError::Policy(message)) if message.contains("read-only")));
        listener.set_nonblocking(true).unwrap();
        assert!(listener.accept().is_err());
    }
}
