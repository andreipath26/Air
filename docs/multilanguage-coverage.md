# Multilanguage parser and execution coverage

This table separates parser/diagnostic normalization from running a compiler or linter. A passing AIR CI test for a parser is not evidence that the corresponding external compiler ran.

| Language group | Parser and symbol/syntax checks | Diagnostic normalization | External compiler/linter executed by CI |
| --- | --- | --- | --- |
| Python | Tree-sitter parse; public symbol extraction | Ruff JSON; pytest-json-report failures | No |
| JavaScript | Tree-sitter parse; declaration/call smoke | ESLint-compatible JSON | No; Node.js is not a runtime dependency |
| TypeScript | Tree-sitter parse; declaration smoke | `tsc --pretty false` text format | No |
| SQL | Tree-sitter syntax; bounded supplied-schema table/column checks | Parser errors | No database engine |
| HTML | Tree-sitter parse; element smoke | HTML/ESLint-compatible JSON adapter | No |
| CSS | Tree-sitter parse; selector smoke | Stylelint JSON | No |
| Java | Tree-sitter symbols and signatures | javac/Gradle location and severity | Conditional javac compile probe |
| C# | Tree-sitter symbols and signatures | .NET diagnostics | Conditional mcs/csc compile probe |
| C++ | Systems-language grammar/index tests in the target branch | Systems diagnostic parser tests | No native compiler invocation in this language smoke |
| C | Systems-language grammar/index tests in the target branch | Systems diagnostic parser tests | No native compiler invocation in this language smoke |
| Bash/Shell | Systems-language grammar/index tests in the target branch | Systems diagnostic parser tests | No shellcheck invocation in this language smoke |
| Go | Systems-language grammar/index tests in the target branch | Systems diagnostic parser tests | No Go tool invocation in this language smoke |
| Rust | Existing Tree-sitter index and compiler-repair tests | rustc/Cargo JSON diagnostic tests | Yes: separate warm verifier and adversarial Rust test harnesses |
| PHP | Tree-sitter parse; declaration smoke | php -l text; PHPStan/Psalm-style JSON | Optional php lint runner is sandbox-wired; not invoked by default CI |
| Kotlin | Tree-sitter symbols and signatures | kotlinc diagnostics | Conditional Kotlin JVM compile probe |
| Swift | Tree-sitter symbols and signatures | Swift diagnostics | Conditional swift-frontend typecheck |

Enterprise compiler probes run when the corresponding toolchain is available; missing tools return no result rather than proving compiler execution. Kotlin invokes Java directly; Swift uses swift-frontend. This is 15 parser language entries, not 15 validated coding assistants.

## Bounds and sandboxing

- JSON/text diagnostic inputs and SQL sources are capped at 1 MiB; diagnostic records and schema tables/columns are bounded.
- Optional executables use `air_core::sandbox::run_sandboxed` through the `/dev/shm` helper. The helper has no shell, requires Landlock, sets seccomp/resource limits, caps output, and times out.
- The HTML/CSS adapters normalize external reports only; this change does not add a Node.js runtime or invoke Node-based linters.
- SQL schema checking is a bounded, deterministic subset for simple table declarations and SELECT table/column references. It is not a general database semantic analyzer.
