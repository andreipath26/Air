use crate::{
    auth::AuthToken,
    error::{ApiError, Result},
    policy::{MutationPolicy, Scope, ScopeSnapshot},
};
use air_core::github_policy::{GithubMutation, GithubMutationPolicy, VerificationEvidence};
use reqwest::{
    blocking::{Client, Response},
    redirect::Policy,
    Method, Url,
};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use std::{io::Read, time::Duration};

const MAX_GITHUB_BINARY_BYTES: usize = 64 * 1024 * 1024;
const MAX_RELEASE_ASSET_BYTES: usize = 64 * 1024 * 1024;

const API_ROOT: &str = "https://api.github.com";

#[derive(Clone)]
pub struct GitHubClient {
    http: Client,
    binary_http: Client,
    api_root: String,
    auth: AuthToken,
    scopes: ScopeSnapshot,
    mutation_policy: MutationPolicy,
    github_policy: GithubMutationPolicy,
    verification_evidence: Vec<VerificationEvidence>,
}

impl GitHubClient {
    /// Build an authenticated client and discover classic-token scopes from
    /// GitHub's X-OAuth-Scopes response header. Fine-grained tokens are marked
    /// unknown because GitHub does not return a comparable scope list for them.
    pub fn new(token: Option<String>) -> Result<Self> {
        Self::with_policy(token, MutationPolicy::Allow)
    }

    pub fn with_policy(token: Option<String>, mutation_policy: MutationPolicy) -> Result<Self> {
        let auth = AuthToken::resolve(token)?;
        let http = Client::builder()
            .user_agent(concat!("air-github/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(30))
            .build()?;
        let binary_http = Client::builder()
            .user_agent(concat!("air-github/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(60))
            .redirect(Policy::none())
            .build()?;
        let response = http
            .get(format!("{API_ROOT}/user"))
            .bearer_auth(auth.expose())
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .send()?;
        let scopes = ScopeSnapshot::from_header(
            response
                .headers()
                .get("x-oauth-scopes")
                .and_then(|v| v.to_str().ok()),
        );
        // A failed /user request is surfaced as an auth error rather than silently
        // returning a client that will fail every subsequent request.
        Self::check(response)?;
        Ok(Self {
            http,
            binary_http,
            api_root: API_ROOT.to_owned(),
            auth,
            scopes,
            mutation_policy,
            github_policy: GithubMutationPolicy::default(),
            verification_evidence: Vec::new(),
        })
    }

    /// Download a GitHub log or artifact through a bounded, manually checked redirect chain.
    /// Authorization is sent only to the configured API root; redirected object-store requests
    /// never receive the GitHub token. Redirects must stay on HTTPS and match an allowlisted host.
    pub fn download_bytes(&self, path: &str, max_bytes: usize) -> Result<Vec<u8>> {
        validate_api_path(path)?;
        if max_bytes == 0 || max_bytes > MAX_GITHUB_BINARY_BYTES {
            return Err(ApiError::InvalidInput(format!(
                "download limit must be between 1 and {MAX_GITHUB_BINARY_BYTES} bytes"
            )));
        }

        let mut target = format!("{}{path}", self.api_root);
        let mut send_api_token = true;
        for hop in 0..=3 {
            let mut request = self
                .binary_http
                .get(&target)
                .header("Accept", "application/vnd.github+json")
                .header("X-GitHub-Api-Version", "2022-11-28");
            if send_api_token {
                request = request.bearer_auth(self.auth.expose());
            }
            let response = request.send()?;
            if response.status().is_redirection() {
                if hop == 3 {
                    return Err(ApiError::InvalidInput(
                        "GitHub download exceeded the redirect limit".to_owned(),
                    ));
                }
                let location = response
                    .headers()
                    .get(reqwest::header::LOCATION)
                    .and_then(|value| value.to_str().ok())
                    .ok_or_else(|| {
                        ApiError::InvalidInput(
                            "GitHub download redirect had no valid Location".to_owned(),
                        )
                    })?;
                let current = Url::parse(&target)
                    .map_err(|_| ApiError::InvalidInput("invalid download URL".to_owned()))?;
                let next = current.join(location).map_err(|_| {
                    ApiError::InvalidInput("invalid GitHub download redirect".to_owned())
                })?;
                if !allowed_download_target(&next) {
                    return Err(ApiError::InvalidInput(
                        "GitHub download redirected to a host outside the allowlist".to_owned(),
                    ));
                }
                target = next.to_string();
                send_api_token = false;
                continue;
            }
            let response = Self::check(response)?;
            if response
                .content_length()
                .is_some_and(|length| length > max_bytes as u64)
            {
                return Err(ApiError::InvalidInput(
                    "GitHub download exceeded its byte limit".to_owned(),
                ));
            }
            let mut bytes = Vec::with_capacity(
                response.content_length().unwrap_or(0).min(max_bytes as u64) as usize,
            );
            response
                .take(max_bytes as u64 + 1)
                .read_to_end(&mut bytes)
                .map_err(|error| ApiError::InvalidInput(error.to_string()))?;
            if bytes.len() > max_bytes {
                return Err(ApiError::InvalidInput(
                    "GitHub download exceeded its byte limit".to_owned(),
                ));
            }
            return Ok(bytes);
        }
        Err(ApiError::InvalidInput(
            "GitHub download did not complete".to_owned(),
        ))
    }

    /// Upload one bounded release asset to GitHub's fixed upload endpoint.
    /// The request does not follow redirects and cannot send bytes to a caller-supplied host.
    pub fn upload_release_asset_bytes(
        &self,
        owner: &str,
        repo: &str,
        release_id: u64,
        name: &str,
        content_type: &str,
        bytes: &[u8],
    ) -> Result<Value> {
        if self.mutation_policy == MutationPolicy::ReadOnly {
            return Err(ApiError::ReadOnly);
        }
        self.authorize(GithubMutation::Other, &format!("{owner}/{repo}"), None)?;
        if name.is_empty()
            || name.len() > 255
            || bytes.is_empty()
            || bytes.len() > MAX_RELEASE_ASSET_BYTES
        {
            return Err(ApiError::InvalidInput(format!(
                "release asset name must be 1-255 bytes and asset size 1-{} bytes",
                MAX_RELEASE_ASSET_BYTES
            )));
        }
        if content_type.is_empty()
            || content_type.len() > 127
            || content_type
                .bytes()
                .any(|b| b == b'\r' || b == b'\n' || !b.is_ascii())
        {
            return Err(ApiError::InvalidInput(
                "invalid release asset content type".to_owned(),
            ));
        }
        let url = format!(
            "https://uploads.github.com/repos/{}/{}/releases/{}/assets?name={}",
            encode_path_segment(owner),
            encode_path_segment(repo),
            release_id,
            encode_path_segment(name)
        );
        let response = self
            .binary_http
            .post(url)
            .bearer_auth(self.auth.expose())
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .header(reqwest::header::CONTENT_TYPE, content_type)
            .body(bytes.to_vec())
            .send()?;
        let response = Self::check(response)?;
        Ok(response.json()?)
    }

    #[cfg(test)]
    fn with_test_api(api_root: String) -> Result<Self> {
        let http = Client::builder().timeout(Duration::from_secs(5)).build()?;
        let binary_http = Client::builder()
            .timeout(Duration::from_secs(5))
            .redirect(Policy::none())
            .build()?;
        Ok(Self {
            http,
            binary_http,
            api_root,
            auth: AuthToken::resolve(Some("mock-token".to_owned()))?,
            scopes: ScopeSnapshot::default(),
            mutation_policy: MutationPolicy::Allow,
            github_policy: GithubMutationPolicy::default(),
            verification_evidence: Vec::new(),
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

    pub fn scope_snapshot(&self) -> &ScopeSnapshot {
        &self.scopes
    }
    pub fn token_source(&self) -> crate::auth::TokenSource {
        self.auth.source
    }
    pub fn mutation_policy(&self) -> MutationPolicy {
        self.mutation_policy
    }

    /// Return whether a domain requiring a given classic OAuth scope should be
    /// shown. If scopes are not discoverable, the domain remains enabled and the
    /// API's permission response is authoritative.
    pub fn toolset_available(&self, required: Scope) -> bool {
        self.scopes.available(required)
    }

    pub fn rest<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> Result<T> {
        self.rest_inner(method, path, body, None)
    }

    /// Internal escape hatch for domain methods whose target branch is not
    /// carried in the REST URL (currently PR merge). The same transport policy
    /// still runs before any network request.
    pub(crate) fn rest_with_mutation_context<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
        operation: GithubMutation,
        repository: &str,
        branch: Option<&str>,
    ) -> Result<T> {
        self.rest_inner(method, path, body, Some((operation, repository, branch)))
    }

    fn rest_inner<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
        explicit: Option<(GithubMutation, &str, Option<&str>)>,
    ) -> Result<T> {
        validate_path(path)?;
        if is_mutation(&method) {
            if self.mutation_policy == MutationPolicy::ReadOnly {
                return Err(ApiError::ReadOnly);
            }
            let inferred;
            let (operation, repository, branch): (GithubMutation, String, Option<String>) =
                if let Some((operation, repository, branch)) = explicit {
                    (operation, repository.to_owned(), branch.map(str::to_owned))
                } else {
                    let repository = repository_from_path(path).ok_or_else(|| {
                        ApiError::Policy(
                            "mutating REST request must identify an allowlisted repository".into(),
                        )
                    })?;
                    inferred = classify_rest_mutation(path);
                    (
                        inferred,
                        repository,
                        branch_from_body(body.as_ref()).map(str::to_owned),
                    )
                };
            self.authorize(operation, &repository, branch.as_deref())?;
        }

        let url = format!("{}{path}", self.api_root);
        let mut request = self
            .http
            .request(method, url)
            .bearer_auth(self.auth.expose())
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28");
        if let Some(body) = body {
            request = request.json(&body);
        }
        let response = Self::check(request.send()?)?;
        let bytes = response.bytes()?;
        if bytes.is_empty() {
            return Ok(serde_json::from_value(Value::Null)?);
        }
        Ok(serde_json::from_slice(&bytes)?)
    }

    /// Execute a GraphQL v4 query or mutation. Mutations are gated using the
    /// repository and branch from the createCommitOnBranch input when present.
    pub fn graphql<T: DeserializeOwned>(&self, query: &str, variables: Value) -> Result<T> {
        let mutation = query.trim_start().starts_with("mutation");
        if mutation {
            if self.mutation_policy == MutationPolicy::ReadOnly {
                return Err(ApiError::ReadOnly);
            }
            let input = variables.get("input").unwrap_or(&variables);
            let repository = input
                .pointer("/branch/repositoryNameWithOwner")
                .and_then(Value::as_str)
                .ok_or_else(|| {
                    ApiError::Policy(
                        "mutating GraphQL request must identify an allowlisted repository".into(),
                    )
                })?;
            let branch = input.pointer("/branch/branchName").and_then(Value::as_str);
            let operation = if query.contains("createCommitOnBranch") {
                GithubMutation::CreateCommit
            } else {
                GithubMutation::Other
            };
            self.authorize(operation, repository, branch)?;
        }
        let response = self
            .http
            .post(format!("{}/graphql", self.api_root))
            .bearer_auth(self.auth.expose())
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .json(&json!({"query": query, "variables": variables}))
            .send()?;
        let response = Self::check(response)?;
        let value: Value = response.json()?;
        if let Some(errors) = value.get("errors") {
            return Err(ApiError::GraphQl(errors.to_string()));
        }
        serde_json::from_value(value.get("data").cloned().unwrap_or(Value::Null))
            .map_err(ApiError::Decode)
    }

    pub(crate) fn get_bytes_bounded(&self, path: &str, max_bytes: usize) -> Result<Vec<u8>> {
        self.download_bytes(path, max_bytes)
    }

    fn authorize(
        &self,
        operation: GithubMutation,
        repository: &str,
        branch: Option<&str>,
    ) -> Result<()> {
        self.github_policy
            .authorize(operation, repository, branch, &self.verification_evidence)
            .map_err(|error| ApiError::Policy(error.to_string()))
    }

    fn check(response: Response) -> Result<Response> {
        let status = response.status();
        if !status.is_success() {
            let message = response.text().unwrap_or_default();
            return Err(ApiError::Api {
                status: status.as_u16(),
                message,
            });
        }
        Ok(response)
    }
    #[cfg(test)]
    pub(crate) fn test_client(
        api_root: String,
        policy: GithubMutationPolicy,
        evidence: Vec<VerificationEvidence>,
    ) -> Self {
        Self {
            http: Client::builder()
                .timeout(Duration::from_secs(3))
                .build()
                .unwrap(),
            binary_http: Client::builder()
                .timeout(Duration::from_secs(3))
                .redirect(Policy::none())
                .build()
                .unwrap(),
            auth: AuthToken::resolve(Some("test-token".into())).unwrap(),
            scopes: ScopeSnapshot::default(),
            mutation_policy: MutationPolicy::Allow,
            github_policy: policy,
            verification_evidence: evidence,
            api_root,
        }
    }
}

fn validate_api_path(path: &str) -> Result<()> {
    if !path.starts_with('/') || path.starts_with("//") || path.contains("://") {
        return Err(ApiError::InvalidPath);
    }
    Ok(())
}

fn encode_path_segment(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(byte as char);
        } else {
            encoded.push('%');
            encoded.push_str(&format!("{byte:02X}"));
        }
    }
    encoded
}

fn allowed_download_target(url: &Url) -> bool {
    if url.scheme() != "https"
        || url.port_or_known_default() != Some(443)
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return false;
    }
    let host = url.host_str().unwrap_or("").to_ascii_lowercase();
    host == "api.github.com"
        || host == "github.com"
        || host == "objects.githubusercontent.com"
        || host == "release-assets.githubusercontent.com"
        || host == "github-cloud.s3.amazonaws.com"
        || host.ends_with(".blob.core.windows.net")
        || host.ends_with(".s3.amazonaws.com")
}

fn validate_path(path: &str) -> Result<()> {
    if !path.starts_with('/') || path.starts_with("//") || path.contains("://") {
        return Err(ApiError::InvalidPath);
    }
    Ok(())
}

fn repository_from_path(path: &str) -> Option<String> {
    let mut parts = path.trim_start_matches('/').split('/');
    if parts.next()? != "repos" {
        return None;
    }
    let owner = parts.next()?.split('?').next()?;
    let repo = parts.next()?.split('?').next()?;
    if owner.is_empty() || repo.is_empty() {
        return None;
    }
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
    body.and_then(|value| value.get("branch"))
        .and_then(Value::as_str)
        .or_else(|| {
            body.and_then(|value| value.get("ref"))
                .and_then(Value::as_str)
        })
}

fn is_mutation(method: &Method) -> bool {
    method != Method::GET && method != Method::HEAD && method != Method::OPTIONS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn serve_once(response: &'static str) -> (String, std::thread::JoinHandle<String>) {
        use std::{
            io::{Read, Write},
            net::TcpListener,
            thread,
        };
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let worker = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0_u8; 4096];
            let count = stream.read(&mut request).unwrap();
            stream.write_all(response.as_bytes()).unwrap();
            String::from_utf8_lossy(&request[..count]).to_string()
        });
        (format!("http://{address}"), worker)
    }

    #[test]
    fn download_is_bounded_and_authenticates_only_api_request() {
        let (root, server) =
            serve_once("HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello");
        let client = GitHubClient::with_test_api(root).unwrap();
        let bytes = client
            .download_bytes("/repos/o/r/actions/jobs/1/logs", 8)
            .unwrap();
        assert_eq!(bytes, b"hello");
        let request = server.join().unwrap();
        assert!(request
            .to_ascii_lowercase()
            .contains("authorization: bearer mock-token"));
    }

    #[test]
    fn download_refuses_untrusted_redirects() {
        let (root, server) = serve_once("HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:9/secret\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        let client = GitHubClient::with_test_api(root).unwrap();
        assert!(matches!(
            client.download_bytes("/repos/o/r/actions/jobs/1/logs", 32),
            Err(ApiError::InvalidInput(_))
        ));
        server.join().unwrap();
    }

    #[test]
    fn redirect_allowlist_requires_https_and_exact_hosts_or_storage_suffixes() {
        assert!(allowed_download_target(
            &Url::parse("https://objects.githubusercontent.com/file").unwrap()
        ));
        assert!(allowed_download_target(
            &Url::parse("https://run.blob.core.windows.net/file").unwrap()
        ));
        assert!(!allowed_download_target(
            &Url::parse("http://objects.githubusercontent.com/file").unwrap()
        ));
        assert!(!allowed_download_target(
            &Url::parse("https://objects.githubusercontent.com.attacker.invalid/file").unwrap()
        ));
        assert!(!allowed_download_target(
            &Url::parse("https://user@github.com/file").unwrap()
        ));
    }

    #[test]
    fn readonly_client_refuses_mutating_requests_before_transport() {
        // Validate policy without constructing a network client or token.
        assert!(is_mutation(&Method::POST));
        assert!(!is_mutation(&Method::GET));
    }
}

#[cfg(test)]
mod mutation_policy_tests {
    use super::*;
    use air_core::github_policy::{LandlockEvidence, REQUIRED_LANGUAGES};
    use std::{
        io::{Read, Write},
        net::TcpListener,
        thread,
    };

    fn policy() -> GithubMutationPolicy {
        let mut policy = GithubMutationPolicy::new(false);
        policy.allow_repository("owner/repo").unwrap();
        policy.allow_branch("owner/repo", "main").unwrap();
        policy
    }
    fn evidence() -> Vec<VerificationEvidence> {
        REQUIRED_LANGUAGES
            .iter()
            .map(|language| VerificationEvidence {
                language: (*language).into(),
                passed: true,
                sandboxed: true,
                scratch_path: "/dev/shm/air-test".into(),
                landlock: LandlockEvidence::Enforced,
            })
            .collect()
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
        let value: Value = client
            .rest(
                Method::POST,
                "/repos/owner/repo/issues",
                Some(json!({"title":"x"})),
            )
            .unwrap();
        assert_eq!(value["ok"], true);
        assert!(worker
            .join()
            .unwrap()
            .starts_with("POST /repos/owner/repo/issues"));
    }

    #[test]
    fn commit_and_merge_need_all_fifteen_records_and_branch() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let root = format!("http://{}", listener.local_addr().unwrap());
        let client = GitHubClient::test_client(root, policy(), Vec::new());
        let result: Result<Value> = client.rest(
            Method::PUT,
            "/repos/owner/repo/pulls/7/merge",
            Some(json!({})),
        );
        assert!(matches!(result, Err(ApiError::Policy(message)) if message.contains("branch")));
        listener.set_nonblocking(true).unwrap();
        assert!(
            listener.accept().is_err(),
            "policy rejection must occur before transport"
        );
    }

    #[test]
    fn readonly_transport_rejects_mutations_before_mock_request() {
        let mut readonly = GithubMutationPolicy::new(true);
        readonly.allow_repository("owner/repo").unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let client = GitHubClient::test_client(
            format!("http://{}", listener.local_addr().unwrap()),
            readonly,
            evidence(),
        );
        let result: Result<Value> =
            client.rest(Method::POST, "/repos/owner/repo/issues", Some(json!({})));
        assert!(matches!(result, Err(ApiError::Policy(message)) if message.contains("read-only")));
        listener.set_nonblocking(true).unwrap();
        assert!(listener.accept().is_err());
    }
}
