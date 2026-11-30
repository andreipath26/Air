//! Strict JSON envelope and argument-schema validation for local GitHub tool calls.
//!
//! The GBNF grammar constrains output shape. Runtime validation remains
//! mandatory and checks the selected registered tool's argument schema.

use serde_json::{Map, Value};

pub const MAX_TOOL_CALL_BYTES: usize = 64 * 1024;
pub const GITHUB_TOOL_CALL_GBNF: &str = r##"root ::= ws "{" ws "\\"tool\\"" ws ":" ws string ws "," ws "\\"arguments\\"" ws ":" ws object ws "}" ws
object ::= "{" ws (member (ws "," ws member)*)? ws "}"
member ::= string ws ":" ws value
array ::= "[" ws (value (ws "," ws value)*)? ws "]"
value ::= string | number | object | array | "true" | "false" | "null"
string ::= "\\"" char* "\\""
char ::= [^"\\\\] | "\\\\" (["\\\\/bfnrt] | "u" [0-9a-fA-F] [0-9a-fA-F] [0-9a-fA-F] [0-9a-fA-F])
number ::= "-"? int frac? exp?
int ::= "0" | [1-9] [0-9]*
frac ::= "." [0-9]+
exp ::= ("e" | "E") ("+" | "-")? [0-9]+
ws ::= [ \\t\\r\\n]*
"##;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArgumentKind {
    String,
    Boolean,
    Number,
    Array,
    Object,
    Any,
}

#[derive(Debug, Clone, Copy)]
pub struct ArgumentSpec {
    pub name: &'static str,
    pub kind: ArgumentKind,
    pub required: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct ToolSpec {
    pub name: &'static str,
    pub arguments: &'static [ArgumentSpec],
    pub mutating: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ValidatedToolCall {
    pub tool: String,
    pub arguments: Map<String, Value>,
    pub mutating: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolCallError {
    TooLarge,
    InvalidJson,
    InvalidEnvelope,
    UnknownTool,
    MissingArgument(&'static str),
    UnknownArgument(String),
    WrongArgumentType(&'static str),
}
impl std::fmt::Display for ToolCallError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooLarge => f.write_str("tool call exceeds size limit"),
            Self::InvalidJson => f.write_str("tool call is not valid JSON"),
            Self::InvalidEnvelope => {
                f.write_str("tool call must contain exactly tool and object arguments")
            }
            Self::UnknownTool => f.write_str("tool is not present in the active registry"),
            Self::MissingArgument(name) => write!(f, "required argument is missing: {name}"),
            Self::UnknownArgument(name) => {
                write!(f, "argument is not allowed by the tool schema: {name}")
            }
            Self::WrongArgumentType(name) => write!(f, "argument has the wrong JSON type: {name}"),
        }
    }
}
impl std::error::Error for ToolCallError {}

fn kind_matches(kind: ArgumentKind, value: &Value) -> bool {
    match kind {
        ArgumentKind::String => value.is_string(),
        ArgumentKind::Boolean => value.is_boolean(),
        ArgumentKind::Number => value.is_number(),
        ArgumentKind::Array => value.is_array(),
        ArgumentKind::Object => value.is_object(),
        ArgumentKind::Any => true,
    }
}

/// Validate an invocation against the tool schemas currently exposed by the
/// HDC/router and scope filter. Unknown fields are rejected to prevent the
/// model from inventing arguments or bypassing generated schemas.
pub fn validate_tool_call(
    input: &str,
    specs: &[ToolSpec],
) -> Result<ValidatedToolCall, ToolCallError> {
    if input.len() > MAX_TOOL_CALL_BYTES {
        return Err(ToolCallError::TooLarge);
    }
    let value: Value = serde_json::from_str(input).map_err(|_| ToolCallError::InvalidJson)?;
    let Some(root) = value.as_object() else {
        return Err(ToolCallError::InvalidEnvelope);
    };
    if root.len() != 2 {
        return Err(ToolCallError::InvalidEnvelope);
    }
    let Some(tool) = root.get("tool").and_then(Value::as_str) else {
        return Err(ToolCallError::InvalidEnvelope);
    };
    let Some(arguments) = root.get("arguments").and_then(Value::as_object) else {
        return Err(ToolCallError::InvalidEnvelope);
    };
    let Some(spec) = specs.iter().find(|spec| spec.name == tool) else {
        return Err(ToolCallError::UnknownTool);
    };

    for arg in arguments.keys() {
        if !spec.arguments.iter().any(|field| field.name == arg) {
            return Err(ToolCallError::UnknownArgument(arg.clone()));
        }
    }
    for field in spec.arguments {
        match arguments.get(field.name) {
            None if field.required => return Err(ToolCallError::MissingArgument(field.name)),
            Some(value) if !kind_matches(field.kind, value) => {
                return Err(ToolCallError::WrongArgumentType(field.name))
            }
            _ => {}
        }
    }
    Ok(ValidatedToolCall {
        tool: tool.to_owned(),
        arguments: arguments.clone(),
        mutating: spec.mutating,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const GET_REPO_ARGS: &[ArgumentSpec] = &[
        ArgumentSpec {
            name: "owner",
            kind: ArgumentKind::String,
            required: true,
        },
        ArgumentSpec {
            name: "repo",
            kind: ArgumentKind::String,
            required: true,
        },
        ArgumentSpec {
            name: "ref",
            kind: ArgumentKind::String,
            required: false,
        },
    ];
    const SPECS: &[ToolSpec] = &[ToolSpec {
        name: "repo_get",
        arguments: GET_REPO_ARGS,
        mutating: false,
    }];

    #[test]
    fn grammar_is_json_only_and_schema_validator_accepts_valid_calls() {
        assert!(GITHUB_TOOL_CALL_GBNF.starts_with("root ::= "));
        let call = validate_tool_call(
            r#"{"tool":"repo_get","arguments":{"owner":"andreipath26","repo":"Air"}}"#,
            SPECS,
        )
        .unwrap();
        assert_eq!(call.tool, "repo_get");
        assert!(!call.mutating);
    }

    #[test]
    fn rejects_filler_unknown_tools_fields_types_and_missing_fields() {
        assert_eq!(
            validate_tool_call("Here: {}", SPECS),
            Err(ToolCallError::InvalidJson)
        );
        assert_eq!(
            validate_tool_call(r#"{"tool":"not_registered","arguments":{}}"#, SPECS),
            Err(ToolCallError::UnknownTool)
        );
        assert_eq!(
            validate_tool_call(
                r#"{"tool":"repo_get","arguments":{"owner":"x","repo":"y","force":true}}"#,
                SPECS
            ),
            Err(ToolCallError::UnknownArgument("force".into()))
        );
        assert_eq!(
            validate_tool_call(
                r#"{"tool":"repo_get","arguments":{"owner":1,"repo":"y"}}"#,
                SPECS
            ),
            Err(ToolCallError::WrongArgumentType("owner"))
        );
        assert_eq!(
            validate_tool_call(r#"{"tool":"repo_get","arguments":{"owner":"x"}}"#, SPECS),
            Err(ToolCallError::MissingArgument("repo"))
        );
    }

    #[test]
    fn rejects_extra_root_keys_and_oversized_payloads() {
        assert_eq!(
            validate_tool_call(
                r#"{"tool":"repo_get","arguments":{},"explanation":"x"}"#,
                SPECS
            ),
            Err(ToolCallError::InvalidEnvelope)
        );
        assert_eq!(
            validate_tool_call(&" ".repeat(MAX_TOOL_CALL_BYTES + 1), SPECS),
            Err(ToolCallError::TooLarge)
        );
    }
}
