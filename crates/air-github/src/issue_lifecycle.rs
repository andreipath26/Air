//! Stable issue subresources and milestone lifecycle operations.

use crate::{client::GitHubClient, error::Result};
use reqwest::Method;
use serde_json::{json, Value};

fn segment(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) { out.push(byte as char); }
        else { out.push_str(&format!("%{byte:02X}")); }
    }
    out
}

fn repo_path(owner: &str, repo: &str, suffix: &str) -> String {
    format!("/repos/{}/{}{}", segment(owner), segment(repo), suffix)
}

impl GitHubClient {
    pub fn get_issue(&self, owner: &str, repo: &str, number: u64) -> Result<Value> {
        self.rest(Method::GET, &repo_path(owner, repo, &format!("/issues/{number}")), None)
    }

    pub fn list_issue_events(&self, owner: &str, repo: &str, number: u64, page: u32, per_page: u8) -> Result<Value> {
        self.rest(Method::GET, &paginate(&repo_path(owner, repo, &format!("/issues/{number}/events")), page, per_page), None)
    }

    pub fn list_issue_timeline(&self, owner: &str, repo: &str, number: u64, page: u32, per_page: u8) -> Result<Value> {
        self.rest(Method::GET, &paginate(&repo_path(owner, repo, &format!("/issues/{number}/timeline")), page, per_page), None)
    }

    pub fn add_issue_labels(&self, owner: &str, repo: &str, number: u64, labels: &[String]) -> Result<Value> {
        self.rest(Method::POST, &repo_path(owner, repo, &format!("/issues/{number}/labels")), Some(json!({"labels":labels})))
    }

    pub fn remove_issue_label(&self, owner: &str, repo: &str, number: u64, label: &str) -> Result<Value> {
        self.rest(Method::DELETE, &repo_path(owner, repo, &format!("/issues/{number}/labels/{}", segment(label))), None)
    }

    pub fn add_issue_assignees(&self, owner: &str, repo: &str, number: u64, assignees: &[String]) -> Result<Value> {
        self.rest(Method::POST, &repo_path(owner, repo, &format!("/issues/{number}/assignees")), Some(json!({"assignees":assignees})))
    }

    pub fn remove_issue_assignees(&self, owner: &str, repo: &str, number: u64, assignees: &[String]) -> Result<Value> {
        self.rest(Method::DELETE, &repo_path(owner, repo, &format!("/issues/{number}/assignees")), Some(json!({"assignees":assignees})))
    }

    pub fn lock_issue(&self, owner: &str, repo: &str, number: u64, reason: Option<&str>) -> Result<Value> {
        let body = reason.map(|value| json!({"lock_reason":value})).unwrap_or_else(|| json!({}));
        self.rest(Method::PUT, &repo_path(owner, repo, &format!("/issues/{number}/lock")), Some(body))
    }

    pub fn unlock_issue(&self, owner: &str, repo: &str, number: u64) -> Result<Value> {
        self.rest(Method::DELETE, &repo_path(owner, repo, &format!("/issues/{number}/lock")), None)
    }

    pub fn list_milestones(&self, owner: &str, repo: &str, state: &str, page: u32, per_page: u8) -> Result<Value> {
        let query = format!("?state={}&sort=due_on&direction=asc", segment(state));
        self.rest(Method::GET, &paginate(&format!("{}{}", repo_path(owner, repo, "/milestones"), query), page, per_page), None)
    }

    pub fn create_milestone(&self, owner: &str, repo: &str, title: &str, description: Option<&str>, due_on: Option<&str>) -> Result<Value> {
        let mut body = json!({"title":title});
        if let Some(description) = description { body["description"] = json!(description); }
        if let Some(due_on) = due_on { body["due_on"] = json!(due_on); }
        self.rest(Method::POST, &repo_path(owner, repo, "/milestones"), Some(body))
    }

    pub fn edit_milestone(&self, owner: &str, repo: &str, number: u64, patch: Value) -> Result<Value> {
        self.rest(Method::PATCH, &repo_path(owner, repo, &format!("/milestones/{number}")), Some(patch))
    }

    pub fn delete_milestone(&self, owner: &str, repo: &str, number: u64) -> Result<Value> {
        self.rest(Method::DELETE, &repo_path(owner, repo, &format!("/milestones/{number}")), None)
    }
}

fn paginate(path: &str, page: u32, per_page: u8) -> String {
    let separator = if path.contains('?') { '&' } else { '?' };
    format!("{path}{separator}page={}&per_page={}", page.max(1), per_page.clamp(1, 100))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::one_shot;

    #[test]
    fn create_milestone_uses_github_route_and_json_fields() {
        let (base, receiver, server) = one_shot(r#"{"number":8,"title":"v1"}"#);
        let client = GitHubClient::with_test_api(base).unwrap();
        let result = client.create_milestone("o", "r", "v1", Some("release"), Some("2027-01-01T00:00:00Z")).unwrap();
        assert_eq!(result["number"], 8);
        let request = receiver.recv().unwrap();
        assert!(request.line.starts_with("POST /repos/o/r/milestones "));
        let body: Value = serde_json::from_slice(&request.body).unwrap();
        assert_eq!(body["title"], "v1");
        assert_eq!(body["description"], "release");
        assert_eq!(body["due_on"], "2027-01-01T00:00:00Z");
        server.join().unwrap();
    }

    #[test]
    fn issue_label_route_encodes_label_as_one_segment() {
        assert_eq!(repo_path("org/name", "air repo", &format!("/issues/2/labels/{}", segment("fix/now"))), "/repos/org%2Fname/air%20repo/issues/2/labels/fix%2Fnow");
        assert_eq!(paginate("/milestones?state=all", 0, 200), "/milestones?state=all&page=1&per_page=100");
    }
}
