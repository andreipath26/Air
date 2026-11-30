use crate::{client::GitHubClient, error::Result, policy::Scope};
use serde_json::{json, Value};

impl GitHubClient {
    pub fn projects_list(&self, owner_login: &str, first: u8) -> Result<Value> {
        let query = r#"query($login: String!, $first: Int!) {
          user(login: $login) { projectsV2(first: $first) { nodes { id title number url closed } } }
        }"#;
        self.graphql(
            query,
            json!({"login":owner_login,"first":first.clamp(1,100)}),
        )
    }
    pub fn projects_get(&self, project_id: &str) -> Result<Value> {
        let query = r#"query($id: ID!) { node(id: $id) { ... on ProjectV2 { id title number url closed fields(first: 100) { nodes { ... on ProjectV2FieldCommon { id name } } } } } }"#;
        self.graphql(query, json!({"id":project_id}))
    }
    pub fn projects_write(&self, project_id: &str, title: &str) -> Result<Value> {
        let query = r#"mutation($input: UpdateProjectV2Input!) { updateProjectV2(input: $input) { projectV2 { id title } } }"#;
        self.graphql(
            query,
            json!({"input":{"projectId":project_id,"title":title}}),
        )
    }
    pub fn projects_scope_visible(&self) -> bool {
        self.toolset_available(Scope::Project)
    }
}
