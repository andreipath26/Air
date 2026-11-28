//! Local-first GitHub REST and GraphQL client for AIR.
//!
//! The crate exposes request primitives and bounded domain helpers. It never
//! shells out to git; its only subprocess fallback is `gh auth token`.

pub mod auth;
pub mod client;
pub mod error;
pub mod issues;
pub mod policy;
pub mod projects;
pub mod pull_requests;
pub mod repos;
pub mod issue_lifecycle;
pub mod project_lifecycle;
pub mod governance;
pub mod release_deployments;
pub mod capabilities;
pub mod stdio;

pub use auth::{AuthToken, TokenSource};
pub use client::GitHubClient;
pub use error::{ApiError, Result};
pub use policy::{MutationPolicy, Scope, ScopeSnapshot};
pub use release_deployments::PackageOwner;

#[cfg(test)]
mod test_support;
pub mod actions_security;
pub mod collab;
pub mod copilot_bridge;
