use crate::{
    client::GitHubClient,
    error::{ApiError, Result},
};
use air_core::github_policy::GithubMutation;
use reqwest::Method;
use serde_json::{json, Value};

impl GitHubClient {
    #[allow(clippy::too_many_arguments)]
    pub fn create_pull_request(
        &self,
        owner: &str,
        repo: &str,
        title: &str,
        head: &str,
        base: &str,
        body: Option<&str>,
        draft: bool,
    ) -> Result<Value> {
        let mut request = json!({"title":title,"head":head,"base":base,"draft":draft});
        if let Some(body) = body {
            request["body"] = json!(body);
        }
        self.rest(
            Method::POST,
            &format!("/repos/{owner}/{repo}/pulls"),
            Some(request),
        )
    }
    pub fn get_pull_request(&self, owner: &str, repo: &str, number: u64) -> Result<Value> {
        self.rest(
            Method::GET,
            &format!("/repos/{owner}/{repo}/pulls/{number}"),
            None,
        )
    }
    pub fn pull_request_files(
        &self,
        owner: &str,
        repo: &str,
        number: u64,
        page: u32,
    ) -> Result<Value> {
        self.rest(
            Method::GET,
            &format!(
                "/repos/{owner}/{repo}/pulls/{number}/files?per_page=100&page={}",
                page.max(1)
            ),
            None,
        )
    }
    pub fn submit_review(
        &self,
        owner: &str,
        repo: &str,
        number: u64,
        event: &str,
        body: Option<&str>,
    ) -> Result<Value> {
        let mut request = json!({"event":event});
        if let Some(body) = body {
            request["body"] = json!(body);
        }
        self.rest(
            Method::POST,
            &format!("/repos/{owner}/{repo}/pulls/{number}/reviews"),
            Some(request),
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub fn create_review_comment(
        &self,
        owner: &str,
        repo: &str,
        number: u64,
        body: &str,
        commit_id: &str,
        path: &str,
        line: u32,
    ) -> Result<Value> {
        self.rest(
            Method::POST,
            &format!("/repos/{owner}/{repo}/pulls/{number}/comments"),
            Some(json!({"body":body,"commit_id":commit_id,"path":path,"line":line})),
        )
    }
    pub fn merge_pull_request(
        &self,
        owner: &str,
        repo: &str,
        number: u64,
        method: &str,
        expected_head_sha: Option<&str>,
    ) -> Result<Value> {
        let pull = self.get_pull_request(owner, repo, number)?;
        let branch = pull
            .pointer("/base/ref")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                ApiError::InvalidInput("pull request response has no base branch".into())
            })?;
        let mut request = json!({"merge_method":method});
        if let Some(sha) = expected_head_sha {
            request["sha"] = json!(sha);
        }
        self.rest_with_mutation_context(
            Method::PUT,
            &format!("/repos/{owner}/{repo}/pulls/{number}/merge"),
            Some(request),
            GithubMutation::MergePullRequest,
            &format!("{owner}/{repo}"),
            Some(branch),
        )
    }
    pub fn update_pull_request_branch(
        &self,
        owner: &str,
        repo: &str,
        number: u64,
        expected_head_sha: Option<&str>,
    ) -> Result<Value> {
        let mut request = json!({});
        if let Some(sha) = expected_head_sha {
            request["expected_head_sha"] = json!(sha);
        }
        self.rest(
            Method::PUT,
            &format!("/repos/{owner}/{repo}/pulls/{number}/update-branch"),
            Some(request),
        )
    }
}
