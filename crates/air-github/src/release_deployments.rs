//! Release assets, package versions, deployments, and environment lifecycle operations.

use crate::{client::GitHubClient, error::Result};
use reqwest::Method;
use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PackageOwner<'a> {
    User(&'a str),
    Organization(&'a str),
}
impl PackageOwner<'_> {
    fn collection_path(self, package_type: &str, package_name: &str) -> String {
        let (prefix, owner) = match self {
            Self::User(name) => ("users", name),
            Self::Organization(name) => ("orgs", name),
        };
        format!("/{prefix}/{}/packages/{}/{}", segment(owner), segment(package_type), segment(package_name))
    }
}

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
fn pagination(path: &str, page: u32, per_page: u8) -> String {
    let separator = if path.contains('?') { '&' } else { '?' };
    format!("{path}{separator}page={}&per_page={}", page.max(1), per_page.clamp(1, 100))
}

impl GitHubClient {
    pub fn list_release_assets(&self, owner: &str, repo_name: &str, release_id: u64, page: u32, per_page: u8) -> Result<Value> {
        self.rest(Method::GET, &pagination(&repo(owner, repo_name, &format!("/releases/{release_id}/assets")), page, per_page), None)
    }
    pub fn get_release_asset(&self, owner: &str, repo_name: &str, asset_id: u64) -> Result<Value> {
        self.rest(Method::GET, &repo(owner, repo_name, &format!("/releases/assets/{asset_id}")), None)
    }
    pub fn delete_release_asset(&self, owner: &str, repo_name: &str, asset_id: u64) -> Result<Value> {
        self.rest(Method::DELETE, &repo(owner, repo_name, &format!("/releases/assets/{asset_id}")), None)
    }

    pub fn list_package_versions(&self, owner: PackageOwner<'_>, package_type: &str, package_name: &str, page: u32, per_page: u8) -> Result<Value> {
        self.rest(Method::GET, &pagination(&format!("{}/versions", owner.collection_path(package_type, package_name)), page, per_page), None)
    }
    pub fn get_package_version(&self, owner: PackageOwner<'_>, package_type: &str, package_name: &str, version_id: u64) -> Result<Value> {
        self.rest(Method::GET, &format!("{}/versions/{version_id}", owner.collection_path(package_type, package_name)), None)
    }
    pub fn delete_package_version(&self, owner: PackageOwner<'_>, package_type: &str, package_name: &str, version_id: u64) -> Result<Value> {
        self.rest(Method::DELETE, &format!("{}/versions/{version_id}", owner.collection_path(package_type, package_name)), None)
    }
    pub fn restore_package_version(&self, owner: PackageOwner<'_>, package_type: &str, package_name: &str, version_id: u64) -> Result<Value> {
        self.rest(Method::POST, &format!("{}/versions/{version_id}/restore", owner.collection_path(package_type, package_name)), Some(json!({})))
    }

    pub fn list_environments(&self, owner: &str, repo_name: &str, page: u32, per_page: u8) -> Result<Value> {
        self.rest(Method::GET, &pagination(&repo(owner, repo_name, "/environments"), page, per_page), None)
    }
    pub fn get_environment(&self, owner: &str, repo_name: &str, environment: &str) -> Result<Value> {
        self.rest(Method::GET, &repo(owner, repo_name, &format!("/environments/{}", segment(environment))), None)
    }
    pub fn create_or_update_environment(&self, owner: &str, repo_name: &str, environment: &str, settings: Value) -> Result<Value> {
        self.rest(Method::PUT, &repo(owner, repo_name, &format!("/environments/{}", segment(environment))), Some(settings))
    }
    pub fn delete_environment(&self, owner: &str, repo_name: &str, environment: &str) -> Result<Value> {
        self.rest(Method::DELETE, &repo(owner, repo_name, &format!("/environments/{}", segment(environment))), None)
    }
    pub fn deployment_status_history(&self, owner: &str, repo_name: &str, deployment_id: u64, page: u32, per_page: u8) -> Result<Value> {
        self.rest(Method::GET, &pagination(&repo(owner, repo_name, &format!("/deployments/{deployment_id}/statuses")), page, per_page), None)
    }
    pub fn list_environment_deployment_branch_policies(&self, owner: &str, repo_name: &str, environment: &str) -> Result<Value> {
        self.rest(Method::GET, &repo(owner, repo_name, &format!("/environments/{}/deployment-branch-policies", segment(environment))), None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::one_shot;

    #[test]
    fn package_version_delete_uses_encoded_owner_and_package_segments() {
        let (base, receiver, server) = one_shot("{}");
        let client = GitHubClient::with_test_api(base).unwrap();
        let _: Value = client.delete_package_version(PackageOwner::Organization("team/org"), "container", "my image", 23).unwrap();
        let request = receiver.recv().unwrap();
        assert!(request.line.starts_with("DELETE /orgs/team%2Forg/packages/container/my%20image/versions/23 "));
        server.join().unwrap();
    }

    #[test]
    fn environment_update_sends_settings_to_the_environment_endpoint() {
        let (base, receiver, server) = one_shot(r#"{"name":"production"}"#);
        let client = GitHubClient::with_test_api(base).unwrap();
        let response = client.create_or_update_environment("org", "repo", "production", json!({"wait_timer":5})).unwrap();
        assert_eq!(response["name"], "production");
        let request = receiver.recv().unwrap();
        assert!(request.line.starts_with("PUT /repos/org/repo/environments/production "));
        let body: Value = serde_json::from_slice(&request.body).unwrap();
        assert_eq!(body["wait_timer"], 5);
        server.join().unwrap();
    }

    #[test]
    fn package_owner_path_cannot_add_query_or_path_segments() {
        assert_eq!(PackageOwner::User("name/x").collection_path("container", "pkg ?"), "/users/name%2Fx/packages/container/pkg%20%3F");
    }

    #[test]
    fn release_asset_upload_rejects_invalid_headers_before_network() {
        let client = GitHubClient::with_test_api("http://127.0.0.1:1".into()).unwrap();
        let error = client.upload_release_asset_bytes("o", "r", 1, "asset.bin", "bad\\nmime", b"x").unwrap_err();
        assert!(matches!(error, crate::ApiError::InvalidInput(_)));
    }
}

