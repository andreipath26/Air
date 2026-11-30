//! Lightweight Tree-sitter parsing, declaration indexing, and tool diagnostic
//! normalization for Python and web/data languages. No Node.js runtime is used.
use air_weights::ArchiveBuilder;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};
use tree_sitter::{Language as TsLanguage, Node, Parser, Tree};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CodeLanguage {
    Python,
    JavaScript,
    TypeScript,
    Sql,
    Html,
    Css,
    Php,
}
impl CodeLanguage {
    pub fn from_path(path: &str) -> Option<Self> {
        match path.rsplit('.').next()?.to_ascii_lowercase().as_str() {
            "py" | "pyi" => Some(Self::Python),
            "js" | "mjs" | "cjs" | "jsx" => Some(Self::JavaScript),
            "ts" | "mts" | "cts" | "tsx" => Some(Self::TypeScript),
            "sql" => Some(Self::Sql),
            "html" | "htm" | "xhtml" => Some(Self::Html),
            "css" => Some(Self::Css),
            "php" | "phtml" => Some(Self::Php),
            _ => None,
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            Self::Python => "python",
            Self::JavaScript => "javascript",
            Self::TypeScript => "typescript",
            Self::Sql => "sql",
            Self::Html => "html",
            Self::Css => "css",
            Self::Php => "php",
        }
    }
    pub fn from_id(id: &str) -> Option<Self> {
        match id.to_ascii_lowercase().as_str() {
            "python" => Some(Self::Python),
            "javascript" | "js" => Some(Self::JavaScript),
            "typescript" | "ts" => Some(Self::TypeScript),
            "sql" => Some(Self::Sql),
            "html" => Some(Self::Html),
            "css" => Some(Self::Css),
            "php" => Some(Self::Php),
            _ => None,
        }
    }
    fn grammar(self) -> TsLanguage {
        match self {
            Self::Python => tree_sitter_python::LANGUAGE.into(),
            Self::JavaScript => tree_sitter_javascript::LANGUAGE.into(),
            Self::TypeScript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            Self::Sql => tree_sitter_sequel::LANGUAGE.into(),
            Self::Html => tree_sitter_html::LANGUAGE.into(),
            Self::Css => tree_sitter_css::LANGUAGE.into(),
            Self::Php => tree_sitter_php::LANGUAGE_PHP.into(),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseIssue {
    pub kind: String,
    pub start_byte: usize,
    pub end_byte: usize,
    pub row: usize,
    pub column: usize,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Symbol {
    pub language: String,
    pub kind: String,
    pub name: String,
    pub signature: String,
    pub start_byte: usize,
    pub end_byte: usize,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallEdge {
    pub caller: String,
    pub callee: String,
}
pub struct ParsedFile {
    language: CodeLanguage,
    source: String,
    tree: Tree,
}
impl ParsedFile {
    pub fn language(&self) -> CodeLanguage {
        self.language
    }
    pub fn issues(&self) -> Vec<ParseIssue> {
        let mut out = Vec::new();
        collect_errors(self.tree.root_node(), &mut out);
        out
    }
    pub fn symbols(&self) -> Vec<Symbol> {
        let mut out = Vec::new();
        collect_symbols(
            self.language,
            self.source.as_bytes(),
            self.tree.root_node(),
            &mut out,
        );
        out.sort_by(|a, b| (a.start_byte, &a.name).cmp(&(b.start_byte, &b.name)));
        out
    }
    /// Best-effort direct call edges. Dynamic dispatch and language-specific
    /// resolution are deliberately left to a later symbol-resolution pass.
    pub fn call_edges(&self) -> Vec<CallEdge> {
        let mut out = Vec::new();
        collect_calls(
            self.source.as_bytes(),
            self.tree.root_node(),
            "<module>",
            &mut out,
        );
        out.sort_by(|a, b| (&a.caller, &a.callee).cmp(&(&b.caller, &b.callee)));
        out.dedup();
        out
    }
}
pub fn parse(language: CodeLanguage, source: &str) -> Result<ParsedFile, String> {
    let mut parser = Parser::new();
    parser
        .set_language(&language.grammar())
        .map_err(|e| e.to_string())?;
    let tree = parser
        .parse(source, None)
        .ok_or_else(|| "parse cancelled".to_owned())?;
    Ok(ParsedFile {
        language,
        source: source.to_owned(),
        tree,
    })
}
fn collect_errors(node: Node<'_>, out: &mut Vec<ParseIssue>) {
    if node.is_error() || node.is_missing() {
        let p = node.start_position();
        out.push(ParseIssue {
            kind: if node.is_missing() {
                "missing".into()
            } else {
                "syntax".into()
            },
            start_byte: node.start_byte(),
            end_byte: node.end_byte(),
            row: p.row + 1,
            column: p.column + 1,
        });
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect_errors(child, out);
    }
}
fn declaration_kind(language: CodeLanguage, kind: &str) -> Option<&'static str> {
    match (language, kind) {
        (CodeLanguage::Python, "function_definition")
        | (
            CodeLanguage::JavaScript | CodeLanguage::TypeScript,
            "function_declaration" | "generator_function_declaration",
        )
        | (CodeLanguage::Php, "function_definition") => Some("function"),
        (CodeLanguage::Python, "class_definition")
        | (CodeLanguage::JavaScript | CodeLanguage::TypeScript, "class_declaration")
        | (
            CodeLanguage::Php,
            "class_declaration" | "interface_declaration" | "trait_declaration",
        ) => Some("class"),
        (CodeLanguage::JavaScript | CodeLanguage::TypeScript, "method_definition")
        | (CodeLanguage::Php, "method_declaration") => Some("method"),
        (
            CodeLanguage::Sql,
            "create_table" | "create_view" | "create_function" | "create_procedure",
        ) => Some("sql_object"),
        (CodeLanguage::Html, "start_tag") => Some("element"),
        (CodeLanguage::Css, "rule_set") => Some("selector"),
        _ => None,
    }
}
fn node_name<'a>(source: &'a [u8], node: Node<'_>) -> Option<String> {
    if let Some(name) = node.child_by_field_name("name") {
        return Some(
            name.utf8_text(source)
                .ok()?
                .trim_matches(|ch| ch == '"' || ch == '\'')
                .to_owned(),
        );
    }
    if let Some(name) = node.child_by_field_name("tag_name") {
        return Some(name.utf8_text(source).ok()?.to_owned());
    }
    if let Some(name) = node.child_by_field_name("declarator") {
        return Some(name.utf8_text(source).ok()?.to_owned());
    }
    if matches!(
        node.kind(),
        "rule_set" | "create_table" | "create_view" | "create_function" | "create_procedure"
    ) {
        let end = node
            .child_by_field_name("body")
            .map(|n| n.start_byte())
            .unwrap_or(node.end_byte());
        return std::str::from_utf8(&source[node.start_byte()..end])
            .ok()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned);
    }
    if node.kind() == "start_tag" {
        let mut c = node.walk();
        return node
            .children(&mut c)
            .find(|n| n.kind() == "tag_name")
            .and_then(|n| n.utf8_text(source).ok())
            .map(str::to_owned);
    }
    None
}
fn collect_symbols(language: CodeLanguage, source: &[u8], node: Node<'_>, out: &mut Vec<Symbol>) {
    if let Some(kind) = declaration_kind(language, node.kind()) {
        if let Some(name) = node_name(source, node) {
            let text = node.utf8_text(source).unwrap_or("");
            let signature = text.lines().next().unwrap_or("").trim().to_owned();
            out.push(Symbol {
                language: language.id().to_owned(),
                kind: kind.to_owned(),
                name,
                signature,
                start_byte: node.start_byte(),
                end_byte: node.end_byte(),
            });
        }
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect_symbols(language, source, child, out);
    }
}
fn call_name(source: &[u8], node: Node<'_>) -> Option<String> {
    node.child_by_field_name("function")
        .or_else(|| node.child_by_field_name("name"))
        .and_then(|n| n.utf8_text(source).ok())
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty() && s.len() <= 256)
}
fn collect_calls(source: &[u8], node: Node<'_>, caller: &str, out: &mut Vec<CallEdge>) {
    let current = if matches!(
        node.kind(),
        "function_definition" | "function_declaration" | "method_definition" | "method_declaration"
    ) {
        node_name(source, node).unwrap_or_else(|| caller.to_owned())
    } else {
        caller.to_owned()
    };
    if matches!(
        node.kind(),
        "call" | "call_expression" | "invocation_expression"
    ) {
        if let Some(callee) = call_name(source, node) {
            out.push(CallEdge {
                caller: current.clone(),
                callee,
            });
        }
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect_calls(source, child, &current, out);
    }
}

/// Normalize JSON emitted by Ruff, ESLint (flat JSON), or Biome where the
/// public JSON shape is recognizable. Unknown fields and malformed records are
/// ignored; raw source and tool payloads are not copied into AIR context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolDiagnostic {
    pub tool: String,
    pub code: Option<String>,
    pub message: String,
    pub file: Option<String>,
    pub line: Option<usize>,
    pub column: Option<usize>,
    pub severity: Option<String>,
}
pub fn parse_tool_diagnostics(tool: &str, input: &str) -> Vec<ToolDiagnostic> {
    if input.len() > 1_048_576 {
        return Vec::new();
    }
    let Ok(root) = serde_json::from_str::<Value>(input) else {
        return Vec::new();
    };
    let records: Vec<&Value> = if let Some(a) = root.as_array() {
        a.iter().collect()
    } else if let Some(a) = root
        .get("diagnostics")
        .and_then(Value::as_array)
        .or_else(|| root.get("results").and_then(Value::as_array))
    {
        a.iter().collect()
    } else {
        vec![&root]
    };
    let mut out = Vec::new();
    for r in records.into_iter().take(256) {
        let msgs = r.get("messages").and_then(Value::as_array);
        if let Some(items) = msgs {
            for m in items.iter().take(128) {
                push_diag(
                    tool,
                    m,
                    r.get("filePath").or_else(|| r.get("file")),
                    &mut out,
                );
            }
        } else {
            push_diag(
                tool,
                r,
                r.get("filename")
                    .or_else(|| r.get("filePath"))
                    .or_else(|| r.get("file")),
                &mut out,
            );
        }
    }
    out
}

/// Parse the stable human-readable location format used by tsc when
/// `--pretty false` is selected. This is intentionally separate from JSON
/// parsers because tsc does not emit JSON diagnostics.
pub fn parse_typescript_diagnostics(input: &str) -> Vec<ToolDiagnostic> {
    if input.len() > 1_048_576 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for line in input.lines().take(256) {
        let Some(open) = line.find('(') else { continue };
        let Some(close_rel) = line[open + 1..].find(')') else {
            continue;
        };
        let close = open + 1 + close_rel;
        let Some((row, col)) = line[open + 1..close].split_once(',') else {
            continue;
        };
        let Some(message_start) = line[close + 1..].find(": ") else {
            continue;
        };
        let message = line[close + 1 + message_start + 2..].trim();
        if message.is_empty() {
            continue;
        }
        let mut parts = message.splitn(3, ' ');
        let severity = parts.next().unwrap_or("");
        let code = parts.next().unwrap_or("");
        let description = parts.next().unwrap_or(message);
        out.push(ToolDiagnostic {
            tool: "tsc".to_owned(),
            code: code.strip_suffix(':').map(str::to_owned),
            message: description.chars().take(4096).collect(),
            file: Some(line[..open].to_owned()),
            line: row.parse().ok(),
            column: col.parse().ok(),
            severity: matches!(severity, "error" | "warning").then(|| severity.to_owned()),
        });
    }
    out
}

fn push_diag(tool: &str, v: &Value, file: Option<&Value>, out: &mut Vec<ToolDiagnostic>) {
    let message = v
        .get("message")
        .and_then(Value::as_str)
        .or_else(|| v.get("description").and_then(Value::as_str));
    let Some(message) = message else { return };
    let position = v.get("location").or_else(|| v.get("start"));
    let file = file
        .and_then(Value::as_str)
        .map(str::to_owned)
        .or_else(|| v.get("filePath").and_then(Value::as_str).map(str::to_owned));
    out.push(ToolDiagnostic {
        tool: tool.to_owned(),
        code: v
            .get("code")
            .and_then(Value::as_str)
            .or_else(|| v.get("ruleId").and_then(Value::as_str))
            .or_else(|| v.get("category").and_then(Value::as_str))
            .map(str::to_owned),
        message: message.chars().take(4096).collect(),
        file,
        line: position
            .and_then(|p| {
                p.get("line")
                    .or_else(|| p.get("row"))
                    .or_else(|| p.get("start").and_then(|s| s.get("line")))
            })
            .or_else(|| v.get("line"))
            .and_then(Value::as_u64)
            .map(|n| n as usize),
        column: position
            .and_then(|p| {
                p.get("column")
                    .or_else(|| p.get("start").and_then(|s| s.get("column")))
            })
            .or_else(|| v.get("column"))
            .and_then(Value::as_u64)
            .map(|n| n as usize),
        severity: v
            .get("severity")
            .and_then(Value::as_str)
            .or_else(|| {
                v.get("severity").and_then(Value::as_u64).map(|n| {
                    if n == 2 {
                        "error"
                    } else {
                        "warning"
                    }
                })
            })
            .map(str::to_owned),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maps_web_and_data_extensions() {
        assert_eq!(
            CodeLanguage::from_path("app.tsx"),
            Some(CodeLanguage::TypeScript)
        );
        assert_eq!(
            CodeLanguage::from_path("schema.SQL"),
            Some(CodeLanguage::Sql)
        );
        assert_eq!(CodeLanguage::from_path("unknown.txt"), None);
    }
    #[test]
    fn parses_all_assigned_grammars_and_indexes_declarations() {
        let cases = [
            (
                CodeLanguage::Python,
                "def hello():\n    return 1\n",
                "hello",
            ),
            (
                CodeLanguage::JavaScript,
                "function hello() { return 1; }",
                "hello",
            ),
            (
                CodeLanguage::TypeScript,
                "function hello(): number { return 1; }",
                "hello",
            ),
            (
                CodeLanguage::Sql,
                "CREATE TABLE users (id INTEGER);",
                "users",
            ),
            (CodeLanguage::Html, "<main>Hi</main>", "main"),
            (CodeLanguage::Css, ".card { color: red; }", ".card"),
            (
                CodeLanguage::Php,
                "<?php function hello() { return 1; }",
                "hello",
            ),
        ];
        for (lang, source, expected) in cases {
            let parsed = parse(lang, source).unwrap();
            assert!(
                parsed.symbols().iter().any(|s| s.name.contains(expected)),
                "{}: {:?}",
                lang.id(),
                parsed.symbols()
            );
        }
    }
    #[test]
    fn parses_eslint_and_ruff_diagnostic_shapes() {
        let eslint = r#"[{"filePath":"a.js","messages":[{"ruleId":"no-undef","severity":2,"message":"x is not defined","line":2,"column":3}]}]"#;
        let got = parse_tool_diagnostics("eslint", eslint);
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].code.as_deref(), Some("no-undef"));
        let ruff = r#"[{"code":"F821","message":"undefined name","location":{"row":3,"column":4},"filename":"a.py"}]"#;
        let parsed = parse_tool_diagnostics("ruff", ruff);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].line, Some(3));
        assert_eq!(parsed[0].column, Some(4));
    }
    #[test]
    fn parses_tsc_pretty_false_diagnostics() {
        let got = parse_typescript_diagnostics("src/a.ts(4,7): error TS2322: Type mismatch");
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].line, Some(4));
        assert_eq!(got[0].code.as_deref(), Some("TS2322"));
    }
    #[test]
    fn syntax_errors_are_structured() {
        let p = parse(CodeLanguage::JavaScript, "function ( {").unwrap();
        assert!(!p.issues().is_empty());
    }
}

/// Incremental symbol index for the additional language grammars. Its archive
/// uses the same JSON schema and `symbols` section as AstSymbolIndex, so the
/// existing mmap reader and AIRW consumers can load it without a new format.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PolyglotSymbolIndex {
    files: BTreeMap<String, Vec<Symbol>>,
}
#[derive(Serialize)]
struct AstIndexCompatible {
    files: BTreeMap<String, Vec<crate::ast_index::AstSymbol>>,
}
impl PolyglotSymbolIndex {
    pub fn update_file(
        &mut self,
        language: CodeLanguage,
        file: &str,
        source: &str,
    ) -> Result<usize, String> {
        let parsed = parse(language, source)?;
        let symbols: Vec<Symbol> = parsed.symbols();
        let n = symbols.len();
        if n == 0 {
            self.files.remove(file);
        } else {
            self.files.insert(file.to_owned(), symbols);
        }
        Ok(n)
    }
    pub fn symbols(&self) -> impl Iterator<Item = &Symbol> {
        self.files.values().flatten()
    }
    pub fn matching_context(&self, prompt: &str, limit: usize) -> Vec<String> {
        let terms: Vec<String> = prompt
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .filter(|s| s.len() >= 2)
            .map(str::to_ascii_lowercase)
            .collect();
        let mut found: Vec<(usize, &Symbol)> = self
            .symbols()
            .filter_map(|symbol| {
                let text = format!("{} {}", symbol.name, symbol.signature).to_ascii_lowercase();
                let score = terms
                    .iter()
                    .filter(|term| text.contains(term.as_str()))
                    .count();
                (score > 0).then_some((score, symbol))
            })
            .collect();
        found.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.name.cmp(&b.1.name)));
        found
            .into_iter()
            .take(limit)
            .map(|(_, s)| s.signature.clone())
            .collect()
    }
    pub fn write_airw(&self, path: impl AsRef<Path>) -> Result<(), String> {
        let mut compatible = AstIndexCompatible {
            files: BTreeMap::new(),
        };
        let mut languages = std::collections::BTreeSet::new();
        for (file, symbols) in &self.files {
            let converted = symbols
                .iter()
                .map(|s| {
                    languages.insert(s.language.clone());
                    crate::ast_index::AstSymbol {
                        language: s.language.clone(),
                        file: file.clone(),
                        kind: s.kind.clone(),
                        name: s.name.clone(),
                        signature: s.signature.clone(),
                    }
                })
                .collect();
            compatible.files.insert(file.clone(), converted);
        }
        let bytes = serde_json::to_vec(&compatible).map_err(|e| e.to_string())?;
        let mut builder = ArchiveBuilder::new("air-ast-index");
        for language in languages {
            builder.add_language(&language).map_err(|e| e.to_string())?;
        }
        builder
            .add_section("symbols", "ast-symbol-index", &bytes)
            .map_err(|e| e.to_string())?;
        let archive = builder.finish().map_err(|e| e.to_string())?;
        if let Some(parent) = path.as_ref().parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::write(path, archive).map_err(|e| e.to_string())
    }
    pub fn open_mapped(
        path: impl AsRef<Path>,
    ) -> Result<crate::ast_index::MappedAstSymbolIndex, crate::ast_index::AstIndexError> {
        crate::ast_index::AstSymbolIndex::open_mapped(path)
    }
}

#[cfg(test)]
mod airw_tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);

    #[test]
    fn writes_web_symbols_to_existing_memory_mapped_airw_schema() {
        let path = std::env::temp_dir().join(format!(
            "air-polyglot-{}-{}.airw",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let mut index = PolyglotSymbolIndex::default();
        index
            .update_file(
                CodeLanguage::TypeScript,
                "src/app.ts",
                "export function parseUser(input: string): string { return normalize(input); }",
            )
            .unwrap();
        index.write_airw(&path).unwrap();
        let mapped = PolyglotSymbolIndex::open_mapped(&path).unwrap();
        assert!(mapped.is_memory_mapped());
        assert!(mapped
            .symbols()
            .any(|symbol| symbol.name == "parseUser" && symbol.language == "typescript"));
        drop(mapped);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn extension_and_id_registry_covers_assigned_languages() {
        let entries = [
            ("x.py", "python"),
            ("x.js", "javascript"),
            ("x.ts", "typescript"),
            ("x.sql", "sql"),
            ("x.html", "html"),
            ("x.css", "css"),
            ("x.php", "php"),
        ];
        for (path, id) in entries {
            let language = CodeLanguage::from_path(path).unwrap();
            assert_eq!(language.id(), id);
            assert_eq!(CodeLanguage::from_id(id), Some(language));
        }
    }
}

pub const MAX_EXTERNAL_DIAGNOSTIC_BYTES: usize = 1_048_576;
pub const MAX_DIAGNOSTIC_RECORDS: usize = 256;

pub fn parse_pytest_json(input: &str) -> Vec<ToolDiagnostic> {
    if input.len() > MAX_EXTERNAL_DIAGNOSTIC_BYTES {
        return Vec::new();
    }
    let Ok(root) = serde_json::from_str::<Value>(input) else {
        return Vec::new();
    };
    let Some(tests) = root.get("tests").and_then(Value::as_array) else {
        return Vec::new();
    };
    tests
        .iter()
        .take(MAX_DIAGNOSTIC_RECORDS)
        .filter_map(|t| {
            let outcome = t
                .get("outcome")
                .and_then(Value::as_str)
                .unwrap_or("unknown");
            if !matches!(outcome, "failed" | "error") {
                return None;
            }
            let stage = t
                .get("call")
                .or_else(|| t.get("setup"))
                .or_else(|| t.get("teardown"));
            let crash = stage.and_then(|v| v.get("crash"));
            let message = crash
                .and_then(|v| v.get("message"))
                .and_then(Value::as_str)
                .or_else(|| {
                    stage
                        .and_then(|v| v.get("longrepr"))
                        .and_then(Value::as_str)
                })
                .unwrap_or(outcome);
            Some(ToolDiagnostic {
                tool: "pytest-json-report".into(),
                code: Some(outcome.into()),
                message: message.chars().take(4096).collect(),
                file: crash
                    .and_then(|v| v.get("path"))
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .or_else(|| t.get("nodeid").and_then(Value::as_str).map(str::to_owned)),
                line: crash
                    .and_then(|v| v.get("lineno"))
                    .and_then(Value::as_u64)
                    .map(|n| n as usize)
                    .or_else(|| t.get("lineno").and_then(Value::as_u64).map(|n| n as usize)),
                column: None,
                severity: Some("error".into()),
            })
        })
        .collect()
}
pub fn parse_php_lint_output(input: &str) -> Vec<ToolDiagnostic> {
    if input.len() > MAX_EXTERNAL_DIAGNOSTIC_BYTES || input.contains("No syntax errors detected") {
        return Vec::new();
    }
    input
        .lines()
        .take(MAX_DIAGNOSTIC_RECORDS)
        .filter_map(|line| {
            let lower = line.to_ascii_lowercase();
            if !lower.contains("parse error")
                && !lower.contains("fatal error")
                && !lower.starts_with("errors parsing")
            {
                return None;
            }
            let mut file = None;
            let mut line_no = None;
            if let Some(at) = lower.rfind(" in ") {
                let tail = &line[at + 4..];
                if let Some(n) = tail.to_ascii_lowercase().rfind(" on line ") {
                    file = Some(tail[..n].trim().to_owned());
                    line_no = tail[n + 9..].trim().trim_end_matches('.').parse().ok()
                } else {
                    file = Some(tail.trim().to_owned())
                }
            } else if lower.starts_with("errors parsing ") {
                file = Some(line["Errors parsing ".len()..].trim().to_owned())
            }
            Some(ToolDiagnostic {
                tool: "php -l".into(),
                code: Some("PHP_PARSE_ERROR".into()),
                message: line.chars().take(4096).collect(),
                file,
                line: line_no,
                column: None,
                severity: Some("error".into()),
            })
        })
        .collect()
}
pub fn parse_php_static_analysis_json(input: &str) -> Vec<ToolDiagnostic> {
    if input.len() > MAX_EXTERNAL_DIAGNOSTIC_BYTES {
        return Vec::new();
    }
    let Ok(root) = serde_json::from_str::<Value>(input) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    if let Some(files) = root.get("files").and_then(Value::as_object) {
        for (file, d) in files.iter().take(MAX_DIAGNOSTIC_RECORDS) {
            if let Some(errors) = d.get("errors").and_then(Value::as_array) {
                for e in errors.iter().take(64) {
                    push_php_diag(e, Some(file), "phpstan", &mut out)
                }
            }
        }
    }
    let issues = root
        .as_array()
        .or_else(|| root.get("issues").and_then(Value::as_array))
        .or_else(|| root.get("errors").and_then(Value::as_array));
    if let Some(items) = issues {
        for e in items
            .iter()
            .take(MAX_DIAGNOSTIC_RECORDS.saturating_sub(out.len()))
        {
            push_php_diag(e, None, "php-static-analysis", &mut out)
        }
    }
    out
}
fn push_php_diag(v: &Value, default_file: Option<&str>, tool: &str, out: &mut Vec<ToolDiagnostic>) {
    let Some(message) = v
        .get("message")
        .and_then(Value::as_str)
        .or_else(|| v.as_str())
    else {
        return;
    };
    out.push(ToolDiagnostic {
        tool: tool.into(),
        code: v
            .get("type")
            .and_then(Value::as_str)
            .or_else(|| v.get("identifier").and_then(Value::as_str))
            .map(str::to_owned),
        message: message.chars().take(4096).collect(),
        file: v
            .get("file")
            .or_else(|| v.get("file_path"))
            .or_else(|| v.get("file_name"))
            .and_then(Value::as_str)
            .map(str::to_owned)
            .or_else(|| default_file.map(str::to_owned)),
        line: v
            .get("line")
            .or_else(|| v.get("line_from"))
            .and_then(Value::as_u64)
            .map(|n| n as usize),
        column: v.get("column").and_then(Value::as_u64).map(|n| n as usize),
        severity: Some("error".into()),
    })
}
pub fn parse_html_lint_json(input: &str) -> Vec<ToolDiagnostic> {
    parse_tool_diagnostics("html-lint", input)
}
pub fn parse_css_stylelint_json(input: &str) -> Vec<ToolDiagnostic> {
    if input.len() > MAX_EXTERNAL_DIAGNOSTIC_BYTES {
        return Vec::new();
    }
    let Ok(root) = serde_json::from_str::<Value>(input) else {
        return Vec::new();
    };
    let Some(files) = root.as_array() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for file in files.iter().take(MAX_DIAGNOSTIC_RECORDS) {
        let path = file
            .get("source")
            .and_then(Value::as_str)
            .map(str::to_owned);
        let Some(warnings) = file.get("warnings").and_then(Value::as_array) else {
            continue;
        };
        for w in warnings.iter().take(128) {
            let Some(message) = w.get("text").and_then(Value::as_str) else {
                continue;
            };
            out.push(ToolDiagnostic {
                tool: "stylelint".into(),
                code: w.get("rule").and_then(Value::as_str).map(str::to_owned),
                message: message.chars().take(4096).collect(),
                file: path.clone(),
                line: w.get("line").and_then(Value::as_u64).map(|n| n as usize),
                column: w.get("column").and_then(Value::as_u64).map(|n| n as usize),
                severity: w.get("severity").and_then(Value::as_str).map(str::to_owned),
            })
        }
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SqlValidationIssue {
    pub code: String,
    pub message: String,
    pub line: Option<usize>,
}
#[derive(Debug, Clone, Default)]
pub struct SqlSchema {
    tables: BTreeMap<String, BTreeSet<String>>,
}
impl SqlSchema {
    pub fn from_ddl(ddl: &str) -> Result<Self, Vec<SqlValidationIssue>> {
        if ddl.len() > MAX_EXTERNAL_DIAGNOSTIC_BYTES {
            return Err(vec![sql_limit("schema SQL")]);
        }
        let parsed = parse(CodeLanguage::Sql, ddl).map_err(|e| {
            vec![SqlValidationIssue {
                code: "parse".into(),
                message: e,
                line: None,
            }]
        })?;
        let issues = parsed
            .issues()
            .into_iter()
            .map(|i| SqlValidationIssue {
                code: "syntax".into(),
                message: format!("SQL syntax {} at {}:{}", i.kind, i.row, i.column),
                line: Some(i.row),
            })
            .collect::<Vec<_>>();
        if !issues.is_empty() {
            return Err(issues);
        }
        let mut schema = Self::default();
        for stmt in ddl.split(';').take(MAX_DIAGNOSTIC_RECORDS) {
            let low = stmt.to_ascii_lowercase();
            let Some(at) = low.find("create table") else {
                continue;
            };
            let Some(open_rel) = stmt[at..].find('(') else {
                continue;
            };
            let before = stmt[at + "create table".len()..at + open_rel].trim();
            let before = if before.to_ascii_lowercase().starts_with("if not exists") {
                before["if not exists".len()..].trim()
            } else {
                before
            };
            let table = before
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_matches(|c: char| c == '"' || c == '[' || c == ']');
            if table.is_empty() || schema.tables.len() >= 256 {
                continue;
            }
            let body = at + open_rel + 1;
            let Some(close_rel) = stmt[body..].rfind(')') else {
                continue;
            };
            let mut columns = BTreeSet::new();
            for def in split_sql_top_level(&stmt[body..body + close_rel]) {
                let col = def
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .trim_matches(|c: char| c == '"' || c == '[' || c == ']');
                if col.is_empty()
                    || matches!(
                        col.to_ascii_lowercase().as_str(),
                        "primary" | "foreign" | "constraint" | "unique" | "check"
                    )
                {
                    continue;
                }
                if columns.len() < 512 {
                    columns.insert(col.to_ascii_lowercase());
                }
            }
            schema.tables.insert(table.to_ascii_lowercase(), columns);
        }
        Ok(schema)
    }
    pub fn table_count(&self) -> usize {
        self.tables.len()
    }
    pub fn validate_query(&self, query: &str) -> Vec<SqlValidationIssue> {
        if query.len() > MAX_EXTERNAL_DIAGNOSTIC_BYTES {
            return vec![sql_limit("query SQL")];
        }
        let parsed = match parse(CodeLanguage::Sql, query) {
            Ok(p) => p,
            Err(e) => {
                return vec![SqlValidationIssue {
                    code: "parse".into(),
                    message: e,
                    line: None,
                }]
            }
        };
        let syntax = parsed
            .issues()
            .into_iter()
            .map(|i| SqlValidationIssue {
                code: "syntax".into(),
                message: format!("SQL syntax {} at {}:{}", i.kind, i.row, i.column),
                line: Some(i.row),
            })
            .collect::<Vec<_>>();
        if !syntax.is_empty() {
            return syntax;
        }
        let tokens = sql_identifier_tokens(query);
        let mut refs = Vec::new();
        for (i, (w, _)) in tokens.iter().enumerate() {
            if matches!(w.as_str(), "from" | "join") {
                if let Some((name, at)) = tokens.get(i + 1) {
                    refs.push((name.clone(), *at))
                }
            }
        }
        let mut issues = Vec::new();
        for (table, at) in &refs {
            if !self.tables.contains_key(table) {
                issues.push(SqlValidationIssue {
                    code: "unknown_table".into(),
                    message: format!("table '{table}' is not in supplied schema"),
                    line: Some(query[..*at].bytes().filter(|b| *b == b'\n').count() + 1),
                })
            }
        }
        if refs.len() == 1 {
            let low = query.to_ascii_lowercase();
            if let (Some(sel), Some(from)) = (low.find("select"), low.find("from")) {
                if let Some(cols) = self.tables.get(&refs[0].0) {
                    for item in query[sel + 6..from].split(',').take(256) {
                        let expr = item
                            .split_whitespace()
                            .take_while(|w| !w.eq_ignore_ascii_case("as"))
                            .collect::<Vec<_>>()
                            .join(" ");
                        let name = expr
                            .trim()
                            .rsplit('.')
                            .next()
                            .unwrap_or("")
                            .trim_matches('"');
                        if name != "*"
                            && simple_sql_name(name)
                            && !cols.contains(&name.to_ascii_lowercase())
                        {
                            issues.push(SqlValidationIssue {
                                code: "unknown_column".into(),
                                message: format!("column '{name}' is not in table '{}'", refs[0].0),
                                line: Some(1),
                            })
                        }
                    }
                }
            }
        }
        issues
    }
}
fn sql_limit(what: &str) -> SqlValidationIssue {
    SqlValidationIssue {
        code: "input_limit".into(),
        message: format!("{what} exceeds 1 MiB"),
        line: None,
    }
}
fn split_sql_top_level(input: &str) -> Vec<&str> {
    let (mut out, mut depth, mut start) = (Vec::new(), 0usize, 0usize);
    for (i, c) in input.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                out.push(&input[start..i]);
                start = i + 1
            }
            _ => {}
        }
    }
    out.push(&input[start..]);
    out
}
fn sql_identifier_tokens(input: &str) -> Vec<(String, usize)> {
    let (mut out, mut i) = (Vec::new(), 0usize);
    let b = input.as_bytes();
    while i < b.len() {
        if b[i].is_ascii_alphabetic() || b[i] == b'_' || b[i] == b'"' {
            let start = i;
            let quoted = b[i] == b'"';
            if quoted {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    i += 1
                }
                if i < b.len() {
                    i += 1
                }
            } else {
                while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_' || b[i] == b'.')
                {
                    i += 1
                }
            }
            let id = input[start..i].trim_matches('"').to_ascii_lowercase();
            if !id.is_empty() {
                out.push((id, start))
            }
        } else {
            i += 1
        }
    }
    out
}
fn simple_sql_name(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.')
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SandboxedToolResult {
    pub exit_code: Option<i32>,
    pub timed_out: bool,
    pub stdout: String,
    pub stderr: String,
}
pub fn run_tool_in_shm(
    program: &std::ffi::OsStr,
    args: &[String],
    files: &[(&str, &str)],
) -> Result<SandboxedToolResult, String> {
    if !Path::new("/dev/shm").is_dir() {
        return Err("/dev/shm unavailable".into());
    }
    if files.iter().map(|(_, s)| s.len()).sum::<usize>() > MAX_EXTERNAL_DIAGNOSTIC_BYTES {
        return Err("tool inputs exceed 1 MiB".into());
    }
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let scratch = Path::new("/dev/shm").join(format!(
        "air-polyglot-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    fs::create_dir(&scratch).map_err(|e| e.to_string())?;
    let result = (|| {
        for (name, body) in files {
            if name.is_empty()
                || name.contains('/')
                || name.contains('\\')
                || *name == "."
                || *name == ".."
            {
                return Err("input filename must be basename".into());
            }
            fs::write(scratch.join(name), body).map_err(|e| e.to_string())?
        }
        let argv: Vec<std::ffi::OsString> = args
            .iter()
            .map(|a| {
                let mut v = a.clone();
                for (name, _) in files {
                    v = v.replace(
                        &format!("{{{name}}}"),
                        &scratch.join(name).to_string_lossy(),
                    )
                }
                std::ffi::OsString::from(v)
            })
            .collect();
        let mut cfg = crate::sandbox::SandboxConfig::new(&scratch);
        cfg.require_landlock(true);
        cfg.cpu_seconds = 5;
        cfg.address_space_bytes = 512 * 1024 * 1024;
        cfg.file_size_bytes = 16 * 1024 * 1024;
        cfg.wall_timeout = std::time::Duration::from_secs(10);
        cfg.max_output_bytes = MAX_EXTERNAL_DIAGNOSTIC_BYTES;
        let o = crate::sandbox::run_sandboxed(program, &argv, &cfg).map_err(|e| e.to_string())?;
        Ok(SandboxedToolResult {
            exit_code: o.status.code(),
            timed_out: o.timed_out,
            stdout: String::from_utf8_lossy(&o.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
        })
    })();
    let _ = fs::remove_dir_all(&scratch);
    result
}
pub fn run_php_lint_sandboxed(source: &str) -> Result<Vec<ToolDiagnostic>, String> {
    let r = run_tool_in_shm(
        std::ffi::OsStr::new("php"),
        &[
            "-l".into(),
            "-d".into(),
            "html_errors=0".into(),
            "{input.php}".into(),
        ],
        &[("input.php", source)],
    )?;
    Ok(parse_php_lint_output(&format!(
        "{}\n{}",
        r.stdout, r.stderr
    )))
}

#[cfg(test)]
mod expanded_diagnostic_tests {
    use super::*;
    #[test]
    fn pytest_report() {
        let j = r#"{"tests":[{"nodeid":"ok","outcome":"passed"},{"nodeid":"bad","outcome":"failed","call":{"crash":{"path":"test.py","lineno":12,"message":"assert"}}}]}"#;
        let d = parse_pytest_json(j);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].line, Some(12))
    }
    #[test]
    fn php_outputs() {
        let d = parse_php_lint_output("PHP Parse error: syntax in /tmp/a.php on line 8");
        assert_eq!(d[0].line, Some(8));
        let j = r#"{"files":{"src/A.php":{"errors":[{"message":"Undefined variable","line":3}]}}}"#;
        assert_eq!(
            parse_php_static_analysis_json(j)[0].file.as_deref(),
            Some("src/A.php")
        )
    }
    #[test]
    fn html_css_outputs() {
        let h = r#"[{"filePath":"index.html","messages":[{"ruleId":"rule","severity":2,"message":"space","line":2,"column":1}]}]"#;
        assert_eq!(parse_html_lint_json(h).len(), 1);
        let c = r#"[{"source":"a.css","warnings":[{"line":4,"column":2,"rule":"no-color","severity":"error","text":"bad"}]}]"#;
        assert_eq!(
            parse_css_stylelint_json(c)[0].code.as_deref(),
            Some("no-color")
        )
    }
    #[test]
    fn sql_schema_checks() {
        let schema = SqlSchema::from_ddl("CREATE TABLE users (id INTEGER, name TEXT);").unwrap();
        assert_eq!(schema.table_count(), 1);
        assert!(schema
            .validate_query("SELECT email FROM users")
            .iter()
            .any(|e| e.code == "unknown_column"));
        assert!(schema
            .validate_query("SELECT * FROM missing")
            .iter()
            .any(|e| e.code == "unknown_table"));
        assert!(schema.validate_query("SELECT id FROM users").is_empty())
    }
}
