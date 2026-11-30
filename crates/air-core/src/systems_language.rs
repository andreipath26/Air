//! Tree-sitter-backed Tier-1 systems-language indexing for AIRW archives.
use air_weights::{ArchiveBuilder, ArchiveError, ArchiveReader};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, error::Error, fmt, fs, io, path::Path};
use tree_sitter::{Language as TsLanguage, Node, Parser};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SystemsLanguage {
    C,
    Cpp,
    Rust,
    Go,
    Bash,
}
impl SystemsLanguage {
    pub const ALL: [Self; 5] = [Self::C, Self::Cpp, Self::Rust, Self::Go, Self::Bash];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::C => "c",
            Self::Cpp => "cpp",
            Self::Rust => "rust",
            Self::Go => "go",
            Self::Bash => "bash",
        }
    }
    pub fn from_path(path: &str) -> Option<Self> {
        let extension = path.rsplit_once('.')?.1.to_ascii_lowercase();
        match extension.as_str() {
            "c" | "h" => Some(Self::C),
            "cc" | "cpp" | "cxx" | "hpp" | "hh" | "hxx" => Some(Self::Cpp),
            "rs" => Some(Self::Rust),
            "go" => Some(Self::Go),
            "sh" | "bash" => Some(Self::Bash),
            _ => None,
        }
    }
    fn grammar(self) -> TsLanguage {
        match self {
            Self::C => tree_sitter_c::LANGUAGE.into(),
            Self::Cpp => tree_sitter_cpp::LANGUAGE.into(),
            Self::Rust => tree_sitter_rust::LANGUAGE.into(),
            Self::Go => tree_sitter_go::LANGUAGE.into(),
            Self::Bash => tree_sitter_bash::LANGUAGE.into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LanguageSymbol {
    pub language: String,
    pub file: String,
    pub kind: String,
    pub name: String,
    /// Declaration prefix only; function bodies are excluded.
    pub signature: String,
}
#[derive(Debug)]
pub enum LanguageIndexError {
    Io(io::Error),
    Archive(ArchiveError),
    Json(serde_json::Error),
    Parser(String),
    UnsupportedLanguage,
}
impl fmt::Display for LanguageIndexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "language index I/O error: {e}"),
            Self::Archive(e) => write!(f, "language index archive error: {e}"),
            Self::Json(e) => write!(f, "language index JSON error: {e}"),
            Self::Parser(e) => write!(f, "tree-sitter parser setup failed: {e}"),
            Self::UnsupportedLanguage => f.write_str("unsupported systems language"),
        }
    }
}
impl Error for LanguageIndexError {}
impl From<io::Error> for LanguageIndexError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}
impl From<ArchiveError> for LanguageIndexError {
    fn from(e: ArchiveError) -> Self {
        Self::Archive(e)
    }
}
impl From<serde_json::Error> for LanguageIndexError {
    fn from(e: serde_json::Error) -> Self {
        Self::Json(e)
    }
}

fn declaration_kind(language: SystemsLanguage, kind: &str) -> Option<&'static str> {
    match language {
        SystemsLanguage::C | SystemsLanguage::Cpp => match kind {
            "function_definition" => Some("function"),
            "class_specifier" => Some("class"),
            "struct_specifier" => Some("struct"),
            "enum_specifier" => Some("enum"),
            _ => None,
        },
        SystemsLanguage::Rust => match kind {
            "function_item" => Some("function"),
            "struct_item" => Some("struct"),
            "enum_item" => Some("enum"),
            "trait_item" => Some("trait"),
            "impl_item" => Some("impl"),
            _ => None,
        },
        SystemsLanguage::Go => match kind {
            "function_declaration" => Some("function"),
            "method_declaration" => Some("method"),
            "type_declaration" => Some("type"),
            _ => None,
        },
        SystemsLanguage::Bash => match kind {
            "function_definition" => Some("function"),
            _ => None,
        },
    }
}

fn first_identifier(node: Node<'_>, source: &[u8]) -> Option<String> {
    if matches!(
        node.kind(),
        "identifier" | "type_identifier" | "field_identifier" | "word"
    ) {
        return node.utf8_text(source).ok().map(str::to_owned);
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if let Some(found) = first_identifier(child, source) {
            return Some(found);
        }
    }
    None
}
fn visit(
    node: Node<'_>,
    language: SystemsLanguage,
    file: &str,
    source: &[u8],
    out: &mut Vec<LanguageSymbol>,
) {
    if let Some(kind) = declaration_kind(language, node.kind()) {
        let name = node
            .child_by_field_name("name")
            .and_then(|n| first_identifier(n, source))
            .or_else(|| first_identifier(node, source));
        if let Some(name) = name {
            let end = node
                .child_by_field_name("body")
                .map(|body| body.start_byte())
                .unwrap_or(node.end_byte());
            let signature = source
                .get(node.start_byte()..end)
                .and_then(|s| std::str::from_utf8(s).ok())
                .unwrap_or("")
                .trim()
                .trim_end_matches('{')
                .trim()
                .to_owned();
            if !signature.is_empty() {
                out.push(LanguageSymbol {
                    language: language.as_str().to_owned(),
                    file: file.to_owned(),
                    kind: kind.to_owned(),
                    name,
                    signature,
                });
            }
        }
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        visit(child, language, file, source, out);
    }
}

/// Parse a source file and extract declaration signatures with the bundled grammar.
pub fn extract_symbols(
    language: SystemsLanguage,
    file: &str,
    source: &str,
) -> Result<Vec<LanguageSymbol>, LanguageIndexError> {
    let mut parser = Parser::new();
    let grammar = language.grammar();
    parser
        .set_language(&grammar)
        .map_err(|e| LanguageIndexError::Parser(e.to_string()))?;
    let tree = parser
        .parse(source, None)
        .ok_or_else(|| LanguageIndexError::Parser("parse cancelled".into()))?;
    let mut out = Vec::new();
    visit(
        tree.root_node(),
        language,
        file,
        source.as_bytes(),
        &mut out,
    );
    out.sort_by(|a, b| (&a.file, &a.name, &a.kind).cmp(&(&b.file, &b.name, &b.kind)));
    out.dedup_by(|a, b| a.file == b.file && a.name == b.name && a.kind == b.kind);
    Ok(out)
}

/// Incremental per-file symbol map, persisted in the AIRW memory-mappable format.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LanguageSymbolIndex {
    files: BTreeMap<String, Vec<LanguageSymbol>>,
}
impl LanguageSymbolIndex {
    pub fn update_file(
        &mut self,
        language: SystemsLanguage,
        file: &str,
        source: &str,
    ) -> Result<usize, LanguageIndexError> {
        let symbols = extract_symbols(language, file, source)?;
        let count = symbols.len();
        if count == 0 {
            self.files.remove(file);
        } else {
            self.files.insert(file.to_owned(), symbols);
        }
        Ok(count)
    }
    pub fn remove_file(&mut self, file: &str) -> bool {
        self.files.remove(file).is_some()
    }
    pub fn symbols(&self) -> impl Iterator<Item = &LanguageSymbol> {
        self.files.values().flatten()
    }
    pub fn write_airw(&self, path: impl AsRef<Path>) -> Result<(), LanguageIndexError> {
        let bytes = serde_json::to_vec(self)?;
        let mut builder = ArchiveBuilder::new("air-systems-ast-index");
        for language in SystemsLanguage::ALL {
            builder.add_language(language.as_str())?;
        }
        builder.add_section("symbols", "systems-ast-symbol-index", &bytes)?;
        let archive = builder.finish()?;
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let temp = path.with_extension(format!("airw.tmp-{}", std::process::id()));
        fs::write(&temp, archive)?;
        fs::rename(temp, path)?;
        Ok(())
    }
    pub fn open_mapped(
        path: impl AsRef<Path>,
    ) -> Result<MappedLanguageSymbolIndex, LanguageIndexError> {
        MappedLanguageSymbolIndex::open(path)
    }
}
pub struct MappedLanguageSymbolIndex {
    _archive: ArchiveReader,
    index: LanguageSymbolIndex,
}
impl MappedLanguageSymbolIndex {
    fn open(path: impl AsRef<Path>) -> Result<Self, LanguageIndexError> {
        let archive = ArchiveReader::open(path)?;
        let bytes = archive
            .section("symbols")
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "symbols section missing"))?;
        let index = serde_json::from_slice(bytes)?;
        Ok(Self {
            _archive: archive,
            index,
        })
    }
    pub fn is_memory_mapped(&self) -> bool {
        self._archive.is_memory_mapped()
    }
    pub fn symbols(&self) -> impl Iterator<Item = &LanguageSymbol> {
        self.index.symbols()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn indexes_system_declarations_with_grammar() {
        for (language, file, source, expected) in [
            (
                SystemsLanguage::C,
                "main.c",
                "int add(int a, int b) { return a+b; }",
                "add",
            ),
            (
                SystemsLanguage::Cpp,
                "main.cpp",
                "struct Box { int value; };",
                "Box",
            ),
            (
                SystemsLanguage::Rust,
                "lib.rs",
                "pub fn add(a: i32, b: i32) -> i32 { a+b }",
                "add",
            ),
            (
                SystemsLanguage::Go,
                "main.go",
                "package main\nfunc Add(a int, b int) int { return a+b }",
                "Add",
            ),
            (
                SystemsLanguage::Bash,
                "run.sh",
                "function deploy() { echo ready; }",
                "deploy",
            ),
        ] {
            let symbols = extract_symbols(language, file, source).unwrap();
            assert!(
                symbols.iter().any(|symbol| symbol.name == expected),
                "{language:?}: {symbols:?}"
            );
        }
    }
    #[test]
    fn extension_detection_is_explicit() {
        assert_eq!(
            SystemsLanguage::from_path("src/main.rs"),
            Some(SystemsLanguage::Rust)
        );
        assert_eq!(
            SystemsLanguage::from_path("script.sh"),
            Some(SystemsLanguage::Bash)
        );
        assert_eq!(SystemsLanguage::from_path("readme.md"), None);
    }
    #[test]
    fn writes_memory_mappable_airw_index() {
        let path = std::env::temp_dir().join(format!("air-systems-{}.airw", std::process::id()));
        let mut index = LanguageSymbolIndex::default();
        index
            .update_file(
                SystemsLanguage::Go,
                "main.go",
                "package main\nfunc Run() {}",
            )
            .unwrap();
        index.write_airw(&path).unwrap();
        let mapped = LanguageSymbolIndex::open_mapped(&path).unwrap();
        assert!(mapped.is_memory_mapped());
        assert_eq!(mapped.symbols().count(), 1);
        drop(mapped);
        let _ = fs::remove_file(path);
    }
}
