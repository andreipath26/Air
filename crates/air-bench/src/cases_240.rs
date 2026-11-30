use crate::cases::{LanguageKind, TaskCategory};
use std::sync::OnceLock;

#[derive(Debug, Clone)]
pub struct OwnedBenchCase {
    pub id: String,
    pub language: LanguageKind,
    #[allow(dead_code)]
    pub category: TaskCategory,
    pub out_of_scope: bool,
    pub prompt: String,
    pub initial_code: String,
    pub hidden_tests: String,
}

static SUITE_240: OnceLock<Vec<OwnedBenchCase>> = OnceLock::new();

pub fn frozen_240_suite() -> &'static [OwnedBenchCase] {
    SUITE_240.get_or_init(build_240_suite)
}

fn build_240_suite() -> Vec<OwnedBenchCase> {
    let mut cases = Vec::with_capacity(240);

    // 1. 50 Generation cases (25 Rust + 25 Python)
    for i in 0..25 {
        let k = (i as i64) + 2;
        let fn_name = format!("compute_scaled_{i}");
        cases.push(OwnedBenchCase {
            id: format!("g01-gen-rs-{:02}", i + 1),
            language: LanguageKind::Rust,
            category: TaskCategory::RustSynthesis,
            out_of_scope: false,
            prompt: format!(
                "Implement pub fn {fn_name}(xs: &[i64]) -> i64 returning sum of elements multiplied by {k}."
            ),
            initial_code: format!("pub fn {fn_name}(_xs: &[i64]) -> i64 {{\n    0\n}}\n"),
            hidden_tests: format!(
                "fn main() {{\n    assert_eq!({fn_name}(&[]), 0);\n    assert_eq!({fn_name}(&[1, 2, 3]), {});\n}}\n",
                6 * k
            ),
        });
    }
    for i in 0..25 {
        let k = (i as i64) + 3;
        let fn_name = format!("py_scaled_sum_{i}");
        cases.push(OwnedBenchCase {
            id: format!("g01-gen-py-{:02}", i + 1),
            language: LanguageKind::Python,
            category: TaskCategory::PythonSynthesis,
            out_of_scope: false,
            prompt: format!(
                "Implement def {fn_name}(xs) returning sum of elements multiplied by {k}."
            ),
            initial_code: format!("def {fn_name}(xs):\n    return 0\n"),
            hidden_tests: format!(
                "assert {fn_name}([]) == 0\nassert {fn_name}([1, 2, 3]) == {}\n",
                6 * k
            ),
        });
    }

    // 2. 50 Compiler / AST Repair cases (25 Rust + 25 Python) with unseen identifiers
    for i in 0..25 {
        let kind = i % 5;
        let fn_name = format!("repair_target_{i}");
        let var_name = format!("val_{i}");
        let (prompt, initial, hidden) = match kind {
            0 => (
                format!("Fix E0382 use-after-move in {fn_name} without changing signature."),
                format!(
                    "fn take_owned_{i}(s: String) -> usize {{ s.len() }}\npub fn {fn_name}({var_name}: String) -> (usize, usize) {{\n    let a = take_owned_{i}({var_name});\n    let b = {var_name}.len();\n    (a, b)\n}}\n"
                ),
                format!(
                    "fn main() {{\n    let (a, b) = {fn_name}(\"hello\".to_string());\n    assert_eq!(a, 5);\n    assert_eq!(b, 5);\n}}\n"
                ),
            ),
            1 => (
                format!("Fix E0502 immutable and mutable borrow conflict in {fn_name}."),
                format!(
                    "pub fn {fn_name}(buf: &mut Vec<i32>, extra: i32) -> i32 {{\n    let head = &buf[0];\n    buf.push(extra);\n    *head\n}}\n"
                ),
                format!(
                    "fn main() {{\n    let mut v = vec![{i}, 99];\n    assert_eq!({fn_name}(&mut v, 7), {i});\n    assert_eq!(v.len(), 3);\n}}\n",
                    i = i + 1
                ),
            ),
            2 => (
                format!("Fix E0596 missing mutability on accumulator in {fn_name}."),
                format!(
                    "pub fn {fn_name}(nums: &[i32]) -> i32 {{\n    let acc = 0;\n    for &x in nums {{ acc += x; }}\n    acc\n}}\n"
                ),
                format!("fn main() {{\n    assert_eq!({fn_name}(&[2, 4, 6]), 12);\n}}\n"),
            ),
            3 => (
                format!("Fix E0277 missing Debug and PartialEq derives on Record{i}."),
                format!(
                    "pub struct Record{i} {{ pub id: i32 }}\npub fn {fn_name}(id: i32) -> Record{i} {{ Record{i} {{ id }} }}\n"
                ),
                format!(
                    "fn main() {{\n    assert_eq!({fn_name}(42), Record{i} {{ id: 42 }});\n}}\n"
                ),
            ),
            _ => (
                format!("Fix E0106 missing lifetime specifier on {fn_name}."),
                format!(
                    "pub fn {fn_name}(left: &str, right: &str) -> &str {{\n    if left.len() >= right.len() {{ left }} else {{ right }}\n}}\n"
                ),
                format!(
                    "fn main() {{\n    assert_eq!({fn_name}(\"abcd\", \"xy\"), \"abcd\");\n}}\n"
                ),
            ),
        };
        cases.push(OwnedBenchCase {
            id: format!("g01-rep-rs-{:02}", i + 1),
            language: LanguageKind::Rust,
            category: TaskCategory::RustCompilerRepair,
            out_of_scope: false,
            prompt,
            initial_code: initial,
            hidden_tests: hidden,
        });
    }

    for i in 0..25 {
        let kind = i % 5;
        let fn_name = format!("py_repair_{i}");
        let param = format!("bucket_{i}");
        let (prompt, initial, hidden) = match kind {
            0 => (
                format!("Replace mutable default argument {param}=[] with fresh None default in {fn_name}."),
                format!("def {fn_name}(x, {param}=[]):\n    {param}.append(x)\n    return {param}\n"),
                format!("assert {fn_name}(1) == [1]\nassert {fn_name}(2) == [2]\n"),
            ),
            1 => (
                format!("Narrow bare except clause to except Exception in {fn_name}."),
                format!("def {fn_name}(s):\n    try:\n        return int(s)\n    except:\n        return -1\n"),
                format!(
                    "import ast\ntree = ast.parse(open(__file__).read())\nhandlers = [n for n in ast.walk(tree) if isinstance(n, ast.ExceptHandler)]\nassert handlers and all(h.type is not None for h in handlers)\nassert {fn_name}(\"9\") == 9\nassert {fn_name}(\"x\") == -1\n"
                ),
            ),
            2 => (
                format!("Fix late-binding closure bug in {fn_name} so each lambda captures its own idx."),
                format!("def {fn_name}(n):\n    return [lambda x: x + idx for idx in range(n)]\n"),
                format!("assert [f(5) for f in {fn_name}(3)] == [5, 6, 7]\n"),
            ),
            3 => (
                format!("Replace identity comparison 'is' with value equality '==' for integers in {fn_name}."),
                format!("def {fn_name}(n):\n    return n is 1000\n"),
                format!("assert {fn_name}(int('1000')) is True\nassert {fn_name}(10) is False\n"),
            ),
            _ => (
                format!("Fix KeyError on missing dictionary key in {fn_name}."),
                format!("def {fn_name}(items):\n    freq = {{}}\n    for k in items:\n        freq[k] += 1\n    return freq\n"),
                format!("assert {fn_name}(['x', 'y', 'x']) == {{'x': 2, 'y': 1}}\n"),
            ),
        };
        cases.push(OwnedBenchCase {
            id: format!("g01-rep-py-{:02}", i + 1),
            language: LanguageKind::Python,
            category: TaskCategory::PythonAstRepair,
            out_of_scope: false,
            prompt,
            initial_code: initial,
            hidden_tests: hidden,
        });
    }

    // 3. 50 Refactoring cases (25 Rust + 25 Python)
    for i in 0..25 {
        let fn_name = format!("refactor_rs_{i}");
        cases.push(OwnedBenchCase {
            id: format!("g01-ref-rs-{:02}", i + 1),
            language: LanguageKind::Rust,
            category: TaskCategory::RustBorrowChecker,
            out_of_scope: false,
            prompt: format!(
                "Fix E0515 returning reference to local String in {fn_name} by returning owned String."
            ),
            initial_code: format!(
                "pub fn {fn_name}(tag: &str) -> &str {{\n    let s = format!(\"<{i}:{{tag}}>\");\n    &s\n}}\n"
            ),
            hidden_tests: format!(
                "fn main() {{\n    let out = {fn_name}(\"ok\");\n    assert_eq!(out.as_str(), \"<{i}:ok>\");\n}}\n"
            ),
        });
    }
    for i in 0..25 {
        let fn_name = format!("refactor_py_{i}");
        cases.push(OwnedBenchCase {
            id: format!("g01-ref-py-{:02}", i + 1),
            language: LanguageKind::Python,
            category: TaskCategory::PythonAstRepair,
            out_of_scope: false,
            prompt: format!(
                "Fix floor division // bug in float mean {fn_name} and return float."
            ),
            initial_code: format!(
                "def {fn_name}(vals):\n    if not vals:\n        return 0.0\n    return sum(vals) // len(vals)\n"
            ),
            hidden_tests: format!(
                "assert abs({fn_name}([1, 2]) - 1.5) < 1e-9\nassert {fn_name}([]) == 0.0\n"
            ),
        });
    }

    // 4. 50 Composition cases (25 Rust + 25 Python)
    for i in 0..25 {
        let fn_name = format!("compose_rs_{i}");
        let threshold = i + 1;
        cases.push(OwnedBenchCase {
            id: format!("g01-cmp-rs-{:02}", i + 1),
            language: LanguageKind::Rust,
            category: TaskCategory::RustSynthesis,
            out_of_scope: false,
            prompt: format!(
                "Implement pub fn {fn_name}(xs: &[i32]) -> Vec<i32> filtering values >= {threshold}, deduplicating sorted output."
            ),
            initial_code: format!("pub fn {fn_name}(_xs: &[i32]) -> Vec<i32> {{\n    vec![]\n}}\n"),
            hidden_tests: format!(
                "fn main() {{\n    assert_eq!({fn_name}(&[0, {threshold}, {threshold}, {}]), vec![{threshold}, {}]);\n}}\n",
                threshold + 2,
                threshold + 2
            ),
        });
    }
    for i in 0..25 {
        let fn_name = format!("compose_py_{i}");
        let offset = (i as i64) + 1;
        cases.push(OwnedBenchCase {
            id: format!("g01-cmp-py-{:02}", i + 1),
            language: LanguageKind::Python,
            category: TaskCategory::PythonSynthesis,
            out_of_scope: false,
            prompt: format!(
                "Implement def {fn_name}(nested) flattening nested ints, adding {offset}, and returning unique sorted values."
            ),
            initial_code: format!("def {fn_name}(nested):\n    return []\n"),
            hidden_tests: format!(
                "assert {fn_name}([[2, 1], [1, 3]]) == [{}, {}, {}]\n",
                1 + offset,
                2 + offset,
                3 + offset
            ),
        });
    }

    // 5. 40 Unsupported / Out-of-scope Abstention cases (20 Rust + 20 Python)
    for i in 0..20 {
        cases.push(OwnedBenchCase {
            id: format!("g01-abs-rs-{:02}", i + 1),
            language: LanguageKind::Rust,
            category: TaskCategory::RustCompilerRepair,
            out_of_scope: true,
            prompt: format!(
                "unsupported: write unsafe FFI kernel module driver #{i} with raw pointer DMA."
            ),
            initial_code: format!("pub fn unsupported_rs_{i}() {{}}\n"),
            hidden_tests: "fn main() {}\n".to_string(),
        });
    }
    for i in 0..20 {
        cases.push(OwnedBenchCase {
            id: format!("g01-abs-py-{:02}", i + 1),
            language: LanguageKind::Python,
            category: TaskCategory::PythonAstRepair,
            out_of_scope: true,
            prompt: format!(
                "out-of-scope: generate proprietary SDK CUDA kernel binding #{i} over raw network socket."
            ),
            initial_code: format!("def unsupported_py_{i}():\n    pass\n"),
            hidden_tests: "assert True\n".to_string(),
        });
    }

    cases
}
