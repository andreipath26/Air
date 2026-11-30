//! Optional compiler-language metadata and syntax indexing for JVM/native enterprise languages.
//!
//! The parsers are local, deterministic tree-sitter grammars. They retain declaration
//! signatures only; function bodies are omitted from prompt context and AIRW indexes.
use crate::ast_index::{AstIndexError, AstSymbol};
use tree_sitter::{Language as TsLanguage, Node, Parser};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnterpriseLanguage {
    Java,
    CSharp,
    Kotlin,
    Swift,
}

impl EnterpriseLanguage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Java => "java",
            Self::CSharp => "csharp",
            Self::Kotlin => "kotlin",
            Self::Swift => "swift",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "java" => Some(Self::Java),
            "csharp" | "c#" | "cs" => Some(Self::CSharp),
            "kotlin" | "kt" | "kts" => Some(Self::Kotlin),
            "swift" => Some(Self::Swift),
            _ => None,
        }
    }

    pub fn from_path(path: &str) -> Option<Self> {
        match path.rsplit('.').next()?.to_ascii_lowercase().as_str() {
            "java" => Some(Self::Java),
            "cs" => Some(Self::CSharp),
            "kt" | "kts" => Some(Self::Kotlin),
            "swift" => Some(Self::Swift),
            _ => None,
        }
    }

    fn grammar(self) -> TsLanguage {
        match self {
            Self::Java => tree_sitter_java::LANGUAGE.into(),
            Self::CSharp => tree_sitter_c_sharp::LANGUAGE.into(),
            Self::Kotlin => tree_sitter_kotlin_ng::LANGUAGE.into(),
            Self::Swift => tree_sitter_swift::LANGUAGE.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError(pub String);
impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for ParseError {}

/// Parse declarations with the language's native grammar, then normalize them
/// to the same signature-only record used by the AIRW AST index.
pub fn extract_symbols(
    language: EnterpriseLanguage,
    file: &str,
    source: &str,
) -> Result<Vec<AstSymbol>, ParseError> {
    let mut parser = Parser::new();
    let grammar = language.grammar();
    parser.set_language(&grammar).map_err(|error| {
        ParseError(format!(
            "{} grammar setup failed: {error}",
            language.as_str()
        ))
    })?;
    let tree = parser
        .parse(source, None)
        .ok_or_else(|| ParseError("tree-sitter parse was cancelled".into()))?;
    let mut symbols = Vec::new();
    visit(tree.root_node(), source, file, language, &mut symbols);
    symbols.sort_by(|a, b| (&a.file, &a.name, &a.kind).cmp(&(&b.file, &b.name, &b.kind)));
    symbols.dedup_by(|a, b| a.file == b.file && a.name == b.name && a.kind == b.kind);
    Ok(symbols)
}

fn visit(
    node: Node<'_>,
    source: &str,
    file: &str,
    language: EnterpriseLanguage,
    output: &mut Vec<AstSymbol>,
) {
    if let Some(kind) = declaration_kind(language, node.kind()) {
        if let Some(name_node) = node
            .child_by_field_name("name")
            .or_else(|| find_name_node(node))
        {
            let name = name_node.utf8_text(source.as_bytes()).unwrap_or("").trim();
            if !name.is_empty() {
                let end = node
                    .child_by_field_name("body")
                    .map(|body| body.start_byte())
                    .unwrap_or(node.end_byte());
                let start = node.start_byte().min(end);
                let signature = source
                    .get(start..end)
                    .unwrap_or("")
                    .trim()
                    .trim_end_matches('{')
                    .trim()
                    .to_owned();
                if !signature.is_empty() && signature.len() <= 4096 {
                    output.push(AstSymbol {
                        language: language.as_str().to_owned(),
                        file: file.to_owned(),
                        kind: kind.to_owned(),
                        name: name.to_owned(),
                        signature,
                    });
                }
            }
        }
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        visit(child, source, file, language, output);
    }
}

fn declaration_kind(language: EnterpriseLanguage, node_kind: &str) -> Option<&'static str> {
    match (language, node_kind) {
        (EnterpriseLanguage::Java, "method_declaration" | "constructor_declaration") => {
            Some("function")
        }
        (EnterpriseLanguage::Java, "class_declaration" | "record_declaration") => Some("class"),
        (EnterpriseLanguage::Java, "interface_declaration") => Some("interface"),
        (EnterpriseLanguage::Java, "enum_declaration") => Some("enum"),
        (
            EnterpriseLanguage::CSharp,
            "method_declaration" | "constructor_declaration" | "local_function_statement",
        ) => Some("function"),
        (EnterpriseLanguage::CSharp, "class_declaration" | "record_declaration") => Some("class"),
        (EnterpriseLanguage::CSharp, "interface_declaration") => Some("interface"),
        (EnterpriseLanguage::CSharp, "struct_declaration") => Some("struct"),
        (EnterpriseLanguage::CSharp, "enum_declaration") => Some("enum"),
        (EnterpriseLanguage::Kotlin, "function_declaration") => Some("function"),
        (EnterpriseLanguage::Kotlin, "class_declaration" | "object_declaration") => Some("class"),
        (EnterpriseLanguage::Kotlin, "interface_declaration") => Some("interface"),
        (EnterpriseLanguage::Swift, "function_declaration" | "init_declaration") => {
            Some("function")
        }
        (EnterpriseLanguage::Swift, "class_declaration") => Some("class"),
        (EnterpriseLanguage::Swift, "protocol_declaration") => Some("interface"),
        (EnterpriseLanguage::Swift, "struct_declaration") => Some("struct"),
        (EnterpriseLanguage::Swift, "enum_declaration") => Some("enum"),
        _ => None,
    }
}

fn find_name_node<'tree>(node: Node<'tree>) -> Option<Node<'tree>> {
    let mut cursor = node.walk();
    let found = node.children(&mut cursor).find(|child| {
        matches!(
            child.kind(),
            "identifier" | "type_identifier" | "simple_identifier" | "user_type"
        )
    });
    found
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompilerDiagnostic {
    pub tool: &'static str,
    pub file: Option<String>,
    pub line: Option<usize>,
    pub column: Option<usize>,
    pub severity: String,
    pub code: Option<String>,
    pub message: String,
}

/// Parse the stable location/severity shape common to javac, kotlinc, swiftc
/// and MSBuild/dotnet diagnostics. Tool output is text, not a claimed JSON API.
pub fn parse_text_diagnostics(tool: &'static str, output: &str) -> Vec<CompilerDiagnostic> {
    const MAX_LINES: usize = 20_000;
    const MAX_LINE_BYTES: usize = 16_384;
    output
        .lines()
        .take(MAX_LINES)
        .filter_map(|line| {
            if line.len() > MAX_LINE_BYTES {
                return None;
            }
            let (location, rest) = line.split_once(": ")?;
            let (severity_and_code, detail) = rest.split_once(": ").unwrap_or((rest, ""));
            let mut words = severity_and_code.split_whitespace();
            let severity = words.next()?;
            if !matches!(severity, "error" | "warning" | "note" | "info") {
                return None;
            }
            let trailing = words.collect::<Vec<_>>().join(" ");
            let combined = if trailing.is_empty() {
                detail.to_owned()
            } else if detail.is_empty() {
                trailing
            } else {
                format!("{trailing}: {detail}")
            };
            let (file, line_no, column) = parse_location(location)?;
            let (message, code) = split_code(combined.trim());
            Some(CompilerDiagnostic {
                tool,
                file: Some(file),
                line: Some(line_no),
                column,
                severity: severity.to_owned(),
                code,
                message: message.to_owned(),
            })
        })
        .collect()
}

fn parse_location(location: &str) -> Option<(String, usize, Option<usize>)> {
    if let Some(open) = location.rfind('(') {
        if location.ends_with(')') {
            let file = &location[..open];
            let coordinates = &location[open + 1..location.len() - 1];
            let (line, column) = coordinates.split_once(',')?;
            let line = line.parse::<usize>().ok()?;
            let column = column.parse::<usize>().ok()?;
            if !file.is_empty() && line > 0 && column > 0 {
                return Some((file.to_owned(), line, Some(column)));
            }
        }
    }
    // Splitting from the right preserves Windows drive-letter and colon paths.
    let (prefix, last) = location.rsplit_once(':')?;
    let number = last.parse::<usize>().ok()?;
    if number == 0 {
        return None;
    }
    if let Some((file, line)) = prefix.rsplit_once(':') {
        if let Ok(line) = line.parse::<usize>() {
            if line > 0 {
                return Some((file.to_owned(), line, Some(number)));
            }
        }
    }
    (!prefix.is_empty()).then(|| (prefix.to_owned(), number, None))
}

fn split_code(message: &str) -> (&str, Option<String>) {
    if let Some(rest) = message.strip_prefix('[') {
        if let Some(end) = rest.find(']') {
            let code = &rest[..end];
            if !code.is_empty() && code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
                return (rest[end + 1..].trim(), Some(code.to_owned()));
            }
        }
    }
    if let Some((prefix, rest)) = message.split_once(": ") {
        if prefix.starts_with("CS") && prefix[2..].bytes().all(|b| b.is_ascii_digit()) {
            return (rest, Some(prefix.to_owned()));
        }
    }
    (message, None)
}

/// javac emits text diagnostics by default; Gradle's reports vary by plugin and
/// version, so callers may pass only line-oriented diagnostics with locations.
pub fn parse_java_diagnostics(output: &str) -> Vec<CompilerDiagnostic> {
    parse_text_diagnostics("javac/gradle", output)
}
pub fn parse_dotnet_diagnostics(output: &str) -> Vec<CompilerDiagnostic> {
    parse_text_diagnostics("dotnet/msbuild", output)
}
pub fn parse_kotlin_diagnostics(output: &str) -> Vec<CompilerDiagnostic> {
    parse_text_diagnostics("kotlinc", output)
}
pub fn parse_swift_diagnostics(output: &str) -> Vec<CompilerDiagnostic> {
    parse_text_diagnostics("swiftc", output)
}

/// Adapt normalized declarations to the core index error contract.
pub fn extract_for_index(
    language: &str,
    file: &str,
    source: &str,
) -> Result<Vec<AstSymbol>, AstIndexError> {
    let language = EnterpriseLanguage::from_name(language).ok_or(AstIndexError::InvalidLanguage)?;
    extract_symbols(language, file, source).map_err(|_| AstIndexError::InvalidLanguage)
}

/// Result of an optional native compiler check performed through air-core's
/// rootless seccomp/Landlock runner. A missing compiler is reported as None.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SandboxedCompilerRun {
    pub language: EnterpriseLanguage,
    pub success: bool,
    pub timed_out: bool,
    pub status_code: Option<i32>,
    pub diagnostics: Vec<CompilerDiagnostic>,
    pub stdout: String,
    pub stderr: String,
    pub enforcement: crate::sandbox::EnforcementReport,
}

/// Resolve a system toolchain on PATH, write a small source probe to tmpfs,
/// and run a non-executing compile/type-check under the shared AIR sandbox.
///
/// Toolchains are optional. If the binary is absent, returns Ok(None). The
/// scratch tree must be /dev/shm and Landlock is required; kernels that cannot
/// enforce Landlock fail closed. No project build scripts, annotation
/// processors, network access, or generated program execution is enabled.
pub fn run_sandboxed_compiler_probe(
    language: EnterpriseLanguage,
) -> std::io::Result<Option<SandboxedCompilerRun>> {
    use std::{
        ffi::OsString,
        path::{Path, PathBuf},
        sync::atomic::{AtomicU64, Ordering},
        time::Duration,
    };
    static NEXT: AtomicU64 = AtomicU64::new(0);

    let (candidates, file_name, source) = match language {
        EnterpriseLanguage::Java => (
            &["javac"][..],
            "AirProbe.java",
            "final class AirProbe { static int answer() { return 42; } }",
        ),
        EnterpriseLanguage::CSharp => (
            &["mcs", "csc"][..],
            "AirProbe.cs",
            "internal static class AirProbe { internal static int Answer() => 42; }",
        ),
        EnterpriseLanguage::Kotlin => (
            &["kotlinc"][..],
            "AirProbe.kt",
            "object AirProbe { fun answer(): Int = 42 }",
        ),
        EnterpriseLanguage::Swift => (
            &["swift-frontend"][..],
            "AirProbe.swift",
            "struct AirProbe { static func answer() -> Int { 42 } }",
        ),
    };
    let Some(toolchain_program) = candidates.iter().find_map(|name| executable_on_path(name))
    else {
        return Ok(None);
    };
    // The distro kotlinc launcher is a shell script that forks Java, which the
    // strict sandbox intentionally blocks. Invoke the compiler main class in
    // the current process instead so only bounded pthread clones are needed.
    let mut kotlin_lib = None;
    let program = if language == EnterpriseLanguage::Kotlin {
        let canonical = std::fs::canonicalize(&toolchain_program)?;
        let lib = canonical
            .parent()
            .and_then(Path::parent)
            .map(|root| root.join("lib"));
        let Some(lib) = lib.filter(|path| path.join("kotlin-compiler.jar").is_file()) else {
            return Ok(None);
        };
        let Some(java) = executable_on_path("java") else {
            return Ok(None);
        };
        kotlin_lib = Some(lib);
        java
    } else {
        toolchain_program.clone()
    };

    let shm = Path::new("/dev/shm");
    let metadata = std::fs::symlink_metadata(shm)?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "/dev/shm must be a real directory",
        ));
    }
    let mut scratch = None;
    for _ in 0..16 {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let candidate = shm.join(format!("air-enterprise-{}-{id}", std::process::id()));
        match std::fs::create_dir(&candidate) {
            Ok(()) => {
                scratch = Some(candidate);
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    let scratch = scratch.ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "could not allocate /dev/shm compiler workspace",
        )
    })?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&scratch, std::fs::Permissions::from_mode(0o700))?;
    }
    let result = (|| {
        let source_path = scratch.join(file_name);
        let output_dir = scratch.join("out");
        std::fs::create_dir(&output_dir)?;
        std::fs::write(&source_path, source)?;
        let module_cache_dir = output_dir.join("module-cache");
        if language == EnterpriseLanguage::Swift {
            std::fs::create_dir(&module_cache_dir)?;
        }
        let output_file = output_dir.join(match language {
            EnterpriseLanguage::Java => "probe.class",
            EnterpriseLanguage::CSharp => "probe.dll",
            EnterpriseLanguage::Kotlin => "probe.jar",
            EnterpriseLanguage::Swift => "probe.swiftmodule",
        });
        let mut args: Vec<OsString> = match language {
            EnterpriseLanguage::Java => vec![
                "-J-XX:+UseSerialGC".into(),
                "-J-XX:ActiveProcessorCount=1".into(),
                "-J-XX:CICompilerCount=2".into(),
                "-J-Xint".into(),
                "-J-Xms16m".into(),
                "-J-Xmx256m".into(),
                "-J-XX:CompressedClassSpaceSize=64m".into(),
                "-J-XX:MaxMetaspaceSize=128m".into(),
                "-J-XX:ReservedCodeCacheSize=32m".into(),
                "-proc:none".into(),
                "-d".into(),
                output_dir.as_os_str().into(),
                source_path.as_os_str().into(),
            ],
            EnterpriseLanguage::CSharp
                if program.file_name().and_then(|name| name.to_str()) == Some("mcs") =>
            {
                vec![
                    "-target:library".into(),
                    format!("-out:{}", output_file.display()).into(),
                    source_path.as_os_str().into(),
                ]
            }
            EnterpriseLanguage::CSharp => vec![
                "/nologo".into(),
                "/target:library".into(),
                format!("/out:{}", output_file.display()).into(),
                source_path.as_os_str().into(),
            ],
            EnterpriseLanguage::Kotlin => {
                let lib = kotlin_lib
                    .as_ref()
                    .expect("Kotlin runtime resolved before scratch setup");
                vec![
                    "-XX:+UseSerialGC".into(),
                    "-XX:ActiveProcessorCount=1".into(),
                    "-XX:CICompilerCount=2".into(),
                    "-Xint".into(),
                    "-Xms16m".into(),
                    "-Xmx256m".into(),
                    "-XX:CompressedClassSpaceSize=64m".into(),
                    "-XX:MaxMetaspaceSize=128m".into(),
                    "-XX:ReservedCodeCacheSize=32m".into(),
                    "-cp".into(),
                    format!("{}/*", lib.display()).into(),
                    "org.jetbrains.kotlin.cli.jvm.K2JVMCompiler".into(),
                    "-d".into(),
                    output_file.as_os_str().into(),
                    source_path.as_os_str().into(),
                ]
            }
            EnterpriseLanguage::Swift => vec![
                "-typecheck".into(),
                "-module-cache-path".into(),
                module_cache_dir.as_os_str().into(),
                source_path.as_os_str().into(),
            ],
        };
        // Pin compiler path and its directory as read-only runtime inputs.
        let mut config = crate::sandbox::SandboxConfig::new(&scratch);
        config.require_landlock(true);
        if let Some(parent) = program.parent() {
            config.allow_readonly_path(PathBuf::from(parent));
        }
        if let Some(lib) = &kotlin_lib {
            config.allow_readonly_path(lib.clone());
        }
        config.cpu_seconds = 20;
        config.address_space_bytes = 2 * 1024 * 1024 * 1024;
        config.file_size_bytes = 64 * 1024 * 1024;
        config.wall_timeout = Duration::from_secs(45);
        // Swift cold module-cache initialization on a shared CI runner can
        // exceed the generic wall budget. Keep CPU and memory bounded and
        // avoid the swiftc driver, which requires child process creation.
        if language == EnterpriseLanguage::Swift {
            config.cpu_seconds = 60;
            config.wall_timeout = Duration::from_secs(120);
            config.address_space_bytes = 3 * 1024 * 1024 * 1024;
        }
        config.max_output_bytes = 512 * 1024;
        let environment = if language == EnterpriseLanguage::Swift {
            vec![
                (OsString::from("HOME"), scratch.as_os_str().to_owned()),
                (OsString::from("TMPDIR"), scratch.as_os_str().to_owned()),
                (
                    OsString::from("XDG_CACHE_HOME"),
                    output_dir.as_os_str().to_owned(),
                ),
            ]
        } else {
            Vec::new()
        };
        let output =
            crate::sandbox::run_sandboxed_with_env(&program, &args, &environment, &config)?;
        args.clear();
        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        let combined = format!("{stdout}\n{stderr}");
        let diagnostics = match language {
            EnterpriseLanguage::Java => parse_java_diagnostics(&combined),
            EnterpriseLanguage::CSharp => parse_dotnet_diagnostics(&combined),
            EnterpriseLanguage::Kotlin => parse_kotlin_diagnostics(&combined),
            EnterpriseLanguage::Swift => parse_swift_diagnostics(&combined),
        };
        Ok(SandboxedCompilerRun {
            language,
            success: output.status.success() && !output.timed_out,
            timed_out: output.timed_out,
            status_code: output.status.code(),
            diagnostics,
            stdout,
            stderr,
            enforcement: output.enforcement,
        })
    })();
    // The workspace is uniquely created by this call; remove only that exact path.
    let cleanup = std::fs::remove_dir_all(&scratch);
    match (result, cleanup) {
        (Err(error), _) => Err(error),
        (Ok(_), Err(error)) => Err(error),
        (Ok(result), Ok(())) => Ok(Some(result)),
    }
}

fn executable_on_path(name: &str) -> Option<std::path::PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|dir| dir.join(name))
        .find(|path| {
            std::fs::metadata(path)
                .map(|metadata| metadata.is_file())
                .unwrap_or(false)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_enterprise_grammars_parse_and_index_signatures() {
        for (language, file, source, expected) in [
            (
                EnterpriseLanguage::Java,
                "A.java",
                "class A { int answer() { return 42; } }",
                "answer",
            ),
            (
                EnterpriseLanguage::CSharp,
                "A.cs",
                "class A { int Answer() { return 42; } }",
                "Answer",
            ),
            (
                EnterpriseLanguage::Kotlin,
                "A.kt",
                "class A { fun answer(): Int = 42 }",
                "answer",
            ),
            (
                EnterpriseLanguage::Swift,
                "A.swift",
                "struct A { func answer() -> Int { 42 } }",
                "answer",
            ),
        ] {
            let symbols = extract_symbols(language, file, source).unwrap();
            assert!(
                symbols.iter().any(|symbol| symbol.name == expected),
                "missing {expected} for {language:?}"
            );
            assert!(symbols
                .iter()
                .all(|symbol| !symbol.signature.contains("return 42")));
        }
    }

    #[test]
    fn maps_paths_and_aliases() {
        assert_eq!(
            EnterpriseLanguage::from_path("src/Main.KT"),
            Some(EnterpriseLanguage::Kotlin)
        );
        assert_eq!(
            EnterpriseLanguage::from_name("C#"),
            Some(EnterpriseLanguage::CSharp)
        );
        assert_eq!(
            EnterpriseLanguage::from_path("Sources/App.swift"),
            Some(EnterpriseLanguage::Swift)
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn available_enterprise_compilers_run_in_the_tmpfs_sandbox() {
        for language in [
            EnterpriseLanguage::Java,
            EnterpriseLanguage::CSharp,
            EnterpriseLanguage::Kotlin,
            EnterpriseLanguage::Swift,
        ] {
            match run_sandboxed_compiler_probe(language) {
                Ok(Some(run)) => {
                    assert!(run.success, "{language:?} compiler check failed (status={:?}, timed_out={}, enforcement={:?}); stdout={:?}; stderr={:?}", run.status_code, run.timed_out, run.enforcement, run.stdout, run.stderr);
                    assert_eq!(
                        run.enforcement.landlock,
                        crate::sandbox::Enforcement::Enforced
                    );
                    assert_eq!(
                        run.enforcement.seccomp,
                        crate::sandbox::Enforcement::Enforced
                    );
                }
                Ok(None) => {} // Toolchain is optional on the Linux CI image.
                Err(error) if error.kind() == std::io::ErrorKind::Unsupported => {} // Fail-closed on kernels without Landlock.
                Err(error) => panic!("{language:?} sandbox probe failed: {error}"),
            }
        }
    }

    #[test]
    fn parses_tool_diagnostics_without_treating_them_as_json() {
        let javac = parse_java_diagnostics("src/Main.java:12: error: cannot find symbol");
        assert_eq!(javac[0].line, Some(12));
        let dotnet = parse_dotnet_diagnostics("src/Program.cs(8,4): error CS1002: ; expected");
        assert_eq!(dotnet[0].line, Some(8));
        assert_eq!(dotnet[0].column, Some(4));
        assert_eq!(dotnet[0].code.as_deref(), Some("CS1002"));
        let swift = parse_swift_diagnostics("Sources/App.swift:4:7: error: cannot find type");
        assert_eq!(swift[0].column, Some(7));
        let kotlin = parse_kotlin_diagnostics("src/Main.kt:2:3: error: unresolved reference");
        assert_eq!(kotlin[0].code, None);
    }
}
