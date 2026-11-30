//! GitHub collaboration and social API helpers.
//!
//! This module is intentionally additive: it uses the shared GitHubClient
//! transport and does not own credentials, retry policy, or HTTP construction.
//! Mutations are sent through the same client so its read-only policy applies.

use crate::client::GitHubClient;
use crate::error::Result;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

const API_PAGE_SIZE: u8 = 100;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GistFile {
    pub filename: Option<String>,
    #[serde(rename = "type")]
    pub type_: Option<String>,
    pub language: Option<String>,
    pub raw_url: Option<String>,
    pub size: Option<u64>,
    pub content: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Gist {
    pub id: String,
    pub description: Option<String>,
    pub public: bool,
    pub html_url: String,
    pub files: std::collections::BTreeMap<String, GistFile>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub comments: Option<u64>,
    pub owner: Option<GitHubUser>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GitHubUser {
    pub login: String,
    pub id: u64,
    pub name: Option<String>,
    pub email: Option<String>,
    pub avatar_url: Option<String>,
    pub html_url: Option<String>,
    pub bio: Option<String>,
    pub company: Option<String>,
    pub location: Option<String>,
    pub public_repos: Option<u64>,
    pub public_gists: Option<u64>,
    pub followers: Option<u64>,
    pub following: Option<u64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Notification {
    pub id: String,
    pub unread: bool,
    pub reason: Option<String>,
    pub updated_at: String,
    pub last_read_at: Option<String>,
    pub subject: NotificationSubject,
    pub repository: NotificationRepository,
    pub url: Option<String>,
    pub subscription_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NotificationSubject {
    pub title: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub url: Option<String>,
    pub latest_comment_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NotificationRepository {
    pub id: u64,
    pub name: String,
    pub full_name: String,
    pub html_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Organization {
    pub login: String,
    pub id: u64,
    pub description: Option<String>,
    pub name: Option<String>,
    pub html_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Team {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub privacy: Option<String>,
    pub html_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct StarredRepository {
    pub id: u64,
    pub name: String,
    pub full_name: String,
    pub html_url: Option<String>,
    pub description: Option<String>,
    pub stargazers_count: Option<u64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GistComment {
    pub id: u64,
    pub body: String,
    pub user: Option<GitHubUser>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscussionCategory {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub is_answerable: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Discussion {
    pub id: String,
    pub number: u64,
    pub title: String,
    pub body: String,
    pub url: String,
    pub created_at: String,
    pub updated_at: String,
    pub answer: Option<DiscussionComment>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscussionComment {
    pub id: String,
    pub body: String,
    pub url: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct CategoriesData {
    repository: Option<CategoriesConnection>,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct CategoriesConnection {
    discussion_categories: NodeConnection<DiscussionCategory>,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct DiscussionsData {
    repository: Option<DiscussionsRepository>,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct DiscussionsRepository {
    discussions: NodeConnection<Discussion>,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct NodeConnection<T> {
    nodes: Vec<T>,
    page_info: PageInfo,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct PageInfo {
    has_next_page: bool,
    end_cursor: Option<String>,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct DiscussionMutationData {
    create_discussion: Option<DiscussionPayload>,
    add_discussion_comment: Option<DiscussionCommentPayload>,
    mark_discussion_comment_as_answer: Option<DiscussionPayload>,
    unmark_discussion_comment_as_answer: Option<DiscussionPayload>,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct DiscussionPayload {
    discussion: Discussion,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct DiscussionCommentPayload {
    comment: DiscussionComment,
}

#[derive(Debug, Clone, Serialize)]
pub struct NewGist {
    pub description: String,
    pub public: bool,
    pub files: std::collections::BTreeMap<String, NewGistFile>,
}
#[derive(Debug, Clone, Serialize)]
pub struct NewGistFile {
    pub content: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct EditGist {
    pub description: Option<String>,
    pub files: Option<std::collections::BTreeMap<String, Option<NewGistFile>>>,
}
#[derive(Debug, Clone, Serialize)]
pub struct NewDiscussion {
    pub repository_id: String,
    pub category_id: String,
    pub title: String,
    pub body: String,
}

/// GitHub Discussions use GraphQL; REST methods below use the shared client.
///
/// Pagination parameters are capped to GitHub's supported page size. A cursor
/// is passed through verbatim as a GraphQL variable, never interpolated into a query.
impl GitHubClient {
    pub fn discussion_categories(
        &self,
        owner: &str,
        repo: &str,
    ) -> Result<Vec<DiscussionCategory>> {
        let query = r#"query AirDiscussionCategories($owner: String!, $repo: String!) {
          repository(owner: $owner, name: $repo) {
            discussionCategories(first: 100) {
              nodes { id name slug description isAnswerable }
            }
          }
        }"#;
        let response: CategoriesData =
            self.graphql(query, json!({ "owner": owner, "repo": repo }))?;
        Ok(response
            .repository
            .map(|r| r.discussion_categories.nodes)
            .unwrap_or_default())
    }

    pub fn list_discussions(
        &self,
        owner: &str,
        repo: &str,
        category_id: Option<&str>,
        first: u8,
        after: Option<&str>,
    ) -> Result<(Vec<Discussion>, Option<String>)> {
        let first = first.clamp(1, API_PAGE_SIZE);
        let query = r#"query AirDiscussions($owner: String!, $repo: String!, $first: Int!, $after: String, $categoryId: ID) {
          repository(owner: $owner, name: $repo) {
            discussions(first: $first, after: $after, categoryId: $categoryId, orderBy: {field: UPDATED_AT, direction: DESC}) {
              nodes {
                id number title body url createdAt updatedAt
                answer { id body url createdAt updatedAt }
              }
              pageInfo { hasNextPage endCursor }
            }
          }
        }"#;
        let response: DiscussionsData = self.graphql(
            query,
            json!({
                "owner": owner,
                "repo": repo,
                "first": first,
                "after": after,
                "categoryId": category_id
            }),
        )?;
        let Some(repository) = response.repository else {
            return Ok((Vec::new(), None));
        };
        let connection = repository.discussions;
        let cursor = if connection.page_info.has_next_page {
            connection.page_info.end_cursor
        } else {
            None
        };
        Ok((connection.nodes, cursor))
    }

    pub fn create_discussion(&self, input: &NewDiscussion) -> Result<Option<Discussion>> {
        let mutation = r#"mutation AirCreateDiscussion($input: CreateDiscussionInput!) {
          createDiscussion(input: $input) { discussion {
            id number title body url createdAt updatedAt
            answer { id body url createdAt updatedAt }
          } }
        }"#;
        let response: DiscussionMutationData = self.graphql(
            mutation,
            json!({ "input": {
                "repositoryId": input.repository_id,
                "categoryId": input.category_id,
                "title": input.title,
                "body": input.body
            }}),
        )?;
        Ok(response.create_discussion.map(|payload| payload.discussion))
    }

    pub fn reply_to_discussion(
        &self,
        discussion_id: &str,
        body: &str,
    ) -> Result<Option<DiscussionComment>> {
        let mutation = r#"mutation AirReplyToDiscussion($input: AddDiscussionCommentInput!) {
          addDiscussionComment(input: $input) { comment { id body url createdAt updatedAt } }
        }"#;
        let response: DiscussionMutationData = self.graphql(
            mutation,
            json!({ "input": { "discussionId": discussion_id, "body": body } }),
        )?;
        Ok(response
            .add_discussion_comment
            .map(|payload| payload.comment))
    }

    pub fn mark_discussion_answer(&self, comment_id: &str) -> Result<Option<Discussion>> {
        let mutation = r#"mutation AirMarkDiscussionAnswer($input: MarkDiscussionCommentAsAnswerInput!) {
          markDiscussionCommentAsAnswer(input: $input) {
            discussion { id number title body url createdAt updatedAt answer { id body url createdAt updatedAt } }
          }
        }"#;
        let response: DiscussionMutationData =
            self.graphql(mutation, json!({ "input": { "id": comment_id } }))?;
        Ok(response
            .mark_discussion_comment_as_answer
            .map(|payload| payload.discussion))
    }

    pub fn unmark_discussion_answer(&self, comment_id: &str) -> Result<Option<Discussion>> {
        let mutation = r#"mutation AirUnmarkDiscussionAnswer($input: UnmarkDiscussionCommentAsAnswerInput!) {
          unmarkDiscussionCommentAsAnswer(input: $input) {
            discussion { id number title body url createdAt updatedAt answer { id body url createdAt updatedAt } }
          }
        }"#;
        let response: DiscussionMutationData =
            self.graphql(mutation, json!({ "input": { "id": comment_id } }))?;
        Ok(response
            .unmark_discussion_comment_as_answer
            .map(|payload| payload.discussion))
    }

    pub fn create_gist(&self, gist: &NewGist) -> Result<Gist> {
        self.rest(Method::POST, "/gists", Some(json!(gist)))
    }

    pub fn get_gist(&self, gist_id: &str) -> Result<Gist> {
        self.rest(Method::GET, &format!("/gists/{}", segment(gist_id)), None)
    }

    pub fn list_gists(&self, username: Option<&str>, page: u32, per_page: u8) -> Result<Vec<Gist>> {
        let path = match username {
            Some(user) => format!("/users/{}/gists", segment(user)),
            None => "/gists".to_owned(),
        };
        self.rest(Method::GET, &with_pagination(&path, page, per_page), None)
    }

    pub fn edit_gist(&self, gist_id: &str, edit: &EditGist) -> Result<Gist> {
        self.rest(
            Method::PATCH,
            &format!("/gists/{}", segment(gist_id)),
            Some(json!(edit)),
        )
    }

    pub fn delete_gist(&self, gist_id: &str) -> Result<Value> {
        self.rest(
            Method::DELETE,
            &format!("/gists/{}", segment(gist_id)),
            None,
        )
    }

    pub fn fork_gist(&self, gist_id: &str) -> Result<Gist> {
        self.rest(
            Method::POST,
            &format!("/gists/{}/forks", segment(gist_id)),
            Some(json!({})),
        )
    }

    pub fn gist_comments(
        &self,
        gist_id: &str,
        page: u32,
        per_page: u8,
    ) -> Result<Vec<GistComment>> {
        let path = format!("/gists/{}/comments", segment(gist_id));
        self.rest(Method::GET, &with_pagination(&path, page, per_page), None)
    }

    pub fn create_gist_comment(&self, gist_id: &str, body: &str) -> Result<GistComment> {
        self.rest(
            Method::POST,
            &format!("/gists/{}/comments", segment(gist_id)),
            Some(json!({ "body": body })),
        )
    }

    pub fn edit_gist_comment(
        &self,
        gist_id: &str,
        comment_id: u64,
        body: &str,
    ) -> Result<GistComment> {
        self.rest(
            Method::PATCH,
            &format!("/gists/{}/comments/{}", segment(gist_id), comment_id),
            Some(json!({ "body": body })),
        )
    }

    pub fn delete_gist_comment(&self, gist_id: &str, comment_id: u64) -> Result<Value> {
        self.rest(
            Method::DELETE,
            &format!("/gists/{}/comments/{}", segment(gist_id), comment_id),
            None,
        )
    }

    pub fn notifications(&self, all: bool, participating: bool) -> Result<Vec<Notification>> {
        let path = format!(
            "/notifications?all={}&participating={}&per_page={}",
            all, participating, API_PAGE_SIZE
        );
        self.rest(Method::GET, &path, None)
    }

    pub fn mark_notification_read(&self, thread_id: &str) -> Result<Value> {
        self.rest(
            Method::PATCH,
            &format!("/notifications/threads/{}", segment(thread_id)),
            Some(json!({})),
        )
    }

    pub fn mark_notifications_read(&self, last_read_at: Option<&str>) -> Result<Value> {
        self.rest(
            Method::PUT,
            "/notifications",
            Some(json!({ "last_read_at": last_read_at })),
        )
    }

    pub fn notification_subscription(&self, thread_id: &str) -> Result<Value> {
        self.rest(
            Method::GET,
            &format!("/notifications/threads/{}/subscription", segment(thread_id)),
            None,
        )
    }

    pub fn set_notification_subscription(
        &self,
        thread_id: &str,
        subscribed: bool,
        ignored: bool,
    ) -> Result<Value> {
        self.rest(
            Method::PUT,
            &format!("/notifications/threads/{}/subscription", segment(thread_id)),
            Some(json!({ "subscribed": subscribed, "ignored": ignored })),
        )
    }

    pub fn delete_notification_subscription(&self, thread_id: &str) -> Result<Value> {
        self.rest(
            Method::DELETE,
            &format!("/notifications/threads/{}/subscription", segment(thread_id)),
            None,
        )
    }

    pub fn current_user(&self) -> Result<GitHubUser> {
        self.rest(Method::GET, "/user", None)
    }

    pub fn user(&self, username: &str) -> Result<GitHubUser> {
        self.rest(Method::GET, &format!("/users/{}", segment(username)), None)
    }

    pub fn current_user_ssh_keys(&self) -> Result<Vec<Value>> {
        self.rest(Method::GET, "/user/keys", None)
    }

    pub fn current_user_gpg_keys(&self) -> Result<Vec<Value>> {
        self.rest(Method::GET, "/user/gpg_keys", None)
    }

    pub fn user_organizations(&self, page: u32, per_page: u8) -> Result<Vec<Organization>> {
        self.rest(
            Method::GET,
            &with_pagination("/user/orgs", page, per_page),
            None,
        )
    }

    pub fn organization(&self, org: &str) -> Result<Organization> {
        self.rest(Method::GET, &format!("/orgs/{}", segment(org)), None)
    }

    pub fn organization_membership(&self, org: &str) -> Result<Value> {
        self.rest(
            Method::GET,
            &format!("/user/memberships/orgs/{}", segment(org)),
            None,
        )
    }

    pub fn organization_teams(&self, org: &str, page: u32, per_page: u8) -> Result<Vec<Team>> {
        self.rest(
            Method::GET,
            &with_pagination(&format!("/orgs/{}/teams", segment(org)), page, per_page),
            None,
        )
    }

    pub fn team_members(
        &self,
        org: &str,
        team_slug: &str,
        page: u32,
        per_page: u8,
    ) -> Result<Vec<GitHubUser>> {
        self.rest(
            Method::GET,
            &with_pagination(
                &format!(
                    "/orgs/{}/teams/{}/members",
                    segment(org),
                    segment(team_slug)
                ),
                page,
                per_page,
            ),
            None,
        )
    }

    pub fn team_repositories(
        &self,
        org: &str,
        team_slug: &str,
        page: u32,
        per_page: u8,
    ) -> Result<Vec<StarredRepository>> {
        self.rest(
            Method::GET,
            &with_pagination(
                &format!("/orgs/{}/teams/{}/repos", segment(org), segment(team_slug)),
                page,
                per_page,
            ),
            None,
        )
    }

    pub fn user_starred_repositories(
        &self,
        username: Option<&str>,
        page: u32,
        per_page: u8,
    ) -> Result<Vec<StarredRepository>> {
        let path = match username {
            Some(user) => format!("/users/{}/starred", segment(user)),
            None => "/user/starred".to_owned(),
        };
        self.rest(Method::GET, &with_pagination(&path, page, per_page), None)
    }

    pub fn repository_stargazers(
        &self,
        owner: &str,
        repo: &str,
        page: u32,
        per_page: u8,
    ) -> Result<Vec<GitHubUser>> {
        self.rest(
            Method::GET,
            &with_pagination(
                &format!("/repos/{}/{}/stargazers", segment(owner), segment(repo)),
                page,
                per_page,
            ),
            None,
        )
    }

    pub fn user_public_events(
        &self,
        username: &str,
        page: u32,
        per_page: u8,
    ) -> Result<Vec<Value>> {
        self.rest(
            Method::GET,
            &with_pagination(
                &format!("/users/{}/events/public", segment(username)),
                page,
                per_page,
            ),
            None,
        )
    }
}

fn with_pagination(path: &str, page: u32, per_page: u8) -> String {
    let page = page.max(1);
    let per_page = per_page.clamp(1, API_PAGE_SIZE);
    format!("{path}?page={page}&per_page={per_page}")
}

/// Percent-encode a single path component so caller-provided names cannot add
/// path segments or query parameters.
fn segment(value: &str) -> String {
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

    #[test]
    fn pagination_is_bounded_and_page_is_positive() {
        assert_eq!(
            with_pagination("/gists", 0, 255),
            "/gists?page=1&per_page=100"
        );
        assert_eq!(with_pagination("/gists", 3, 0), "/gists?page=3&per_page=1");
    }

    #[test]
    fn path_components_are_encoded_as_single_segments() {
        assert_eq!(segment("team/name?x=1"), "team%2Fname%3Fx%3D1");
        assert_eq!(segment("name with space"), "name%20with%20space");
        assert_eq!(segment("repo_name"), "repo_name");
    }

    #[test]
    fn graphql_discussion_fields_decode_from_camel_case() {
        let value = serde_json::json!({
            "id": "D_1",
            "number": 1,
            "title": "Example",
            "body": "Body",
            "url": "https://github.com/example/repo/discussions/1",
            "createdAt": "2026-01-01T00:00:00Z",
            "updatedAt": "2026-01-01T00:00:00Z",
            "answer": null
        });
        let discussion: Discussion = serde_json::from_value(value).unwrap();
        assert_eq!(discussion.created_at, "2026-01-01T00:00:00Z");
    }

    #[test]
    fn gist_create_payload_has_multiple_files_and_visibility() {
        let gist = NewGist {
            description: "example".into(),
            public: false,
            files: [
                (
                    "a.txt".into(),
                    NewGistFile {
                        content: "a".into(),
                    },
                ),
                (
                    "b.rs".into(),
                    NewGistFile {
                        content: "b".into(),
                    },
                ),
            ]
            .into_iter()
            .collect(),
        };
        let value = serde_json::to_value(gist).unwrap();
        assert_eq!(value["public"], false);
        assert_eq!(value["files"]["a.txt"]["content"], "a");
        assert_eq!(value["files"]["b.rs"]["content"], "b");
    }
}
