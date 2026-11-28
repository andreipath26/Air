use std::fmt;

/// Errors returned by transport, authorization policy, and GitHub API calls.
#[derive(Debug)]
pub enum ApiError {
    MissingToken,
    InvalidPath,
    ReadOnly,
    MissingScope(&'static str),
    Transport(reqwest::Error),
    Api { status: u16, message: String },
    GraphQl(String),
    Decode(serde_json::Error),
    GhCli(String),
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingToken => write!(f, "no GitHub token found in environment or gh auth"),
            Self::InvalidPath => write!(f, "API path must be a relative GitHub API path"),
            Self::ReadOnly => write!(f, "GitHub client is configured read-only"),
            Self::MissingScope(scope) => write!(f, "GitHub token does not expose required scope: {scope}"),
            Self::Transport(error) => write!(f, "GitHub transport failed: {error}"),
            Self::Api { status, message } => write!(f, "GitHub API returned HTTP {status}: {message}"),
            Self::GraphQl(message) => write!(f, "GitHub GraphQL returned errors: {message}"),
            Self::Decode(error) => write!(f, "GitHub response could not be decoded: {error}"),
            Self::GhCli(message) => write!(f, "could not obtain token from gh: {message}"),
        }
    }
}

impl std::error::Error for ApiError {}
impl From<reqwest::Error> for ApiError {
    fn from(value: reqwest::Error) -> Self { Self::Transport(value) }
}
impl From<serde_json::Error> for ApiError {
    fn from(value: serde_json::Error) -> Self { Self::Decode(value) }
}

pub type Result<T> = std::result::Result<T, ApiError>;
