//! Stable repository and organization governance lifecycles.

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

fn repo(owner: &str, name: &str, suffix: &str) -> String {
    format!("/repos/{}/{}{}", segment(owner), segment(name), suffix)
}

impl GitHubClient {
    pub fn get_branch_protection(&self, owner: &str, repo_name: &str, branch: &str) -> Result<Value> {
        self.rest(Method::GET, &repo(owner, repo_name, &format!("/branches/{}/protection", segment(branch))), None)
    }

    /// Replace branch protection settings with GitHub's accepted protection object.
    pub fn update_branch_protection(&self, owner: &str, repo_name: &str, branch: &str, settings: Value) -> Result<Value> {
        self.rest(Method::PUT, &repo(owner, repo_name, &format!("/branches/{}/protection", segment(branch))), Some(settings))
    }

    pub fn delete_branch_protection(&self, owner: &str, repo_name: &str, branch: &str) -> Result<Value> {
        self.rest(Method::DELETE, &repo(owner, repo_name, &format!("/branches/{}/protection", segment(branch))), None)
    }

    pub fn get_repository_ruleset(&self, owner: &str, repo_name: &str, ruleset_id: u64) -> Result<Value> {
        self.rest(Method::GET, &repo(owner, repo_name, &format!("/rulesets/{ruleset_id}")), None)
    }

    pub fn update_repository_ruleset(&self, owner: &str, repo_name: &str, ruleset_id: u64, patch: Value) -> Result<Value> {
        self.rest(Method::PUT, &repo(owner, repo_name, &format!("/rulesets/{ruleset_id}")), Some(patch))
    }

    pub fn delete_repository_ruleset(&self, owner: &str, repo_name: &str, ruleset_id: u64) -> Result<Value> {
        self.rest(Method::DELETE, &repo(owner, repo_name, &format!("/rulesets/{ruleset_id}")), None)
    }

    pub fn list_organization_rulesets(&self, org: &str, page: u32, per_page: u8) -> Result<Value> {
        self.rest(Method::GET, &paginate(&format!("/orgs/{}/rulesets", segment(org)), page, per_page), None)
    }

    pub fn create_organization_ruleset(&self, org: &str, ruleset: Value) -> Result<Value> {
        self.rest(Method::POST, &format!("/orgs/{}/rulesets", segment(org)), Some(ruleset))
    }

    pub fn get_organization_ruleset(&self, org: &str, ruleset_id: u64) -> Result<Value> {
        self.rest(Method::GET, &format!("/orgs/{}/rulesets/{ruleset_id}", segment(org)), None)
    }

    pub fn update_organization_ruleset(&self, org: &str, ruleset_id: u64, patch: Value) -> Result<Value> {
        self.rest(Method::PUT, &format!("/orgs/{}/rulesets/{ruleset_id}", segment(org)), Some(patch))
    }

    pub fn delete_organization_ruleset(&self, org: &str, ruleset_id: u64) -> Result<Value> {
        self.rest(Method::DELETE, &format!("/orgs/{}/rulesets/{ruleset_id}", segment(org)), None)
    }

    pub fn get_deploy_key(&self, owner: &str, repo_name: &str, key_id: u64) -> Result<Value> {
        self.rest(Method::GET, &repo(owner, repo_name, &format!("/keys/{key_id}")), None)
    }

    pub fn create_deploy_key(&self, owner: &str, repo_name: &str, title: &str, key: &str, read_only: bool) -> Result<Value> {
        self.rest(Method::POST, &repo(owner, repo_name, "/keys"), Some(json!({"title":title,"key":key,"read_only":read_only})))
    }

    pub fn delete_deploy_key(&self, owner: &str, repo_name: &str, key_id: u64) -> Result<Value> {
        self.rest(Method::DELETE, &repo(owner, repo_name, &format!("/keys/{key_id}")), None)
    }

    pub fn set_repository_custom_properties(&self, owner: &str, repo_name: &str, properties: Vec<(String, Value)>) -> Result<Value> {
        let properties = properties.into_iter().map(|(property_name, value)| json!({"property_name":property_name,"value":value})).collect::<Vec<_>>();
        self.rest(Method::PATCH, &repo(owner, repo_name, "/properties/values"), Some(json!(properties)))
    }
}

fn paginate(path: &str, page: u32, per_page: u8) -> String {
    format!("{path}?page={}&per_page={}", page.max(1), per_page.clamp(1, 100))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::one_shot;

    #[test]
    fn branch_protection_put_encodes_branch_and_sends_settings() {
        let (base, receiver, server) = one_shot(r#"{"url":"ok"}"#);
        let client = GitHubClient::with_test_api(base).unwrap();
        let response = client.update_branch_protection("org", "repo", "release/1", json!({"required_status_checks":null,"enforce_admins":true})).unwrap();
        assert_eq!(response["url"], "ok");
        let request = receiver.recv().unwrap();
        assert!(request.line.starts_with("PUT /repos/org/repo/branches/release%2F1/protection "));
        let body: Value = serde_json::from_slice(&request.body).unwrap();
        assert_eq!(body["enforce_admins"], true);
        server.join().unwrap();
    }

    #[test]
    fn ruleset_delete_uses_repository_lifecycle_route() {
        let (base, receiver, server) = one_shot("{}");
        let client = GitHubClient::with_test_api(base).unwrap();
        let _: Value = client.delete_repository_ruleset("org", "repo", 42).unwrap();
        let request = receiver.recv().unwrap();
        assert!(request.line.starts_with("DELETE /repos/org/repo/rulesets/42 "));
        server.join().unwrap();
    }
}
