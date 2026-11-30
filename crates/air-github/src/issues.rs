use crate::{client::GitHubClient, error::Result};
use reqwest::Method;
use serde_json::{json, Value};

impl GitHubClient {
    pub fn create_issue(
        &self,
        owner: &str,
        repo: &str,
        title: &str,
        body: Option<&str>,
        labels: &[String],
    ) -> Result<Value> {
        let mut value = json!({"title":title,"labels":labels});
        if let Some(body) = body {
            value["body"] = json!(body);
        }
        self.rest(
            Method::POST,
            &format!("/repos/{owner}/{repo}/issues"),
            Some(value),
        )
    }
    pub fn edit_issue(&self, owner: &str, repo: &str, number: u64, patch: Value) -> Result<Value> {
        self.rest(
            Method::PATCH,
            &format!("/repos/{owner}/{repo}/issues/{number}"),
            Some(patch),
        )
    }
    pub fn search_issues(&self, query: &str, per_page: u8) -> Result<Value> {
        self.rest(
            Method::GET,
            &format!(
                "/search/issues?q={}&per_page={}",
                encode(query),
                per_page.clamp(1, 100)
            ),
            None,
        )
    }
    pub fn comment_on_issue(
        &self,
        owner: &str,
        repo: &str,
        number: u64,
        body: &str,
    ) -> Result<Value> {
        self.rest(
            Method::POST,
            &format!("/repos/{owner}/{repo}/issues/{number}/comments"),
            Some(json!({"body":body})),
        )
    }
    pub fn list_labels(&self, owner: &str, repo: &str) -> Result<Value> {
        self.rest(
            Method::GET,
            &format!("/repos/{owner}/{repo}/labels?per_page=100"),
            None,
        )
    }
    pub fn create_label(
        &self,
        owner: &str,
        repo: &str,
        name: &str,
        color: &str,
        description: Option<&str>,
    ) -> Result<Value> {
        let mut body = json!({"name":name,"color":color});
        if let Some(description) = description {
            body["description"] = json!(description);
        }
        self.rest(
            Method::POST,
            &format!("/repos/{owner}/{repo}/labels"),
            Some(body),
        )
    }
    pub fn edit_label(&self, owner: &str, repo: &str, name: &str, patch: Value) -> Result<Value> {
        self.rest(
            Method::PATCH,
            &format!("/repos/{owner}/{repo}/labels/{}", encode(name)),
            Some(patch),
        )
    }
    pub fn delete_label(&self, owner: &str, repo: &str, name: &str) -> Result<Value> {
        self.rest(
            Method::DELETE,
            &format!("/repos/{owner}/{repo}/labels/{}", encode(name)),
            None,
        )
    }
}
fn encode(value: &str) -> String {
    value
        .bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}
