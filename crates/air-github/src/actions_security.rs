//! GitHub Actions, checks, security, governance, releases, packages, and deployments.
//!
//! All operations route through GitHubClient::rest, whose transport applies the
//! configured mutation policy. Read operations still depend on token scopes and repo
//! permissions; callers should surface GitHub's 403/404 responses rather than silently
//! treating an unavailable feature as an empty result.
//!
//! This module intentionally returns serde_json::Value: GitHub's REST schemas vary
//! by API version and several endpoints add fields without breaking the API. The public
//! request methods below keep paths and payloads explicit while preserving those fields.

use crate::client::GitHubClient;
use crate::error::Result;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use flate2::{write::GzEncoder, Compression};
use reqwest::Method;
use serde_json::{json, Value};
use std::io::Write;

use air_core::ci_diagnostics::{parse_github_actions_log, CiDiagnostic, MAX_LOG_BYTES};
use flate2::read::DeflateDecoder;
/// Encodes one URL path segment, including branch names containing slashes.
use std::io::Read;

pub const MAX_ACTION_LOG_ARCHIVE_BYTES: usize = 10 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkflowJobDiagnostics {
    /// Decoded job logs, capped at air-core's MAX_LOG_BYTES.
    pub raw_log: String,
    pub truncated: bool,
    pub diagnostics: Vec<CiDiagnostic>,
}

/// Encodes one URL path segment, including branch names containing slashes.
fn segment(value: &str) -> String {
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

fn repository_path(owner: &str, repo: &str, suffix: &str) -> String {
    format!("/repos/{}/{}{}", segment(owner), segment(repo), suffix)
}

fn page_query(per_page: u8, page: u32) -> String {
    let size = per_page.clamp(1, 100);
    format!("?per_page={size}&page={}", page.max(1))
}

/// Return workflow definitions visible to this token.
pub fn list_workflows(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    per_page: u8,
    page: u32,
) -> Result<Value> {
    let path = repository_path(
        owner,
        repo,
        &format!("/actions/workflows{}", page_query(per_page, page)),
    );
    client.rest(Method::GET, &path, None)
}

/// List workflow runs. Optional branch and event filters use GitHub REST query parameters.
pub fn list_workflow_runs(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    branch: Option<&str>,
    event: Option<&str>,
    per_page: u8,
    page: u32,
) -> Result<Value> {
    let mut query = format!("?per_page={}&page={}", per_page.clamp(1, 100), page.max(1));
    if let Some(branch) = branch {
        query.push_str("&branch=");
        query.push_str(&segment(branch));
    }
    if let Some(event) = event {
        query.push_str("&event=");
        query.push_str(&segment(event));
    }
    let path = repository_path(owner, repo, &format!("/actions/runs{query}"));
    client.rest(Method::GET, &path, None)
}

/// Trigger a workflow_dispatch run. Requires Actions write permission and a dispatch-enabled workflow.
pub fn dispatch_workflow(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    workflow_id: &str,
    git_ref: &str,
    inputs: Value,
) -> Result<Value> {
    let path = repository_path(
        owner,
        repo,
        &format!("/actions/workflows/{}/dispatches", segment(workflow_id)),
    );
    client.rest(
        Method::POST,
        &path,
        Some(json!({"ref": git_ref, "inputs": inputs})),
    )
}

/// Cancel an in-progress workflow run.
pub fn cancel_workflow_run(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    run_id: u64,
) -> Result<Value> {
    let path = repository_path(owner, repo, &format!("/actions/runs/{}/cancel", run_id));
    client.rest(Method::POST, &path, None)
}

/// Re-run all jobs or only failed jobs from a workflow run.
pub fn rerun_workflow_run(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    run_id: u64,
    failed_only: bool,
) -> Result<Value> {
    let suffix = if failed_only {
        "rerun-failed-jobs"
    } else {
        "rerun"
    };
    let path = repository_path(owner, repo, &format!("/actions/runs/{}/{}", run_id, suffix));
    client.rest(Method::POST, &path, None)
}

/// List jobs for a workflow run. Logs themselves are a redirect/binary endpoint and are not JSON.
pub fn list_workflow_jobs(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    run_id: u64,
    per_page: u8,
    page: u32,
) -> Result<Value> {
    let path = repository_path(
        owner,
        repo,
        &format!(
            "/actions/runs/{}/jobs{}",
            run_id,
            page_query(per_page, page)
        ),
    );
    client.rest(Method::GET, &path, None)
}

/// List artifacts attached to a workflow run. Artifact download requires following GitHub's
/// short-lived redirect and is deliberately left to a binary-capable transport adapter.
pub fn list_workflow_artifacts(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    run_id: u64,
    per_page: u8,
    page: u32,
) -> Result<Value> {
    let path = repository_path(
        owner,
        repo,
        &format!(
            "/actions/runs/{}/artifacts{}",
            run_id,
            page_query(per_page, page)
        ),
    );
    client.rest(Method::GET, &path, None)
}

/// Download one workflow job's plain-text logs using the bounded redirect-safe client.
pub fn download_workflow_job_logs(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    job_id: u64,
    max_bytes: usize,
) -> Result<Vec<u8>> {
    let path = repository_path(owner, repo, &format!("/actions/jobs/{job_id}/logs"));
    client.download_bytes(&path, max_bytes)
}

/// Download the zip archive for a workflow run's logs.
pub fn download_workflow_run_logs(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    run_id: u64,
    max_bytes: usize,
) -> Result<Vec<u8>> {
    let path = repository_path(owner, repo, &format!("/actions/runs/{run_id}/logs"));
    client.download_bytes(&path, max_bytes)
}

/// Download one Actions artifact as a zip archive.
pub fn download_workflow_artifact(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    artifact_id: u64,
    max_bytes: usize,
) -> Result<Vec<u8>> {
    let path = repository_path(
        owner,
        repo,
        &format!("/actions/artifacts/{artifact_id}/zip"),
    );
    client.download_bytes(&path, max_bytes)
}

/// List the repository's Actions cache entries. Cache bytes use GitHub's artifact-style redirect.
pub fn list_actions_caches(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    per_page: u8,
    page: u32,
) -> Result<Value> {
    let path = repository_path(
        owner,
        repo,
        &format!("/actions/caches{}", page_query(per_page, page)),
    );
    client.rest(Method::GET, &path, None)
}

/// Delete one Actions cache by cache ID.
pub fn delete_actions_cache(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    cache_id: u64,
) -> Result<Value> {
    let path = repository_path(owner, repo, &format!("/actions/caches/{cache_id}"));
    client.rest(Method::DELETE, &path, None)
}

/// List checks associated with a commit SHA or ref.
pub fn list_check_runs(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    reference: &str,
    per_page: u8,
    page: u32,
) -> Result<Value> {
    let path = repository_path(
        owner,
        repo,
        &format!(
            "/commits/{}/check-runs{}",
            segment(reference),
            page_query(per_page, page)
        ),
    );
    client.rest(Method::GET, &path, None)
}

/// List check suites associated with a commit SHA or ref.
pub fn list_check_suites(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    reference: &str,
    per_page: u8,
    page: u32,
) -> Result<Value> {
    let path = repository_path(
        owner,
        repo,
        &format!(
            "/commits/{}/check-suites{}",
            segment(reference),
            page_query(per_page, page)
        ),
    );
    client.rest(Method::GET, &path, None)
}

/// Create a Check Run. Mutations are rejected by the client in read-only mode.
pub fn create_check_run(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    name: &str,
    head_sha: &str,
    details: Value,
) -> Result<Value> {
    let mut body = json!({"name": name, "head_sha": head_sha});
    if let (Some(target), Some(source)) = (body.as_object_mut(), details.as_object()) {
        for (key, value) in source {
            if key != "name" && key != "head_sha" {
                target.insert(key.clone(), value.clone());
            }
        }
    }
    let path = repository_path(owner, repo, "/check-runs");
    client.rest(Method::POST, &path, Some(body))
}

/// Publish a commit status (pending, success, failure, or error).
#[allow(clippy::too_many_arguments)]
pub fn create_commit_status(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    reference: &str,
    state: &str,
    context: &str,
    description: Option<&str>,
    target_url: Option<&str>,
) -> Result<Value> {
    let mut body = json!({"state": state, "context": context});
    if let Some(description) = description {
        body["description"] = json!(description);
    }
    if let Some(target_url) = target_url {
        body["target_url"] = json!(target_url);
    }
    let path = repository_path(owner, repo, &format!("/statuses/{}", segment(reference)));
    client.rest(Method::POST, &path, Some(body))
}

/// Get one Check Run.
pub fn get_check_run(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    check_run_id: u64,
) -> Result<Value> {
    let path = repository_path(owner, repo, &format!("/check-runs/{check_run_id}"));
    client.rest(Method::GET, &path, None)
}

/// Update a Check Run while preserving the supplied JSON request fields.
pub fn update_check_run(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    check_run_id: u64,
    update: Value,
) -> Result<Value> {
    let path = repository_path(owner, repo, &format!("/check-runs/{check_run_id}"));
    client.rest(Method::PATCH, &path, Some(update))
}

/// Request GitHub to rerun one Check Run. Requires Checks write permission.
pub fn rerequest_check_run(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    check_run_id: u64,
) -> Result<Value> {
    let path = repository_path(
        owner,
        repo,
        &format!("/check-runs/{check_run_id}/rerequest"),
    );
    client.rest(Method::POST, &path, None)
}

/// Request GitHub to rerun every check in one Check Suite.
pub fn rerequest_check_suite(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    check_suite_id: u64,
) -> Result<Value> {
    let path = repository_path(
        owner,
        repo,
        &format!("/check-suites/{check_suite_id}/rerequest"),
    );
    client.rest(Method::POST, &path, None)
}

/// List annotations for one Check Run, with GitHub's 50-item maximum page size.
pub fn list_check_run_annotations(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    check_run_id: u64,
    page: u32,
) -> Result<Value> {
    let path = repository_path(
        owner,
        repo,
        &format!(
            "/check-runs/{check_run_id}/annotations?per_page=50&page={}",
            page.max(1)
        ),
    );
    client.rest(Method::GET, &path, None)
}

/// List combined commit status and its individual status contexts.
pub fn get_combined_commit_status(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    reference: &str,
) -> Result<Value> {
    let path = repository_path(
        owner,
        repo,
        &format!("/commits/{}/status", segment(reference)),
    );
    client.rest(Method::GET, &path, None)
}

/// List Code Scanning alerts (SARIF-derived). This endpoint is gated by code-scanning permissions.
pub fn list_code_scanning_alerts(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    state: Option<&str>,
    per_page: u8,
    page: u32,
) -> Result<Value> {
    let mut query = format!("?per_page={}&page={}", per_page.clamp(1, 100), page.max(1));
    if let Some(state) = state {
        query.push_str("&state=");
        query.push_str(&segment(state));
    }
    let path = repository_path(owner, repo, &format!("/code-scanning/alerts{query}"));
    client.rest(Method::GET, &path, None)
}

/// Dismiss a Code Scanning alert using the REST state/reason contract.
pub fn dismiss_code_scanning_alert(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    alert_number: u64,
    state: &str,
    reason: &str,
    comment: Option<&str>,
) -> Result<Value> {
    let mut body = json!({"state": state, "dismissed_reason": reason});
    if let Some(comment) = comment {
        body["dismissed_comment"] = json!(comment);
    }
    let path = repository_path(
        owner,
        repo,
        &format!("/code-scanning/alerts/{}", alert_number),
    );
    client.rest(Method::PATCH, &path, Some(body))
}

/// Get one Code Scanning alert.
pub fn get_code_scanning_alert(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    alert_number: u64,
) -> Result<Value> {
    let path = repository_path(
        owner,
        repo,
        &format!("/code-scanning/alerts/{alert_number}"),
    );
    client.rest(Method::GET, &path, None)
}

/// List locations for one Code Scanning alert.
pub fn list_code_scanning_alert_locations(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    alert_number: u64,
) -> Result<Value> {
    let path = repository_path(
        owner,
        repo,
        &format!("/code-scanning/alerts/{alert_number}/locations"),
    );
    client.rest(Method::GET, &path, None)
}

/// List code-scanning analyses for one repository.
pub fn list_code_scanning_analyses(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    per_page: u8,
    page: u32,
) -> Result<Value> {
    let path = repository_path(
        owner,
        repo,
        &format!("/code-scanning/analyses{}", page_query(per_page, page)),
    );
    client.rest(Method::GET, &path, None)
}

/// Get a specific code-scanning analysis.
pub fn get_code_scanning_analysis(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    analysis_id: u64,
) -> Result<Value> {
    let path = repository_path(
        owner,
        repo,
        &format!("/code-scanning/analyses/{analysis_id}"),
    );
    client.rest(Method::GET, &path, None)
}

/// Delete a code-scanning analysis. GitHub may reject deletion of a non-latest analysis.
pub fn delete_code_scanning_analysis(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    analysis_id: u64,
) -> Result<Value> {
    let path = repository_path(
        owner,
        repo,
        &format!("/code-scanning/analyses/{analysis_id}"),
    );
    client.rest(Method::DELETE, &path, None)
}

/// Upload bounded SARIF as gzip plus base64, as required by GitHub's SARIF endpoint.
/// The caller supplies a full Git ref and commit SHA; the API applies its repository permissions.
#[allow(clippy::too_many_arguments)]
pub fn upload_sarif(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    sarif_json: &[u8],
    commit_sha: &str,
    full_ref: &str,
    tool_name: &str,
    category: Option<&str>,
) -> Result<Value> {
    const MAX_SARIF_INPUT: usize = 10 * 1024 * 1024;
    if sarif_json.is_empty() || sarif_json.len() > MAX_SARIF_INPUT {
        return Err(crate::error::ApiError::InvalidInput(format!(
            "SARIF input must be 1-{} bytes",
            MAX_SARIF_INPUT
        )));
    }
    if commit_sha.trim().is_empty() || full_ref.trim().is_empty() || tool_name.trim().is_empty() {
        return Err(crate::error::ApiError::InvalidInput(
            "commit SHA, full ref, and tool name are required".to_owned(),
        ));
    }
    let parsed: Value = serde_json::from_slice(sarif_json)?;
    if !parsed.get("runs").is_some_and(Value::is_array) {
        return Err(crate::error::ApiError::InvalidInput(
            "SARIF document must contain a runs array".to_owned(),
        ));
    }
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder
        .write_all(sarif_json)
        .map_err(|error| crate::error::ApiError::InvalidInput(error.to_string()))?;
    let compressed = encoder
        .finish()
        .map_err(|error| crate::error::ApiError::InvalidInput(error.to_string()))?;
    let mut body = json!({
        "commit_sha": commit_sha,
        "ref": full_ref,
        "sarif": STANDARD.encode(compressed),
        "tool_name": tool_name,
    });
    if let Some(category) = category {
        body["category"] = json!(category);
    }
    let path = repository_path(owner, repo, "/code-scanning/sarifs");
    client.rest(Method::POST, &path, Some(body))
}

/// Check the processing state of an uploaded SARIF document.
pub fn get_sarif_upload(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    sarif_id: &str,
) -> Result<Value> {
    let path = repository_path(
        owner,
        repo,
        &format!("/code-scanning/sarifs/{}", segment(sarif_id)),
    );
    client.rest(Method::GET, &path, None)
}

/// List Dependabot alerts. Requires Dependabot alerts to be enabled and appropriate repository access.
pub fn list_dependabot_alerts(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    state: Option<&str>,
    per_page: u8,
    page: u32,
) -> Result<Value> {
    let mut query = format!("?per_page={}&page={}", per_page.clamp(1, 100), page.max(1));
    if let Some(state) = state {
        query.push_str("&state=");
        query.push_str(&segment(state));
    }
    let path = repository_path(owner, repo, &format!("/dependabot/alerts{query}"));
    client.rest(Method::GET, &path, None)
}

/// Dismiss a Dependabot alert with GitHub's supported dismissal reason.
pub fn update_dependabot_alert(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    alert_number: u64,
    state: &str,
    dismissed_reason: Option<&str>,
) -> Result<Value> {
    let mut body = json!({"state": state});
    if let Some(reason) = dismissed_reason {
        body["dismissed_reason"] = json!(reason);
    }
    let path = repository_path(owner, repo, &format!("/dependabot/alerts/{}", alert_number));
    client.rest(Method::PATCH, &path, Some(body))
}

/// Request a repository dependency SBOM from the dependency graph API.
pub fn dependency_sbom(client: &GitHubClient, owner: &str, repo: &str) -> Result<Value> {
    let path = repository_path(owner, repo, "/dependency-graph/sbom");
    client.rest(Method::GET, &path, None)
}

/// List Secret Scanning alerts. Values and locations are sensitive; callers should apply
/// least-privilege display and logging rules.
pub fn list_secret_scanning_alerts(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    state: Option<&str>,
    per_page: u8,
    page: u32,
) -> Result<Value> {
    let mut query = format!("?per_page={}&page={}", per_page.clamp(1, 100), page.max(1));
    if let Some(state) = state {
        query.push_str("&state=");
        query.push_str(&segment(state));
    }
    let path = repository_path(owner, repo, &format!("/secret-scanning/alerts{query}"));
    client.rest(Method::GET, &path, None)
}

/// Resolve or reopen a Secret Scanning alert.
pub fn update_secret_scanning_alert(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    alert_number: u64,
    state: &str,
    resolution: Option<&str>,
    resolution_comment: Option<&str>,
) -> Result<Value> {
    let mut body = json!({"state": state});
    if let Some(resolution) = resolution {
        body["resolution"] = json!(resolution);
    }
    if let Some(comment) = resolution_comment {
        body["resolution_comment"] = json!(comment);
    }
    let path = repository_path(
        owner,
        repo,
        &format!("/secret-scanning/alerts/{}", alert_number),
    );
    client.rest(Method::PATCH, &path, Some(body))
}

/// Read organization-level secret scanning pattern and push-protection settings.
pub fn get_secret_scanning_pattern_configurations(
    client: &GitHubClient,
    org: &str,
) -> Result<Value> {
    client.rest(
        Method::GET,
        &format!(
            "/orgs/{}/secret-scanning/pattern-configurations",
            segment(org)
        ),
        None,
    )
}

/// Update organization secret-scanning pattern settings using optimistic version metadata.
pub fn update_secret_scanning_pattern_configurations(
    client: &GitHubClient,
    org: &str,
    settings: Value,
) -> Result<Value> {
    client.rest(
        Method::PATCH,
        &format!(
            "/orgs/{}/secret-scanning/pattern-configurations",
            segment(org)
        ),
        Some(settings),
    )
}

/// List delegated push-protection bypass requests for a repository.
pub fn list_push_protection_bypass_requests(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    per_page: u8,
    page: u32,
) -> Result<Value> {
    let path = repository_path(
        owner,
        repo,
        &format!(
            "/bypass-requests/secret-scanning{}",
            page_query(per_page, page)
        ),
    );
    client.rest(Method::GET, &path, None)
}

/// Read one delegated push-protection bypass request.
pub fn get_push_protection_bypass_request(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    request_number: u64,
) -> Result<Value> {
    let path = repository_path(
        owner,
        repo,
        &format!("/bypass-requests/secret-scanning/{request_number}"),
    );
    client.rest(Method::GET, &path, None)
}

/// Approve or reject a delegated bypass request. GitHub requires a reviewer message.
pub fn review_push_protection_bypass_request(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    request_number: u64,
    status: &str,
    message: &str,
) -> Result<Value> {
    if !matches!(status, "approve" | "reject") || message.is_empty() || message.len() > 2048 {
        return Err(crate::error::ApiError::InvalidInput(
            "bypass review status must be approve/reject and message 1-2048 bytes".to_owned(),
        ));
    }
    let path = repository_path(
        owner,
        repo,
        &format!("/bypass-requests/secret-scanning/{request_number}"),
    );
    client.rest(
        Method::PATCH,
        &path,
        Some(json!({"status": status, "message": message})),
    )
}

/// Dismiss one review response from a delegated push-protection bypass request.
pub fn dismiss_push_protection_bypass_response(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    response_id: u64,
) -> Result<Value> {
    let path = repository_path(
        owner,
        repo,
        &format!("/bypass-responses/secret-scanning/{response_id}"),
    );
    client.rest(Method::DELETE, &path, None)
}

/// List repository security advisories. Private draft access and publishing require elevated
/// repository security-advisory permissions.
pub fn list_repository_advisories(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    per_page: u8,
    page: u32,
) -> Result<Value> {
    let path = repository_path(
        owner,
        repo,
        &format!("/security-advisories{}", page_query(per_page, page)),
    );
    client.rest(Method::GET, &path, None)
}

/// List public GitHub Security Advisories, optionally filtering by ecosystem or severity.
pub fn list_public_advisories(
    client: &GitHubClient,
    ecosystem: Option<&str>,
    severity: Option<&str>,
    per_page: u8,
    page: u32,
) -> Result<Value> {
    let mut query = format!("?per_page={}&page={}", per_page.clamp(1, 100), page.max(1));
    if let Some(ecosystem) = ecosystem {
        query.push_str("&ecosystem=");
        query.push_str(&segment(ecosystem));
    }
    if let Some(severity) = severity {
        query.push_str("&severity=");
        query.push_str(&segment(severity));
    }
    client.rest(Method::GET, &format!("/advisories{query}"), None)
}

/// List repository rulesets. Reading organization rulesets may require additional visibility.
pub fn list_rulesets(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    per_page: u8,
    page: u32,
) -> Result<Value> {
    let path = repository_path(
        owner,
        repo,
        &format!("/rulesets{}", page_query(per_page, page)),
    );
    client.rest(Method::GET, &path, None)
}

/// Create a repository ruleset. Requires administration permission.
pub fn create_ruleset(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    ruleset: Value,
) -> Result<Value> {
    let path = repository_path(owner, repo, "/rulesets");
    client.rest(Method::POST, &path, Some(ruleset))
}

/// List the deploy keys attached to a repository.
pub fn list_deploy_keys(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    per_page: u8,
    page: u32,
) -> Result<Value> {
    let path = repository_path(owner, repo, &format!("/keys{}", page_query(per_page, page)));
    client.rest(Method::GET, &path, None)
}

/// Read repository custom property values.
pub fn get_custom_properties(client: &GitHubClient, owner: &str, repo: &str) -> Result<Value> {
    let path = repository_path(owner, repo, "/properties/values");
    client.rest(Method::GET, &path, None)
}

/// List releases, including drafts visible to the current token.
pub fn list_releases(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    per_page: u8,
    page: u32,
) -> Result<Value> {
    let path = repository_path(
        owner,
        repo,
        &format!("/releases{}", page_query(per_page, page)),
    );
    client.rest(Method::GET, &path, None)
}

/// Create a draft or published release. Uploading binary assets requires a separate
/// upload.github.com transport and is intentionally not performed by this JSON adapter.
pub fn create_release(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    release: Value,
) -> Result<Value> {
    let path = repository_path(owner, repo, "/releases");
    client.rest(Method::POST, &path, Some(release))
}

/// Upload one release asset using the fixed GitHub uploads host and a 64 MiB byte cap.
pub fn upload_release_asset(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    release_id: u64,
    name: &str,
    content_type: &str,
    bytes: &[u8],
) -> Result<Value> {
    client.upload_release_asset_bytes(owner, repo, release_id, name, content_type, bytes)
}

/// Update release metadata, for example to publish or edit a draft release.
pub fn update_release(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    release_id: u64,
    release: Value,
) -> Result<Value> {
    let path = repository_path(owner, repo, &format!("/releases/{}", release_id));
    client.rest(Method::PATCH, &path, Some(release))
}

/// The two supported package owner kinds for the package listing endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackageOwnerKind {
    User,
    Organization,
}

/// List packages owned by a user or organization. Package access is plan/visibility scoped.
pub fn list_packages(
    client: &GitHubClient,
    owner_kind: PackageOwnerKind,
    owner: &str,
    package_type: &str,
    per_page: u8,
    page: u32,
) -> Result<Value> {
    let collection = match owner_kind {
        PackageOwnerKind::User => format!("/users/{}/packages", segment(owner)),
        PackageOwnerKind::Organization => format!("/orgs/{}/packages", segment(owner)),
    };
    let path = format!(
        "{}?package_type={}&per_page={}&page={}",
        collection,
        segment(package_type),
        per_page.clamp(1, 100),
        page.max(1)
    );
    client.rest(Method::GET, &path, None)
}

/// List deployments for a repository.
pub fn list_deployments(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    environment: Option<&str>,
    per_page: u8,
    page: u32,
) -> Result<Value> {
    let mut query = format!("?per_page={}&page={}", per_page.clamp(1, 100), page.max(1));
    if let Some(environment) = environment {
        query.push_str("&environment=");
        query.push_str(&segment(environment));
    }
    let path = repository_path(owner, repo, &format!("/deployments{query}"));
    client.rest(Method::GET, &path, None)
}

/// Create a deployment. This is a write and is blocked by transport-level read-only mode.
pub fn create_deployment(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    deployment: Value,
) -> Result<Value> {
    let path = repository_path(owner, repo, "/deployments");
    client.rest(Method::POST, &path, Some(deployment))
}

/// Create a status for an existing deployment.
pub fn create_deployment_status(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    deployment_id: u64,
    status: Value,
) -> Result<Value> {
    let path = repository_path(
        owner,
        repo,
        &format!("/deployments/{}/statuses", deployment_id),
    );
    client.rest(Method::POST, &path, Some(status))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_segments_are_encoded_independently() {
        assert_eq!(
            repository_path("a/b", "repo name", "/actions"),
            "/repos/a%2Fb/repo%20name/actions"
        );
        assert_eq!(segment("feature/security"), "feature%2Fsecurity");
    }

    #[test]
    fn pagination_is_bounded() {
        assert_eq!(page_query(0, 0), "?per_page=1&page=1");
        assert_eq!(page_query(255, 0), "?per_page=100&page=1");
    }
}

fn read_u16(bytes: &[u8], offset: usize) -> Option<u16> {
    Some(u16::from_le_bytes(
        bytes.get(offset..offset.checked_add(2)?)?.try_into().ok()?,
    ))
}
fn read_u32(bytes: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        bytes.get(offset..offset.checked_add(4)?)?.try_into().ok()?,
    ))
}
/// Fetch and decode a GitHub Actions job log archive, keeping at most one MiB
/// of raw text and returning parsed diagnostics with repository paths/locations.
/// Callers should use this for failed jobs; GitHub's archive endpoint does not
/// itself guarantee that a job failed.
pub fn fetch_workflow_job_diagnostics(
    client: &GitHubClient,
    owner: &str,
    repo: &str,
    job_id: u64,
) -> Result<WorkflowJobDiagnostics> {
    let path = repository_path(owner, repo, &format!("/actions/jobs/{job_id}/logs"));
    let archive_bytes = client.get_bytes_bounded(&path, MAX_ACTION_LOG_ARCHIVE_BYTES)?;
    let mut raw_log = String::new();
    let mut truncated = false;
    let end_record = archive_bytes
        .windows(4)
        .rposition(|window| window == [0x50, 0x4b, 0x05, 0x06])
        .ok_or_else(|| {
            crate::error::ApiError::InvalidInput(
                "invalid Actions log archive: end record not found".into(),
            )
        })?;
    if end_record + 22 > archive_bytes.len() {
        return Err(crate::error::ApiError::InvalidInput(
            "truncated Actions log archive".into(),
        ));
    }
    let entries = read_u16(&archive_bytes, end_record + 10).ok_or_else(|| {
        crate::error::ApiError::InvalidInput("invalid Actions log entry count".into())
    })? as usize;
    let mut cursor = read_u32(&archive_bytes, end_record + 16).ok_or_else(|| {
        crate::error::ApiError::InvalidInput("invalid Actions log directory offset".into())
    })? as usize;
    for _ in 0..entries {
        if read_u32(&archive_bytes, cursor) != Some(0x0201_4b50) {
            return Err(crate::error::ApiError::InvalidInput(
                "invalid Actions log directory entry".into(),
            ));
        }
        let method = read_u16(&archive_bytes, cursor + 10).unwrap_or(u16::MAX);
        let compressed_size = read_u32(&archive_bytes, cursor + 20).unwrap_or(u32::MAX) as usize;
        let name_len = read_u16(&archive_bytes, cursor + 28).unwrap_or(u16::MAX) as usize;
        let extra_len = read_u16(&archive_bytes, cursor + 30).unwrap_or(u16::MAX) as usize;
        let comment_len = read_u16(&archive_bytes, cursor + 32).unwrap_or(u16::MAX) as usize;
        let local_offset = read_u32(&archive_bytes, cursor + 42).unwrap_or(u32::MAX) as usize;
        let Some(next) = cursor.checked_add(46 + name_len + extra_len + comment_len) else {
            return Err(crate::error::ApiError::InvalidInput(
                "overflowing Actions log directory".into(),
            ));
        };
        if next > archive_bytes.len() {
            return Err(crate::error::ApiError::InvalidInput(
                "truncated Actions log directory".into(),
            ));
        }
        cursor = next;
        if read_u32(&archive_bytes, local_offset) != Some(0x0403_4b50) {
            return Err(crate::error::ApiError::InvalidInput(
                "invalid Actions log local header".into(),
            ));
        }
        let local_name = read_u16(&archive_bytes, local_offset + 26).unwrap_or(u16::MAX) as usize;
        let local_extra = read_u16(&archive_bytes, local_offset + 28).unwrap_or(u16::MAX) as usize;
        let Some(data_start) = local_offset.checked_add(30 + local_name + local_extra) else {
            return Err(crate::error::ApiError::InvalidInput(
                "overflowing Actions log header".into(),
            ));
        };
        let Some(data_end) = data_start.checked_add(compressed_size) else {
            return Err(crate::error::ApiError::InvalidInput(
                "overflowing Actions log data".into(),
            ));
        };
        if data_end > archive_bytes.len() {
            return Err(crate::error::ApiError::InvalidInput(
                "truncated Actions log data".into(),
            ));
        }
        let remaining = MAX_LOG_BYTES.saturating_sub(raw_log.len());
        if remaining == 0 {
            truncated = true;
            break;
        }
        let compressed = &archive_bytes[data_start..data_end];
        let mut decoded = Vec::new();
        match method {
            0 => decoded.extend_from_slice(&compressed[..compressed.len().min(remaining + 1)]),
            8 => {
                let decoder = DeflateDecoder::new(compressed);
                decoder
                    .take((remaining + 1) as u64)
                    .read_to_end(&mut decoded)
                    .map_err(|error| {
                        crate::error::ApiError::InvalidInput(format!(
                            "could not decompress Actions logs: {error}"
                        ))
                    })?;
            }
            _ => {
                return Err(crate::error::ApiError::InvalidInput(format!(
                    "unsupported Actions log compression method {method}"
                )))
            }
        }
        if decoded.len() > remaining {
            decoded.truncate(remaining);
            truncated = true;
        }
        raw_log.push_str(&String::from_utf8_lossy(&decoded));
        if decoded.len() == remaining && data_end < archive_bytes.len() {
            truncated = true;
        }
        if raw_log.len() < MAX_LOG_BYTES {
            raw_log.push('\n');
        }
        if truncated {
            break;
        }
    }
    let diagnostics = parse_github_actions_log(&raw_log);
    Ok(WorkflowJobDiagnostics {
        raw_log,
        truncated,
        diagnostics,
    })
}

#[cfg(test)]
mod ingestion_tests {
    use super::*;
    use crate::client::GitHubClient;
    use air_core::github_policy::GithubMutationPolicy;
    use flate2::{write::DeflateEncoder, Compression};
    use std::{
        io::{Read, Write},
        net::TcpListener,
        thread,
    };

    fn zipped_log() -> Vec<u8> {
        let filename = b"job.txt";
        let payload = b"src/lib.rs:33: error[E0308]: mismatched types\n";
        let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(payload).unwrap();
        let compressed = encoder.finish().unwrap();
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        bytes.extend_from_slice(&20u16.to_le_bytes());
        bytes.extend_from_slice(&0u16.to_le_bytes());
        bytes.extend_from_slice(&8u16.to_le_bytes());
        bytes.extend_from_slice(&[0; 8]);
        bytes.extend_from_slice(&(compressed.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&(filename.len() as u16).to_le_bytes());
        bytes.extend_from_slice(&0u16.to_le_bytes());
        bytes.extend_from_slice(filename);
        bytes.extend_from_slice(&compressed);
        let local_offset = 0u32;
        let directory_offset = bytes.len() as u32;
        bytes.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        bytes.extend_from_slice(&20u16.to_le_bytes());
        bytes.extend_from_slice(&20u16.to_le_bytes());
        bytes.extend_from_slice(&0u16.to_le_bytes());
        bytes.extend_from_slice(&8u16.to_le_bytes());
        bytes.extend_from_slice(&[0; 8]);
        bytes.extend_from_slice(&(compressed.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&(filename.len() as u16).to_le_bytes());
        bytes.extend_from_slice(&0u16.to_le_bytes());
        bytes.extend_from_slice(&0u16.to_le_bytes());
        bytes.extend_from_slice(&0u16.to_le_bytes());
        bytes.extend_from_slice(&0u16.to_le_bytes());
        bytes.extend_from_slice(&0u32.to_le_bytes());
        bytes.extend_from_slice(&local_offset.to_le_bytes());
        bytes.extend_from_slice(filename);
        let directory_size = 46u32 + filename.len() as u32;
        bytes.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
        bytes.extend_from_slice(&[0; 4]);
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&directory_size.to_le_bytes());
        bytes.extend_from_slice(&directory_offset.to_le_bytes());
        bytes.extend_from_slice(&0u16.to_le_bytes());
        bytes
    }

    #[test]
    fn fetched_mock_job_logs_are_bounded_and_parsed_with_locations() {
        let bytes = zipped_log();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let worker = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0u8; 4096];
            let n = stream.read(&mut request).unwrap();
            let request = String::from_utf8_lossy(&request[..n]).to_string();
            write!(stream, "HTTP/1.1 200 OK\r\ncontent-type: application/zip\r\ncontent-length: {}\r\nconnection: close\r\n\r\n", bytes.len()).unwrap();
            stream.write_all(&bytes).unwrap();
            request
        });
        let client = GitHubClient::test_client(
            format!("http://{address}"),
            GithubMutationPolicy::default(),
            Vec::new(),
        );
        let result = fetch_workflow_job_diagnostics(&client, "owner", "repo", 42).unwrap();
        assert!(worker
            .join()
            .unwrap()
            .starts_with("GET /repos/owner/repo/actions/jobs/42/logs"));
        assert_eq!(result.diagnostics[0].language, Some("rust"));
        assert_eq!(result.diagnostics[0].path.as_deref(), Some("src/lib.rs"));
        assert_eq!(result.diagnostics[0].line, Some(33));
        assert!(!result.truncated);
        assert!(result.raw_log.len() <= MAX_LOG_BYTES);
    }
}
