use crate::error::{ApiError, Result};
use std::{fmt, process::Command};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TokenSource {
    GithubToken,
    PersonalAccessToken,
    GhCli,
}

/// Secret token wrapper. Its Debug representation never reveals the token.
#[derive(Clone)]
pub struct AuthToken {
    token: String,
    pub source: TokenSource,
}

impl fmt::Debug for AuthToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AuthToken")
            .field("token", &"[REDACTED]")
            .field("source", &self.source)
            .finish()
    }
}

impl AuthToken {
    pub fn resolve(explicit: Option<String>) -> Result<Self> {
        if let Some(token) = explicit.filter(|value| !value.trim().is_empty()) {
            return Ok(Self {
                token: token.trim().to_owned(),
                source: TokenSource::GithubToken,
            });
        }
        for (name, source) in [
            ("GITHUB_TOKEN", TokenSource::GithubToken),
            (
                "GITHUB_PERSONAL_ACCESS_TOKEN",
                TokenSource::PersonalAccessToken,
            ),
        ] {
            if let Ok(token) = std::env::var(name) {
                if !token.trim().is_empty() {
                    return Ok(Self {
                        token: token.trim().to_owned(),
                        source,
                    });
                }
            }
        }
        let output = Command::new("gh")
            .args(["auth", "token"])
            .output()
            .map_err(|error| ApiError::GhCli(error.to_string()))?;
        if !output.status.success() {
            return Err(ApiError::GhCli(
                String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            ));
        }
        let token = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if token.is_empty() {
            return Err(ApiError::MissingToken);
        }
        Ok(Self {
            token,
            source: TokenSource::GhCli,
        })
    }

    pub(crate) fn expose(&self) -> &str {
        &self.token
    }
}
