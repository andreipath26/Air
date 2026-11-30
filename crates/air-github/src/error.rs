use std::fmt;

/// Errors returned by transport, authorization policy, and GitHub API calls.
#[derive(Debug)]
pub enum ApiError {
    MissingToken,
    InvalidPath,
    InvalidInput(String),
    Unsupported(String),
    ReadOnly,
    Policy(String),
    MissingScope(&'static str),
    Transport(reqwest::Error),
    Api { status: u16, message: String },
    GraphQl(String),
    Decode(serde_json::Error),
    GhCli(String),
    Stdio(String),
    JsonRpc(String),
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingToken => write!(f, "no GitHub token found in environment or gh auth"),
            Self::InvalidPath => write!(f, "API path must be a relative GitHub API path"),
            Self::InvalidInput(message) => write!(f, "invalid GitHub request input: {message}"),
            Self::Unsupported(message) => write!(f, "GitHub operation is unsupported: {message}"),
            Self::ReadOnly => write!(f, "GitHub client is configured read-only"),
            Self::Policy(message) => write!(f, "GitHub mutation rejected by AIR policy: {message}"),
            Self::MissingScope(scope) => {
                write!(f, "GitHub token does not expose required scope: {scope}")
            }
            Self::Transport(error) => write!(f, "GitHub transport failed: {error}"),
            Self::Api { status, message } => {
                write!(f, "GitHub API returned HTTP {status}: {message}")
            }
            Self::GraphQl(message) => write!(f, "GitHub GraphQL returned errors: {message}"),
            Self::Decode(error) => write!(f, "GitHub response could not be decoded: {error}"),
            Self::GhCli(message) => write!(f, "could not obtain token from gh: {message}"),
            Self::Stdio(message) => write!(f, "GitHub MCP stdio failed: {message}"),
            Self::JsonRpc(message) => write!(f, "GitHub MCP JSON-RPC error: {message}"),
        }
    }
}

impl std::error::Error for ApiError {}
impl From<reqwest::Error> for ApiError {
    fn from(value: reqwest::Error) -> Self {
        Self::Transport(value)
    }
}
impl From<serde_json::Error> for ApiError {
    fn from(value: serde_json::Error) -> Self {
        Self::Decode(value)
    }
}
impl From<&str> for ApiError {
    fn from(value: &str) -> Self {
        Self::InvalidInput(value.to_owned())
    }
}
impl From<String> for ApiError {
    fn from(value: String) -> Self {
        Self::InvalidInput(value)
    }
}

pub type Result<T> = std::result::Result<T, ApiError>;
