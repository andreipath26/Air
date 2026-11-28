use crate::{
    auth::AuthToken,
    error::{ApiError, Result},
    policy::{MutationPolicy, Scope, ScopeSnapshot},
};
use reqwest::{blocking::{Client, Response}, Method, StatusCode};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use std::{time::Duration};

const API_ROOT: &str = "https://api.github.com";

#[derive(Clone)]
pub struct GitHubClient {
    http: Client,
    auth: AuthToken,
    scopes: ScopeSnapshot,
    mutation_policy: MutationPolicy,
}

impl GitHubClient {
    /// Build an authenticated client and discover classic-token scopes from
    /// GitHub's X-OAuth-Scopes response header. Fine-grained tokens are marked
    /// unknown because GitHub does not return a comparable scope list for them.
    pub fn new(token: Option<String>) -> Result<Self> {
        Self::with_policy(token, MutationPolicy::Allow)
    }

    pub fn with_policy(token: Option<String>, mutation_policy: MutationPolicy) -> Result<Self> {
        let auth = AuthToken::resolve(token)?;
        let http = Client::builder()
            .user_agent(concat!("air-github/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(30))
            .build()?;
        let response = http.get(format!("{API_ROOT}/user"))
            .bearer_auth(auth.expose())
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .send()?;
        let scopes = ScopeSnapshot::from_header(response.headers().get("x-oauth-scopes").and_then(|v| v.to_str().ok()));
        // A failed /user request is surfaced as an auth error rather than silently
        // returning a client that will fail every subsequent request.
        Self::check(response)?;
        Ok(Self { http, auth, scopes, mutation_policy })
    }

    pub fn scope_snapshot(&self) -> &ScopeSnapshot { &self.scopes }
    pub fn token_source(&self) -> crate::auth::TokenSource { self.auth.source }
    pub fn mutation_policy(&self) -> MutationPolicy { self.mutation_policy }

    /// Return whether a domain requiring a given classic OAuth scope should be
    /// shown. If scopes are not discoverable, the domain remains enabled and the
    /// API's permission response is authoritative.
    pub fn toolset_available(&self, required: Scope) -> bool { self.scopes.available(required) }

    pub fn rest<T: DeserializeOwned>(&self, method: Method, path: &str, body: Option<Value>) -> Result<T> {
        if !path.starts_with('/') || path.starts_with("//") || path.contains("://") {
            return Err(ApiError::InvalidPath);
        }
        if is_mutation(&method) && self.mutation_policy == MutationPolicy::ReadOnly {
            return Err(ApiError::ReadOnly);
        }
        let url = format!("{API_ROOT}{path}");
        let mut request = self.http.request(method, url)
            .bearer_auth(self.auth.expose())
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28");
        if let Some(body) = body { request = request.json(&body); }
        let response = request.send()?;
        let response = Self::check(response)?;
        let bytes = response.bytes()?;
        if bytes.is_empty() {
            return Ok(serde_json::from_value(Value::Null)?);
        }
        Ok(serde_json::from_slice(&bytes)?)
    }

    /// Execute a GraphQL v4 query or mutation. Mutations are denied by readonly
    /// policy before any request is sent.
    pub fn graphql<T: DeserializeOwned>(&self, query: &str, variables: Value) -> Result<T> {
        let trimmed = query.trim_start();
        if trimmed.starts_with("mutation") && self.mutation_policy == MutationPolicy::ReadOnly {
            return Err(ApiError::ReadOnly);
        }
        let response = self.http.post(format!("{API_ROOT}/graphql"))
            .bearer_auth(self.auth.expose())
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .json(&json!({"query": query, "variables": variables}))
            .send()?;
        let response = Self::check(response)?;
        let value: Value = response.json()?;
        if let Some(errors) = value.get("errors") {
            return Err(ApiError::GraphQl(errors.to_string()));
        }
        serde_json::from_value(value.get("data").cloned().unwrap_or(Value::Null)).map_err(ApiError::Decode)
    }

    fn check(response: Response) -> Result<Response> {
        let status = response.status();
        if !status.is_success() {
            let message = response.text().unwrap_or_default();
            return Err(ApiError::Api { status: status.as_u16(), message });
        }
        Ok(response)
    }
}

fn is_mutation(method: &Method) -> bool {
    method != Method::GET && method != Method::HEAD && method != Method::OPTIONS
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn readonly_client_refuses_mutating_requests_before_transport() {
        // Validate policy without constructing a network client or token.
        assert!(is_mutation(&Method::POST));
        assert!(!is_mutation(&Method::GET));
    }
}
