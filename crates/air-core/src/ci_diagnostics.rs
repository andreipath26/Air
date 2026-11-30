//! Bounded GitHub Actions log ingestion into AIR's language-aware diagnostic loop.

pub const MAX_LOG_BYTES: usize = 1_048_576;
pub const MAX_DIAGNOSTICS: usize = 512;
pub const MAX_LINE_BYTES: usize = 8_192;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CiDiagnostic {
    pub language: Option<&'static str>,
    pub path: Option<String>,
    pub line: Option<usize>,
    pub message: String,
}

fn language_for_path(path: &str) -> Option<&'static str> {
    let lower = path.to_ascii_lowercase();
    let ext = lower
        .rsplit_once('.')?
        .1
        .split(|c: char| !c.is_ascii_alphanumeric())
        .next()?;
    match ext {
        "py" => Some("python"),
        "js" | "jsx" | "mjs" | "cjs" => Some("javascript"),
        "ts" | "tsx" | "mts" | "cts" => Some("typescript"),
        "sql" => Some("sql"),
        "html" | "htm" | "css" | "scss" => Some("html_css"),
        "java" => Some("java"),
        "cs" => Some("csharp"),
        "cpp" | "cc" | "cxx" | "hpp" | "hh" | "hxx" => Some("cpp"),
        "c" | "h" => Some("c"),
        "sh" | "bash" => Some("bash"),
        "go" => Some("go"),
        "rs" => Some("rust"),
        "php" => Some("php"),
        "kt" | "kts" => Some("kotlin"),
        "swift" => Some("swift"),
        _ => None,
    }
}

fn clean_candidate(token: &str) -> Option<(String, Option<usize>)> {
    let token =
        token.trim_matches(|c: char| matches!(c, '[' | ']' | '(' | ')' | ',' | ';' | '"' | '\''));
    let token = token.strip_prefix("file=").unwrap_or(token);
    let before_loc = token.split("::").next().unwrap_or(token);
    if let Some((path, location)) = before_loc.split_once('(') {
        let line = location
            .split([',', ')', ':'])
            .next()
            .and_then(|n| n.parse().ok());
        return Some((path.trim_end_matches(':').to_owned(), line));
    }
    let pieces: Vec<_> = before_loc.split(':').collect();
    let line = pieces.iter().skip(1).find_map(|piece| piece.parse().ok());
    let path = pieces.first()?.trim_end_matches(':');
    (path.contains('.') && !path.is_empty()).then(|| (path.to_owned(), line))
}

fn path_and_line(line: &str) -> (Option<String>, Option<usize>) {
    // GitHub annotations carry file and line as comma-separated attributes;
    // parse those fields before the generic compiler path scanner.
    if let Some(index) = line.find("file=") {
        let rest = &line[index + "file=".len()..];
        let path = rest.split([',', ' ', ':']).next().unwrap_or("").to_owned();
        let line_number = line[index..]
            .split("line=")
            .nth(1)
            .and_then(|tail| tail.split(|c: char| !c.is_ascii_digit()).next())
            .and_then(|number| number.parse().ok());
        if language_for_path(&path).is_some() {
            return (Some(path), line_number);
        }
    }
    for token in line.split_whitespace() {
        if let Some((path, line_number)) = clean_candidate(token) {
            if language_for_path(&path).is_some() {
                return (Some(path), line_number);
            }
        }
    }
    (None, None)
}

fn looks_diagnostic(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    lower.contains("error")
        || lower.contains("warning")
        || lower.contains("failed")
        || lower.contains("traceback")
        || lower.contains("syntaxerror")
        || lower.contains("syntax error")
        || lower.contains("cannot find symbol")
}

/// Parse common compiler/linter/test summaries from workflow logs. Oversized
/// logs/lines and excess result rows are bounded; unknown language lines remain
/// available to the caller with language=None.
pub fn parse_github_actions_log(input: &str) -> Vec<CiDiagnostic> {
    if input.len() > MAX_LOG_BYTES {
        return Vec::new();
    }
    let mut output = Vec::new();
    for raw in input.lines().take(MAX_DIAGNOSTICS.saturating_mul(8)) {
        if raw.len() > MAX_LINE_BYTES || !looks_diagnostic(raw) {
            continue;
        }
        if output.len() == MAX_DIAGNOSTICS {
            break;
        }
        let (path, line) = path_and_line(raw);
        let language = path.as_deref().and_then(language_for_path);
        output.push(CiDiagnostic {
            language,
            path,
            line,
            message: raw.trim().to_owned(),
        });
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_diagnostics_for_all_fifteen_language_groups() {
        let fixtures = [
            ("src/main.py:4: SyntaxError: invalid syntax", "python"),
            ("src/app.js:5: error: unexpected token", "javascript"),
            ("src/app.ts(6,4): error TS1005: expected", "typescript"),
            ("schema.sql:7: syntax error near SELECT", "sql"),
            ("web/index.html:8: error: invalid markup", "html_css"),
            ("src/Main.java:9: error: cannot find symbol", "java"),
            (
                "src/App.cs(10,2): error CS1001: identifier expected",
                "csharp",
            ),
            ("src/main.cpp:11:3: error: expected expression", "cpp"),
            ("src/main.c:12:4: error: expected expression", "c"),
            ("scripts/build.sh:13: shellcheck error SC2086", "bash"),
            ("cmd/main.go:14:2: error: undefined", "go"),
            ("src/lib.rs:15: error[E0308]: mismatched types", "rust"),
            ("src/index.php:16: PHP Parse error", "php"),
            ("src/Main.kt:17: error: unresolved reference", "kotlin"),
            ("Sources/App.swift:18: error: cannot find type", "swift"),
        ];
        for (line, expected) in fixtures {
            let parsed = parse_github_actions_log(line);
            assert_eq!(parsed.len(), 1, "{line}");
            assert_eq!(parsed[0].language, Some(expected), "{line}");
        }
    }

    #[test]
    fn bounds_input_and_ignores_non_diagnostic_lines() {
        assert!(parse_github_actions_log(&"x".repeat(MAX_LOG_BYTES + 1)).is_empty());
        assert!(parse_github_actions_log("Compiling crate air-core\n").is_empty());
        assert!(
            parse_github_actions_log(&format!("{}\n", "x".repeat(MAX_LINE_BYTES + 1))).is_empty()
        );
    }

    #[test]
    fn extracts_path_line_from_ci_annotation_and_preserves_unknown_lines() {
        let parsed = parse_github_actions_log(
            "::error file=src/main.rs,line=42,col=3::error[E9999]: failure\nCI failed",
        );
        assert_eq!(parsed[0].language, Some("rust"));
        assert_eq!(parsed[0].path.as_deref(), Some("src/main.rs"));
        assert_eq!(parsed[0].line, Some(42));
        assert_eq!(parsed[1].language, None);
    }
}
