//! Experimental adapter for a caller-configured remote Copilot bridge.
//!
//! This module never calls an undocumented GitHub Copilot endpoint and never
//! forwards the GitHub client's token. It speaks the opt-in bridge protocol
//! described in docs/copilot-bridge.md. The feature is disabled by default.

use crate::error::{ApiError, Result};
use reqwest::{blocking::{Client, Response}, redirect::Policy, Url};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fmt,
    sync::{Arc, Mutex},
    time::Duration,
};

const MAX_RESPONSE_BYTES: usize = 1_048_576;
const MAX_ERROR_BYTES: usize = 4096;
const MAX_INTENT_BYTES: usize = 8192;

#[derive(Clone)]
pub struct CopilotBridgeConfig {
    /// Base URL of a bridge explicitly operated/configured by the caller.
    pub endpoint: Option<String>,
    /// Explicit opt-in. Defaults to false.
    pub enabled: bool,
    /// Exact owner/repo allowlist. Required when enabled.
    pub allowed_repositories: Vec<String>,
    /// Optional credential for the configured bridge only, never the GitHub API.
    bridge_token: Option<String>,
}

impl fmt::Debug for CopilotBridgeConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CopilotBridgeConfig")
            .field("endpoint", &self.endpoint)
            .field("enabled", &self.enabled)
            .field("allowed_repositories", &self.allowed_repositories)
            .field("bridge_token", &self.bridge_token.as_ref().map(|_| "[REDACTED]"))
            .finish()
    }
}

impl Default for CopilotBridgeConfig {
    fn default() -> Self {
        Self {
            endpoint: None,
            enabled: false,
            allowed_repositories: Vec::new(),
            bridge_token: None,
        }
    }
}

impl CopilotBridgeConfig {
    pub fn new(endpoint: impl Into<String>, allowed_repositories: Vec<String>) -> Self {
        Self {
            endpoint: Some(endpoint.into()),
            enabled: false,
            allowed_repositories,
            bridge_token: None,
        }
    }

    pub fn enable(mut self) -> Self {
        self.enabled = true;
        self
    }

    pub fn with_bridge_token(mut self, token: impl Into<String>) -> Self {
        self.bridge_token = Some(token.into());
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub struct CopilotJobStatus {
    pub job_id: String,
    pub status: String,
    #[serde(default)]
    pub pull_request_url: Option<String>,
    #[serde(default)]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
struct AssignIssueRequest<'a> {
    operation: &'static str,
    repository: &'a str,
    issue_number: u64,
    base_ref: Option<&'a str>,
    intent: &'a str,
    intent_metadata: &'a Value,
}

#[derive(Debug, Clone, Serialize)]
struct CreatePullRequestRequest<'a> {
    operation: &'static str,
    repository: &'a str,
    base_ref: &'a str,
    title: &'a str,
    body: &'a str,
    intent: &'a str,
    intent_metadata: &'a Value,
}

/// Narrow transport surface for deterministic tests and custom bridge clients.
/// Implementations receive only the explicitly configured bridge URL and its
/// separate bridge credential, never the GitHub API token.
pub trait CopilotBridgeTransport: Send + Sync {
    fn post_json(&self, url: &str, bearer_token: Option<&str>, body: Value) -> Result<Value>;
    fn get_json(&self, url: &str, bearer_token: Option<&str>) -> Result<Value>;
}

struct HttpTransport {
    client: Client,
}

impl HttpTransport {
    fn new() -> Result<Self> {
        let client = Client::builder()
            .user_agent(concat!("air-github-copilot-bridge/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(20))
            .redirect(Policy::none())
            .build()?;
        Ok(Self { client })
    }

    fn decode(response: Response) -> Result<Value> {
        let status = response.status();
        if response.content_length().is_some_and(|length| length > MAX_RESPONSE_BYTES as u64) {
            return Err(ApiError::InvalidInput("Copilot bridge response exceeds 1 MiB".into()));
        }
        let bytes = response.bytes()?;
        if bytes.len() > MAX_RESPONSE_BYTES {
            return Err(ApiError::InvalidInput("Copilot bridge response exceeds 1 MiB".into()));
        }
        if !status.is_success() {
            let body = String::from_utf8_lossy(&bytes);
            let message: String = body.chars().take(MAX_ERROR_BYTES).collect();
            return Err(ApiError::Api {
                status: status.as_u16(),
                message,
            });
        }
        if bytes.is_empty() {
            return Ok(Value::Null);
        }
        Ok(serde_json::from_slice(&bytes)?)
    }
}

impl CopilotBridgeTransport for HttpTransport {
    fn post_json(&self, url: &str, bearer_token: Option<&str>, body: Value) -> Result<Value> {
        let mut request = self.client.post(url).header("Accept", "application/json").json(&body);
        if let Some(token) = bearer_token.filter(|t| !t.is_empty()) {
            request = request.bearer_auth(token);
        }
        Self::decode(request.send()?)
    }

    fn get_json(&self, url: &str, bearer_token: Option<&str>) -> Result<Value> {
        let mut request = self.client.get(url).header("Accept", "application/json");
        if let Some(token) = bearer_token.filter(|t| !t.is_empty()) {
            request = request.bearer_auth(token);
        }
        Self::decode(request.send()?)
    }
}

pub struct CopilotBridge {
    config: CopilotBridgeConfig,
    transport: Arc<dyn CopilotBridgeTransport>,
}

impl CopilotBridge {
    /// Create a bridge client. The default configuration is disabled and has
    /// no endpoint. Enabling requires HTTPS and a nonempty repository allowlist.
    pub fn new(config: CopilotBridgeConfig) -> Result<Self> {
        Self::with_transport(config, Arc::new(HttpTransport::new()?))
    }

    /// Construct with an injected transport, primarily for tests.
    pub fn with_transport(
        config: CopilotBridgeConfig,
        transport: Arc<dyn CopilotBridgeTransport>,
    ) -> Result<Self> {
        if config.enabled {
            if config.allowed_repositories.is_empty() {
                return Err(ApiError::InvalidInput(
                    "enabled Copilot bridge requires an explicit repository allowlist".into(),
                ));
            }
            validate_endpoint(config.endpoint.as_deref().ok_or_else(|| {
                ApiError::InvalidInput("enabled Copilot bridge requires an endpoint".into())
            })?)?;
        }
        Ok(Self { config, transport })
    }

    pub fn is_enabled(&self) -> bool {
        self.config.enabled
    }

    /// Ask the configured bridge to assign work for an issue.
    ///
    /// This calls the caller-operated bridge protocol, not a GitHub endpoint.
    pub fn assign_copilot_to_issue(
        &self,
        repository: &str,
        issue_number: u64,
        base_ref: Option<&str>,
        intent: &str,
        intent_metadata: Value,
    ) -> Result<CopilotJobStatus> {
        self.ensure_enabled(repository)?;
        if issue_number == 0 {
            return Err(ApiError::InvalidInput("issue number must be positive".into()));
        }
        validate_intent(intent, &intent_metadata)?;
        if let Some(base) = base_ref {
            validate_base_ref(base)?;
        }
        let request = AssignIssueRequest {
            operation: "assign_copilot_to_issue",
            repository,
            issue_number,
            base_ref,
            intent,
            intent_metadata: &intent_metadata,
        };
        let body = serde_json::to_value(request)?;
        self.post("v1/copilot/assignments", body)
    }

    /// Ask the configured bridge to create a PR using its Copilot integration.
    /// The base branch and intent metadata are explicit inputs to the bridge.
    pub fn create_pull_request_with_copilot(
        &self,
        repository: &str,
        base_ref: &str,
        title: &str,
        body: &str,
        intent: &str,
        intent_metadata: Value,
    ) -> Result<CopilotJobStatus> {
        self.ensure_enabled(repository)?;
        validate_base_ref(base_ref)?;
        if title.trim().is_empty() || title.len() > 512 {
            return Err(ApiError::InvalidInput("PR title must contain 1–512 bytes".into()));
        }
        if body.len() > 65_536 {
            return Err(ApiError::InvalidInput("PR body exceeds 64 KiB".into()));
        }
        validate_intent(intent, &intent_metadata)?;
        let request = CreatePullRequestRequest {
            operation: "create_pull_request_with_copilot",
            repository,
            base_ref,
            title,
            body,
            intent,
            intent_metadata: &intent_metadata,
        };
        self.post("v1/copilot/pull-requests", serde_json::to_value(request)?)
    }

    /// Get a job's current state from the configured bridge.
    pub fn get_copilot_job_status(&self, repository: &str, job_id: &str) -> Result<CopilotJobStatus> {
        self.ensure_enabled(repository)?;
        if job_id.trim().is_empty() || job_id.len() > 256 {
            return Err(ApiError::InvalidInput("job id must contain 1–256 bytes".into()));
        }
        let (owner, repo) = repository.split_once('/').expect("repository validated by ensure_enabled");
        let route = format!(
            "v1/copilot/repos/{}/{}/jobs/{}",
            path_segment(owner),
            path_segment(repo),
            path_segment(job_id)
        );
        let url = self.bridge_url(&route)?;
        let value = self
            .transport
            .get_json(&url, self.config.bridge_token.as_deref())?;
        Ok(serde_json::from_value(value)?)
    }

    fn post(&self, route: &str, body: Value) -> Result<CopilotJobStatus> {
        let url = self.bridge_url(route)?;
        let value = self
            .transport
            .post_json(&url, self.config.bridge_token.as_deref(), body)?;
        Ok(serde_json::from_value(value)?)
    }

    fn ensure_enabled(&self, repository: &str) -> Result<()> {
        self.ensure_enabled_endpoint()?;
        validate_repository(repository)?;
        if !self
            .config
            .allowed_repositories
            .iter()
            .any(|allowed| allowed == repository)
        {
            return Err(ApiError::InvalidInput(
                "repository is not in the Copilot bridge allowlist".into(),
            ));
        }
        Ok(())
    }

    fn ensure_enabled_endpoint(&self) -> Result<()> {
        if !self.config.enabled {
            return Err(ApiError::Unsupported(
                "Copilot bridge is disabled; configure and enable a caller-operated bridge first"
                    .into(),
            ));
        }
        if self.config.bridge_token.as_deref().is_some_and(str::is_empty) {
            return Err(ApiError::InvalidInput("bridge token must not be empty".into()));
        }
        Ok(())
    }

    fn bridge_url(&self, route: &str) -> Result<String> {
        let endpoint = self.config.endpoint.as_deref().ok_or_else(|| {
            ApiError::InvalidInput("Copilot bridge endpoint is not configured".into())
        })?;
        let mut base = Url::parse(endpoint)
            .map_err(|e| ApiError::InvalidInput(format!("invalid bridge URL: {e}")))?;
        let suffix = route.split('/').filter(|part| !part.is_empty());
        {
            let mut segments = base
                .path_segments_mut()
                .map_err(|_| ApiError::InvalidInput("bridge URL cannot be a base URL".into()))?;
            segments.pop_if_empty();
            for part in suffix {
                segments.push(part);
            }
        }
        Ok(base.to_string())
    }
}

fn validate_endpoint(endpoint: &str) -> Result<()> {
    let parsed = Url::parse(endpoint)
        .map_err(|e| ApiError::InvalidInput(format!("invalid bridge URL: {e}")))?;
    if parsed.scheme() != "https"
        || parsed.host_str().is_none()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.query().is_some()
        || parsed.fragment().is_some()
    {
        return Err(ApiError::InvalidInput(
            "Copilot bridge endpoint must be an HTTPS URL without credentials, query, or fragment"
                .into(),
        ));
    }
    Ok(())
}

fn validate_repository(repository: &str) -> Result<()> {
    let parts: Vec<&str> = repository.split('/').collect();
    if parts.len() != 2
        || parts
            .iter()
            .any(|part| {
                part.is_empty()
                    || *part == "."
                    || *part == ".."
                    || part.len() > 100
                    || !part
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
            })
    {
        return Err(ApiError::InvalidInput(
            "repository must be an owner/name pair".into(),
        ));
    }
    Ok(())
}

fn validate_base_ref(base_ref: &str) -> Result<()> {
    if base_ref.trim().is_empty()
        || base_ref.len() > 255
        || base_ref.starts_with('-')
        || base_ref.contains("..")
        || base_ref.contains("@{")
        || base_ref.ends_with('/')
        || base_ref.ends_with('.')
        || base_ref.contains("//")
        || base_ref.bytes().any(|b| b.is_ascii_control() || b == b' ')
    {
        return Err(ApiError::InvalidInput("invalid base_ref".into()));
    }
    Ok(())
}

fn validate_intent(intent: &str, metadata: &Value) -> Result<()> {
    if intent.trim().is_empty() || intent.len() > MAX_INTENT_BYTES {
        return Err(ApiError::InvalidInput(
            "intent must contain 1–8192 bytes".into(),
        ));
    }
    if !metadata.is_object() {
        return Err(ApiError::InvalidInput(
            "intent_metadata must be a JSON object".into(),
        ));
    }
    let encoded = serde_json::to_vec(metadata)?;
    if encoded.len() > MAX_INTENT_BYTES {
        return Err(ApiError::InvalidInput(
            "intent_metadata exceeds 8 KiB".into(),
        ));
    }
    Ok(())
}

fn path_segment(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(byte as char);
        } else {
            encoded.push('%');
            encoded.push(hex(byte >> 4));
            encoded.push(hex(byte & 0x0f));
        }
    }
    encoded
}

fn hex(nibble: u8) -> char {
    match nibble {
        0..=9 => (b'0' + nibble) as char,
        _ => (b'A' + nibble - 10) as char,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct MockTransport {
        calls: Mutex<Vec<(String, Option<String>, Value)>>,
    }

    impl CopilotBridgeTransport for MockTransport {
        fn post_json(&self, url: &str, token: Option<&str>, body: Value) -> Result<Value> {
            self.calls.lock().unwrap().push((
                url.to_owned(),
                token.map(str::to_owned),
                body,
            ));
            Ok(json!({ "job_id": "job-1", "status": "queued" }))
        }

        fn get_json(&self, url: &str, token: Option<&str>) -> Result<Value> {
            self.calls.lock().unwrap().push((
                url.to_owned(),
                token.map(str::to_owned),
                Value::Null,
            ));
            Ok(json!({ "job_id": "job-1", "status": "running" }))
        }
    }

    fn enabled_config() -> CopilotBridgeConfig {
        CopilotBridgeConfig::new(
            "https://bridge.example/api/",
            vec!["owner/repo".into()],
        )
        .enable()
        .with_bridge_token("bridge-secret")
    }

    #[test]
    fn disabled_by_default_and_never_calls_transport() {
        let mock = Arc::new(MockTransport::default());
        let bridge = CopilotBridge::with_transport(CopilotBridgeConfig::default(), mock.clone())
            .unwrap();
        assert!(!bridge.is_enabled());
        let result = bridge.assign_copilot_to_issue(
            "owner/repo",
            7,
            None,
            "fix issue",
            json!({ "source": "test" }),
        );
        assert!(matches!(result, Err(ApiError::Unsupported(_))));
        assert!(mock.calls.lock().unwrap().is_empty());
    }

    #[test]
    fn assignment_sends_allowlisted_repository_base_ref_and_intent_metadata() {
        let mock = Arc::new(MockTransport::default());
        let bridge = CopilotBridge::with_transport(enabled_config(), mock.clone()).unwrap();
        let job = bridge
            .assign_copilot_to_issue(
                "owner/repo",
                7,
                Some("release/1.x"),
                "repair failing tests",
                json!({ "issue_intent": "bugfix", "priority": "high" }),
            )
            .unwrap();
        assert_eq!(job.job_id, "job-1");
        let calls = mock.calls.lock().unwrap();
        let (url, token, body) = &calls[0];
        assert_eq!(url, "https://bridge.example/api/v1/copilot/assignments");
        assert_eq!(token.as_deref(), Some("bridge-secret"));
        assert_eq!(body["repository"], "owner/repo");
        assert_eq!(body["issue_number"], 7);
        assert_eq!(body["base_ref"], "release/1.x");
        assert_eq!(body["intent"], "repair failing tests");
        assert_eq!(body["intent_metadata"]["issue_intent"], "bugfix");
    }

    #[test]
    fn pull_request_request_includes_explicit_base_and_metadata() {
        let mock = Arc::new(MockTransport::default());
        let bridge = CopilotBridge::with_transport(enabled_config(), mock.clone()).unwrap();
        bridge
            .create_pull_request_with_copilot(
                "owner/repo",
                "main",
                "Fix bug",
                "Changes",
                "implement the fix",
                json!({ "intent_id": "INT-9" }),
            )
            .unwrap();
        let calls = mock.calls.lock().unwrap();
        assert_eq!(calls[0].0, "https://bridge.example/api/v1/copilot/pull-requests");
        assert_eq!(calls[0].2["base_ref"], "main");
        assert_eq!(calls[0].2["intent_metadata"]["intent_id"], "INT-9");
    }

    #[test]
    fn status_uses_encoded_job_id_and_allowlist_is_enforced() {
        let mock = Arc::new(MockTransport::default());
        let bridge = CopilotBridge::with_transport(enabled_config(), mock.clone()).unwrap();
        assert!(bridge.get_copilot_job_status("owner/repo", "job/1").is_ok());
        assert_eq!(
            mock.calls.lock().unwrap()[0].0,
            "https://bridge.example/api/v1/copilot/repos/owner/repo/jobs/job%2F1"
        );
        let denied = bridge.assign_copilot_to_issue(
            "elsewhere/repo",
            7,
            None,
            "fix",
            json!({}),
        );
        assert!(matches!(denied, Err(ApiError::InvalidInput(_))));
        assert_eq!(mock.calls.lock().unwrap().len(), 1);
    }

    #[test]
    fn enabled_config_requires_https_and_repository_allowlist() {
        let no_allowlist =
            CopilotBridgeConfig::new("https://bridge.example", vec![]).enable();
        assert!(matches!(
            CopilotBridge::with_transport(no_allowlist, Arc::new(MockTransport::default())),
            Err(ApiError::InvalidInput(_))
        ));
        let insecure =
            CopilotBridgeConfig::new("http://bridge.example", vec!["owner/repo".into()]).enable();
        assert!(matches!(
            CopilotBridge::with_transport(insecure, Arc::new(MockTransport::default())),
            Err(ApiError::InvalidInput(_))
        ));
    }

    #[test]
    fn intent_and_base_ref_are_validated_before_transport() {
        let mock = Arc::new(MockTransport::default());
        let bridge = CopilotBridge::with_transport(enabled_config(), mock.clone()).unwrap();
        assert!(bridge
            .create_pull_request_with_copilot(
                "owner/repo",
                "main..bad",
                "Title",
                "",
                "intent",
                json!({}),
            )
            .is_err());
        assert!(bridge
            .assign_copilot_to_issue("owner/repo", 0, None, "intent", json!({}))
            .is_err());
        assert!(mock.calls.lock().unwrap().is_empty());
    }
}
