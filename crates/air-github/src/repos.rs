use crate::{client::GitHubClient, error::Result, policy::Scope};
use reqwest::Method;
use serde_json::{json, Value};

impl GitHubClient {
    pub fn get_repository(&self, owner: &str, repo: &str) -> Result<Value> {
        self.rest(Method::GET, &format!("/repos/{owner}/{repo}"), None)
    }
    pub fn create_repository(
        &self,
        name: &str,
        private: bool,
        description: Option<&str>,
    ) -> Result<Value> {
        let mut body = json!({"name": name, "private": private});
        if let Some(value) = description {
            body["description"] = json!(value);
        }
        self.rest(Method::POST, "/user/repos", Some(body))
    }
    pub fn fork_repository(&self, owner: &str, repo: &str) -> Result<Value> {
        self.rest(
            Method::POST,
            &format!("/repos/{owner}/{repo}/forks"),
            Some(json!({})),
        )
    }
    pub fn list_branches(&self, owner: &str, repo: &str, per_page: u8) -> Result<Value> {
        self.rest(
            Method::GET,
            &format!(
                "/repos/{owner}/{repo}/branches?per_page={}",
                per_page.clamp(1, 100)
            ),
            None,
        )
    }
    pub fn create_ref(&self, owner: &str, repo: &str, branch: &str, sha: &str) -> Result<Value> {
        self.rest(
            Method::POST,
            &format!("/repos/{owner}/{repo}/git/refs"),
            Some(json!({"ref":format!("refs/heads/{branch}"),"sha":sha})),
        )
    }
    pub fn inspect_tree(
        &self,
        owner: &str,
        repo: &str,
        treeish: &str,
        recursive: bool,
    ) -> Result<Value> {
        let suffix = if recursive { "?recursive=1" } else { "" };
        self.rest(
            Method::GET,
            &format!("/repos/{owner}/{repo}/git/trees/{treeish}{suffix}"),
            None,
        )
    }
    pub fn read_file(&self, owner: &str, repo: &str, path: &str, reference: &str) -> Result<Value> {
        let encoded = path
            .split('/')
            .map(|p| url_encode(p))
            .collect::<Vec<_>>()
            .join("/");
        self.rest(
            Method::GET,
            &format!(
                "/repos/{owner}/{repo}/contents/{encoded}?ref={}",
                url_encode(reference)
            ),
            None,
        )
    }
    pub fn search_repositories(&self, query: &str, per_page: u8) -> Result<Value> {
        self.rest(
            Method::GET,
            &format!(
                "/search/repositories?q={}&per_page={}",
                url_encode(query),
                per_page.clamp(1, 100)
            ),
            None,
        )
    }
    pub fn search_code(&self, query: &str, per_page: u8) -> Result<Value> {
        self.rest(
            Method::GET,
            &format!(
                "/search/code?q={}&per_page={}",
                url_encode(query),
                per_page.clamp(1, 100)
            ),
            None,
        )
    }
    pub fn commit_files_atomically(
        &self,
        owner: &str,
        repo: &str,
        branch: &str,
        expected_head_oid: &str,
        additions: Vec<(String, String)>,
        deletions: Vec<String>,
    ) -> Result<Value> {
        let additions = additions
            .into_iter()
            .map(|(path, contents)| json!({"path":path,"contents":contents}))
            .collect::<Vec<_>>();
        let query = r#"mutation($input: CreateCommitOnBranchInput!) {
          createCommitOnBranch(input: $input) {
            commit { oid url }
          }
        }"#;
        let variables = json!({"input":{
          "branch":{"repositoryNameWithOwner":format!("{owner}/{repo}"),"branchName":branch},
          "expectedHeadOid":expected_head_oid,
          "message":{"headline":"Update files via AIR"},
          "fileChanges":{"additions":additions,"deletions":deletions.into_iter().map(|path|json!({"path":path})).collect::<Vec<_>>()}
        }});
        self.graphql(query, variables)
    }

    pub fn repository_scope_visible(&self) -> bool {
        self.toolset_available(Scope::Repo)
    }
}

fn url_encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}
