//! Additional Projects v2 owner resolution, item, and field lifecycle helpers.
//! Field values are passed as GraphQL variables to preserve API validation.

use crate::{client::GitHubClient, error::Result};
use serde_json::{json, Value};

impl GitHubClient {
    /// List a Project v2 owner's projects for either a user or organization login.
    pub fn projects_list_owner(&self, owner_login: &str, first: u8, after: Option<&str>) -> Result<Value> {
        let query = r#"query AirProjectsForOwner($login: String!, $first: Int!, $after: String) {
          user(login: $login) {
            projectsV2(first: $first, after: $after) { nodes { id title number url closed } pageInfo { hasNextPage endCursor } }
          }
          organization(login: $login) {
            projectsV2(first: $first, after: $after) { nodes { id title number url closed } pageInfo { hasNextPage endCursor } }
          }
        }"#;
        self.graphql(query, json!({"login":owner_login,"first":first.clamp(1,100),"after":after}))
    }

    pub fn projects_fields(&self, project_id: &str, first: u8, after: Option<&str>) -> Result<Value> {
        let query = r#"query AirProjectFields($id: ID!, $first: Int!, $after: String) {
          node(id: $id) { ... on ProjectV2 {
            fields(first: $first, after: $after) {
              nodes {
                ... on ProjectV2FieldCommon { id name }
                ... on ProjectV2SingleSelectField { id name options { id name } }
                ... on ProjectV2IterationField { id name configuration { iterations { id title startDate duration } } }
              }
              pageInfo { hasNextPage endCursor }
            }
          } }
        }"#;
        self.graphql(query, json!({"id":project_id,"first":first.clamp(1,100),"after":after}))
    }

    pub fn projects_items(&self, project_id: &str, first: u8, after: Option<&str>) -> Result<Value> {
        let query = r#"query AirProjectItems($id: ID!, $first: Int!, $after: String) {
          node(id: $id) { ... on ProjectV2 {
            items(first: $first, after: $after) {
              nodes { id type content { ... on Issue { number title url } ... on PullRequest { number title url } ... on DraftIssue { title body } } }
              pageInfo { hasNextPage endCursor }
            }
          } }
        }"#;
        self.graphql(query, json!({"id":project_id,"first":first.clamp(1,100),"after":after}))
    }

    pub fn projects_add_item(&self, project_id: &str, content_id: &str) -> Result<Value> {
        let mutation = r#"mutation AirAddProjectItem($input: AddProjectV2ItemByIdInput!) {
          addProjectV2ItemById(input: $input) { item { id type } }
        }"#;
        self.graphql(mutation, json!({"input":{"projectId":project_id,"contentId":content_id}}))
    }

    /// Update a single-select, text, number, date, or iteration field by passing
    /// the matching GraphQL value object (e.g. {"singleSelectOptionId":"..."}) .
    pub fn projects_update_field_value(&self, project_id: &str, item_id: &str, field_id: &str, value: Value) -> Result<Value> {
        let mutation = r#"mutation AirUpdateProjectField($input: UpdateProjectV2ItemFieldValueInput!) {
          updateProjectV2ItemFieldValue(input: $input) { projectV2Item { id } }
        }"#;
        self.graphql(mutation, json!({"input":{"projectId":project_id,"itemId":item_id,"fieldId":field_id,"value":value}}))
    }

    pub fn projects_delete_item(&self, project_id: &str, item_id: &str) -> Result<Value> {
        let mutation = r#"mutation AirDeleteProjectItem($input: DeleteProjectV2ItemInput!) {
          deleteProjectV2Item(input: $input) { deletedItemId }
        }"#;
        self.graphql(mutation, json!({"input":{"projectId":project_id,"itemId":item_id}}))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::one_shot;
    use serde_json::Value;

    #[test]
    fn project_item_mutation_uses_variables_and_does_not_interpolate_ids() {
        let (base, receiver, server) = one_shot(r#"{"data":{"addProjectV2ItemById":{"item":{"id":"PVTI_1","type":"ISSUE"}}}}"#);
        let client = GitHubClient::with_test_api(base).unwrap();
        let result: Value = client.projects_add_item("P_1", "I_1").unwrap();
        assert_eq!(result["addProjectV2ItemById"]["item"]["id"], "PVTI_1");
        let request = receiver.recv().unwrap();
        assert!(request.line.starts_with("POST /graphql "));
        let body: Value = serde_json::from_slice(&request.body).unwrap();
        assert!(body["query"].as_str().unwrap().contains("$input"));
        assert_eq!(body["variables"]["input"]["projectId"], "P_1");
        assert_eq!(body["variables"]["input"]["contentId"], "I_1");
        server.join().unwrap();
    }
}
