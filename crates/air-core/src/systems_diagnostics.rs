//! Normalized compiler diagnostics and /dev/shm-backed sandbox invocation helpers.
use crate::sandbox::{run_sandboxed, LandlockMode, SandboxConfig, SandboxOutput};
use serde::{Deserialize, Serialize};
use std::{
    ffi::{OsStr, OsString},
    io,
    path::PathBuf,
    time::Duration,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompilerDiagnostic {
    pub tool: String,
    pub severity: String,
    pub message: String,
    pub file: Option<String>,
    pub line: Option<u32>,
    pub column: Option<u32>,
    pub code: Option<String>,
}
fn as_u32(value: Option<&serde_json::Value>) -> Option<u32> {
    value
        .and_then(serde_json::Value::as_u64)
        .and_then(|n| u32::try_from(n).ok())
}
fn text(value: Option<&serde_json::Value>) -> Option<String> {
    value.and_then(serde_json::Value::as_str).map(str::to_owned)
}
fn code(value: Option<&serde_json::Value>, shellcheck: bool) -> Option<String> {
    let value = value?;
    if let Some(text) = value.as_str() {
        return Some(text.to_owned());
    }
    let number = value.as_u64()?;
    Some(if shellcheck {
        format!("SC{number}")
    } else {
        number.to_string()
    })
}

/// Parse common JSON diagnostic formats without treating malformed records as fatal.
pub fn parse_json_diagnostics(tool: &str, input: &str) -> Vec<CompilerDiagnostic> {
    let mut values = Vec::new();
    if tool.eq_ignore_ascii_case("rustc") {
        for line in input.lines() {
            if let Ok(value) = serde_json::from_str::<serde_json::Value>(line) {
                if value
                    .get("$message_type")
                    .and_then(serde_json::Value::as_str)
                    != Some("diagnostic")
                {
                    continue;
                }
                let span = value
                    .get("spans")
                    .and_then(serde_json::Value::as_array)
                    .and_then(|spans| {
                        spans.iter().find(|span| {
                            span.get("is_primary").and_then(serde_json::Value::as_bool)
                                == Some(true)
                        })
                    });
                values.push(from_rustc(&value, span));
            }
        }
    } else if let Ok(value) = serde_json::from_str::<serde_json::Value>(input) {
        if let Some(items) = value.as_array() {
            for item in items {
                values.push(from_array_item(tool, item));
            }
        } else if tool.eq_ignore_ascii_case("go vet") {
            if let Some(packages) = value.as_object() {
                for (package, items) in packages {
                    if let Some(items) = items.as_array() {
                        for item in items {
                            let message =
                                text(item.get("message")).unwrap_or_else(|| item.to_string());
                            values.push(CompilerDiagnostic {
                                tool: tool.to_owned(),
                                severity: "warning".into(),
                                message,
                                file: text(item.get("pos")).or_else(|| Some(package.clone())),
                                line: None,
                                column: None,
                                code: text(item.get("category")),
                            });
                        }
                    }
                }
            }
        }
    }
    values
        .into_iter()
        .filter(|d| !d.message.is_empty())
        .collect()
}
fn from_array_item(tool: &str, item: &serde_json::Value) -> CompilerDiagnostic {
    let location = item
        .get("locations")
        .and_then(serde_json::Value::as_array)
        .and_then(|xs| xs.first())
        .and_then(|x| x.get("caret"))
        .unwrap_or(item);
    CompilerDiagnostic {
        tool: tool.to_owned(),
        severity: text(item.get("kind"))
            .or_else(|| text(item.get("severity")))
            .or_else(|| text(item.get("level")))
            .unwrap_or_else(|| "error".into()),
        message: text(item.get("message")).unwrap_or_default(),
        file: text(location.get("file")).or_else(|| text(item.get("file"))),
        line: as_u32(location.get("line")).or_else(|| as_u32(item.get("line"))),
        column: as_u32(location.get("column")).or_else(|| as_u32(item.get("column"))),
        code: code(item.get("code"), tool.eq_ignore_ascii_case("shellcheck"))
            .or_else(|| item.get("code").and_then(|c| text(c.get("value")))),
    }
}
fn from_rustc(value: &serde_json::Value, span: Option<&serde_json::Value>) -> CompilerDiagnostic {
    let span = span.unwrap_or(&serde_json::Value::Null);
    CompilerDiagnostic {
        tool: "rustc".into(),
        severity: text(value.get("level")).unwrap_or_else(|| "error".into()),
        message: text(value.get("message")).unwrap_or_default(),
        file: text(span.get("file_name")),
        line: as_u32(span.get("line_start")),
        column: as_u32(span.get("column_start")),
        code: value.get("code").and_then(|c| text(c.get("code"))),
    }
}

/// Select a private RAM-backed scratch directory, refusing a non-directory /dev/shm.
pub fn shared_memory_scratch() -> io::Result<PathBuf> {
    #[cfg(target_os = "linux")]
    {
        let root = PathBuf::from("/dev/shm");
        let metadata = std::fs::metadata(&root)?;
        if !metadata.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "/dev/shm is not a directory",
            ));
        }
        Ok(root.join(format!("air-compiler-{}", std::process::id())))
    }
    #[cfg(not(target_os = "linux"))]
    {
        Ok(std::env::temp_dir().join(format!("air-compiler-{}", std::process::id())))
    }
}

/// Execute one compiler/linter process using AIR's existing Landlock/seccomp sandbox.
/// Callers must pass argv as individual values; this helper never invokes a shell.
pub fn run_toolchain(
    program: impl AsRef<OsStr>,
    args: &[OsString],
    timeout: Duration,
) -> io::Result<SandboxOutput> {
    let mut config = SandboxConfig::new(shared_memory_scratch()?);
    config.require_landlock(true);
    config.cpu_seconds = 30;
    config.address_space_bytes = 2 * 1024 * 1024 * 1024;
    config.file_size_bytes = 128 * 1024 * 1024;
    config.wall_timeout = timeout;
    config.max_output_bytes = 4 * 1024 * 1024;
    run_sandboxed(program, args, &config)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_clang_and_shellcheck_arrays() {
        let clang = r#"[{"kind":"error","message":"expected expression","locations":[{"caret":{"file":"a.c","line":4,"column":9}}]}]"#;
        let d = parse_json_diagnostics("clang", clang);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].line, Some(4));
        assert_eq!(d[0].file.as_deref(), Some("a.c"));
        let shell = r#"[{"file":"run.sh","line":3,"column":2,"code":2086,"message":"Quote this","level":"warning"}]"#;
        let d = parse_json_diagnostics("shellcheck", shell);
        assert_eq!(d[0].code.as_deref(), Some("SC2086"));
    }
    #[test]
    fn parses_rustc_json_lines_and_ignores_non_diagnostics() {
        let input = concat!(
            r#"{"reason":"compiler-artifact"}"#,
            "\n",
            r#"{"$message_type":"diagnostic","message":"mismatch","level":"error","code":{"code":"E0308"},"spans":[{"file_name":"lib.rs","line_start":8,"column_start":3,"is_primary":true}]}"#
        );
        let d = parse_json_diagnostics("rustc", input);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].line, Some(8));
        assert_eq!(d[0].code.as_deref(), Some("E0308"));
    }
    #[test]
    fn malformed_input_fails_closed_to_empty_result() {
        assert!(parse_json_diagnostics("clang", "not json").is_empty());
    }
}
