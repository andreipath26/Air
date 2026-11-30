//! Conservative bounded call graph for the C/C++/Rust/Go/Bash grammar cohort.
use crate::systems_language::{LanguageIndexError, SystemsLanguage};
use air_weights::{DependencyEdge, DependencyEdgeKind, DependencyGraph};
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::{Node, Parser};

pub const MAX_FILES: usize = 256;
pub const MAX_FILE_BYTES: usize = 256 * 1024;
pub const MAX_TOTAL_BYTES: usize = 2 * 1024 * 1024;
#[derive(Debug, Clone, Copy)]
pub struct SystemSource<'a> {
    pub path: &'a str,
    pub language: SystemsLanguage,
    pub text: &'a str,
}
#[derive(Debug)]
struct Function {
    language: SystemsLanguage,
    name: String,
    id: String,
    calls: BTreeSet<String>,
}
fn is_function(language: SystemsLanguage, kind: &str) -> bool {
    match language {
        SystemsLanguage::C | SystemsLanguage::Cpp => kind == "function_definition",
        SystemsLanguage::Rust => kind == "function_item",
        SystemsLanguage::Go => matches!(kind, "function_declaration" | "method_declaration"),
        SystemsLanguage::Bash => kind == "function_definition",
    }
}
fn text<'a>(node: Node<'_>, source: &'a str) -> &'a str {
    node.utf8_text(source.as_bytes()).unwrap_or("")
}
fn name(node: Node<'_>, source: &str, language: SystemsLanguage) -> Option<String> {
    let decl = node.child_by_field_name("name").or_else(|| {
        if matches!(language, SystemsLanguage::C | SystemsLanguage::Cpp) {
            node.child_by_field_name("declarator")
        } else {
            None
        }
    })?;
    let mut stack = vec![decl];
    while let Some(n) = stack.pop() {
        if matches!(
            n.kind(),
            "identifier" | "field_identifier" | "type_identifier" | "word"
        ) {
            return Some(text(n, source).to_owned());
        }
        for i in (0..n.child_count()).rev() {
            if let Some(c) = n.child(i) {
                stack.push(c);
            }
        }
    }
    None
}
fn call_target(node: Node<'_>, source: &str) -> Option<String> {
    let function = node
        .child_by_field_name("function")
        .or_else(|| node.child(0))?;
    let raw = text(function, source).trim();
    let last = raw.rsplit("::").next()?.rsplit('.').next()?.trim();
    let last = last.split('<').next()?.trim();
    (!last.is_empty() && last.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
        .then(|| last.to_owned())
}
fn visit(
    node: Node<'_>,
    source: &str,
    language: SystemsLanguage,
    path: &str,
    out: &mut Vec<Function>,
) {
    if is_function(language, node.kind()) {
        if let Some(name) = name(node, source, language) {
            let id = format!("{path}::{name}");
            let mut calls = BTreeSet::new();
            let mut stack = vec![node];
            while let Some(child) = stack.pop() {
                if child.id() != node.id() && is_function(language, child.kind()) {
                    continue;
                }
                if matches!(child.kind(), "call_expression" | "call" | "command") {
                    if let Some(target) = call_target(child, source) {
                        calls.insert(target);
                    }
                }
                for i in (0..child.child_count()).rev() {
                    if let Some(c) = child.child(i) {
                        stack.push(c);
                    }
                }
            }
            out.push(Function {
                language,
                name,
                id,
                calls,
            });
        }
    }
    for i in 0..node.child_count() {
        if let Some(child) = node.child(i) {
            visit(child, source, language, path, out);
        }
    }
}

/// Build conservative uniquely-resolved call edges. Ambiguous names remain unlinked.
pub fn index_sources(files: &[SystemSource<'_>]) -> Result<DependencyGraph, LanguageIndexError> {
    if files.is_empty() || files.len() > MAX_FILES {
        return Err(LanguageIndexError::UnsupportedLanguage);
    }
    let mut total = 0usize;
    let mut seen = BTreeSet::new();
    let mut functions = Vec::new();
    for file in files {
        if file.path.is_empty()
            || file.path.len() > 256
            || file.path.chars().any(char::is_control)
            || !seen.insert(file.path)
        {
            return Err(LanguageIndexError::UnsupportedLanguage);
        }
        if file.text.len() > MAX_FILE_BYTES {
            return Err(LanguageIndexError::UnsupportedLanguage);
        }
        total = total
            .checked_add(file.text.len())
            .ok_or(LanguageIndexError::UnsupportedLanguage)?;
        if total > MAX_TOTAL_BYTES {
            return Err(LanguageIndexError::UnsupportedLanguage);
        }
        let mut parser = Parser::new();
        let grammar = match file.language {
            SystemsLanguage::C => tree_sitter_c::LANGUAGE.into(),
            SystemsLanguage::Cpp => tree_sitter_cpp::LANGUAGE.into(),
            SystemsLanguage::Rust => tree_sitter_rust::LANGUAGE.into(),
            SystemsLanguage::Go => tree_sitter_go::LANGUAGE.into(),
            SystemsLanguage::Bash => tree_sitter_bash::LANGUAGE.into(),
        };
        parser
            .set_language(&grammar)
            .map_err(|e| LanguageIndexError::Parser(e.to_string()))?;
        let tree = parser
            .parse(file.text, None)
            .ok_or_else(|| LanguageIndexError::Parser("parse cancelled".into()))?;
        if tree.root_node().has_error() {
            return Err(LanguageIndexError::Parser(format!(
                "syntax error in {}",
                file.path
            )));
        }
        visit(
            tree.root_node(),
            file.text,
            file.language,
            file.path,
            &mut functions,
        );
    }
    let mut by_name = BTreeMap::<(SystemsLanguage, String), Vec<String>>::new();
    for f in &functions {
        by_name
            .entry((f.language, f.name.clone()))
            .or_default()
            .push(f.id.clone());
    }
    for ids in by_name.values_mut() {
        ids.sort();
        ids.dedup();
    }
    let mut edges = Vec::new();
    for f in functions {
        for call in f.calls {
            if let Some(targets) = by_name.get(&(f.language, call)) {
                if targets.len() == 1 {
                    edges.push(
                        DependencyEdge::new(
                            f.id.clone(),
                            targets[0].clone(),
                            DependencyEdgeKind::Calls,
                        )
                        .map_err(|_| LanguageIndexError::UnsupportedLanguage)?,
                    );
                }
            }
        }
    }
    DependencyGraph::new(edges).map_err(|_| LanguageIndexError::UnsupportedLanguage)
}

/// Apply the existing bounded two-hop slicer to a multilingual systems graph.
pub fn two_hop(
    graph: &DependencyGraph,
    target: &str,
    max_nodes: usize,
    max_edges: usize,
) -> Result<crate::dependency_slice::ContextSlice, crate::dependency_slice::DependencyError> {
    crate::dependency_slice::two_hop_slice(graph, target, max_nodes, max_edges)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn indexes_c_and_go_calls_and_reuses_bounded_slice() {
        let files = [
            SystemSource {
                path: "a.c",
                language: SystemsLanguage::C,
                text: "int helper() { return 1; } int run() { return helper(); }",
            },
            SystemSource {
                path: "b.go",
                language: SystemsLanguage::Go,
                text: "package main\nfunc next() {}\nfunc helper() { next() }",
            },
        ];
        let graph = index_sources(&files).unwrap();
        assert!(graph
            .edges()
            .iter()
            .any(|e| e.from == "a.c::run" && e.to == "a.c::helper"));
        assert!(graph
            .edges()
            .iter()
            .any(|e| e.from == "b.go::helper" && e.to == "b.go::next"));
        assert!(two_hop(&graph, "a.c::run", 16, 16)
            .unwrap()
            .nodes
            .contains(&"a.c::helper".to_string()));
    }
    #[test]
    fn rejects_ambiguous_call_targets() {
        let files = [
            SystemSource {
                path: "a.rs",
                language: SystemsLanguage::Rust,
                text: "fn helper() {} fn run() { helper(); }",
            },
            SystemSource {
                path: "b.rs",
                language: SystemsLanguage::Rust,
                text: "fn helper() {}",
            },
        ];
        let graph = index_sources(&files).unwrap();
        assert!(!graph.edges().iter().any(|e| e.from.ends_with("::run")));
    }
}
