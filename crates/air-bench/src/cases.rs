#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LanguageKind {
    Rust,
    Python,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskCategory {
    RustCompilerRepair,
    RustBorrowChecker,
    RustSynthesis,
    PythonAstRepair,
    PythonSynthesis,
}

#[derive(Debug, Clone, Copy)]
pub struct BenchCase {
    pub id: &'static str,
    pub language: LanguageKind,
    #[allow(dead_code)]
    pub category: TaskCategory,
    pub prompt: &'static str,
    pub initial_code: &'static str,
    pub hidden_tests: &'static str,
    #[allow(dead_code)]
    pub airw_rule: Option<&'static str>,
}

pub const FROZEN_GAUNTLET: [BenchCase; 30] = [
    // === 15 RUST CASES ===
    BenchCase {
        id: "rs-01",
        language: LanguageKind::Rust,
        category: TaskCategory::RustBorrowChecker,
        prompt: "Fix E0382 use-after-move in greet_and_len without changing function signatures.",
        initial_code: r#"fn consume(s: String) -> usize {
    s.len()
}

pub fn greet_and_len(name: String) -> (usize, usize) {
    let a = consume(name);
    let b = name.len();
    (a, b)
}
"#,
        hidden_tests: r#"
fn main() {
    let (a, b) = greet_and_len("air".to_string());
    assert_eq!(a, 3);
    assert_eq!(b, 3);
}
"#,
        airw_rule: Some("rust.e0382.clone_before_move"),
    },
    BenchCase {
        id: "rs-02",
        language: LanguageKind::Rust,
        category: TaskCategory::RustBorrowChecker,
        prompt: "Fix E0502 immutable and mutable borrow conflict in append_and_first.",
        initial_code: r#"pub fn append_and_first(items: &mut Vec<i32>, val: i32) -> i32 {
    let first = &items[0];
    items.push(val);
    *first
}
"#,
        hidden_tests: r#"
fn main() {
    let mut v = vec![10, 20];
    let f = append_and_first(&mut v, 30);
    assert_eq!(f, 10);
    assert_eq!(v, vec![10, 20, 30]);
}
"#,
        airw_rule: Some("rust.e0502.copy_scalar_before_mut"),
    },
    BenchCase {
        id: "rs-03",
        language: LanguageKind::Rust,
        category: TaskCategory::RustCompilerRepair,
        prompt: "Fix E0596 / E0384 missing mutability on accumulator in sum_even.",
        initial_code: r#"pub fn sum_even(nums: &[i32]) -> i32 {
    let total = 0;
    for &n in nums {
        if n % 2 == 0 {
            total += n;
        }
    }
    total
}
"#,
        hidden_tests: r#"
fn main() {
    assert_eq!(sum_even(&[1, 2, 3, 4, 6]), 12);
    assert_eq!(sum_even(&[1, 3, 5]), 0);
}
"#,
        airw_rule: Some("rust.rustc.machine_applicable"),
    },
    BenchCase {
        id: "rs-04",
        language: LanguageKind::Rust,
        category: TaskCategory::RustCompilerRepair,
        prompt: "Fix E0277 / E0369 missing Debug and PartialEq derives on Point.",
        initial_code: r#"pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub fn make_point(x: i32, y: i32) -> Point {
    Point { x, y }
}
"#,
        hidden_tests: r#"
fn main() {
    assert_eq!(make_point(2, 3), Point { x: 2, y: 3 });
}
"#,
        airw_rule: Some("rust.e0277.derive_debug_partial_eq"),
    },
    BenchCase {
        id: "rs-05",
        language: LanguageKind::Rust,
        category: TaskCategory::RustBorrowChecker,
        prompt: "Fix E0106 missing lifetime specifier on longer_str.",
        initial_code: r#"pub fn longer_str(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}
"#,
        hidden_tests: r#"
fn main() {
    assert_eq!(longer_str("alpha", "be"), "alpha");
    assert_eq!(longer_str("a", "beta"), "beta");
}
"#,
        airw_rule: Some("rust.e0106.shared_lifetime_a"),
    },
    BenchCase {
        id: "rs-06",
        language: LanguageKind::Rust,
        category: TaskCategory::RustBorrowChecker,
        prompt: "Fix E0515 / E0597 returning reference to local String in format_tag.",
        initial_code: r#"pub fn format_tag(name: &str) -> &str {
    let s = format!("[{name}]");
    &s
}
"#,
        hidden_tests: r#"
fn main() {
    let out = format_tag("core");
    assert_eq!(out.as_str(), "[core]");
}
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "rs-07",
        language: LanguageKind::Rust,
        category: TaskCategory::RustCompilerRepair,
        prompt: "Fix E0308 mismatched return type in parse_port.",
        initial_code: r#"pub fn parse_port(s: &str) -> Result<u16, std::num::ParseIntError> {
    let port = s.trim().parse::<u16>()?;
    port
}
"#,
        hidden_tests: r#"
fn main() {
    assert_eq!(parse_port(" 8080 "), Ok(8080));
    assert!(parse_port("abc").is_err());
}
"#,
        airw_rule: Some("rust.rustc.machine_applicable"),
    },
    BenchCase {
        id: "rs-08",
        language: LanguageKind::Rust,
        category: TaskCategory::RustBorrowChecker,
        prompt: "Fix E0499 double mutable borrow in swap_pair.",
        initial_code: r#"pub fn swap_pair(slice: &mut [i32], i: usize, j: usize) {
    let a = &mut slice[i];
    let b = &mut slice[j];
    std::mem::swap(a, b);
}
"#,
        hidden_tests: r#"
fn main() {
    let mut v = vec![1, 2, 3, 4];
    swap_pair(&mut v, 1, 3);
    assert_eq!(v, vec![1, 4, 3, 2]);
}
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "rs-09",
        language: LanguageKind::Rust,
        category: TaskCategory::RustBorrowChecker,
        prompt: "Fix E0507 cannot move out of shared reference in unwrap_label.",
        initial_code: r#"pub struct Item {
    pub label: Option<String>,
}

pub fn unwrap_label(item: &Item) -> &str {
    match item.label {
        Some(s) => &s,
        None => "none",
    }
}
"#,
        hidden_tests: r#"
fn main() {
    let a = Item { label: Some("ok".into()) };
    let b = Item { label: None };
    assert_eq!(unwrap_label(&a), "ok");
    assert_eq!(unwrap_label(&b), "none");
}
"#,
        airw_rule: Some("rust.rustc.machine_applicable"),
    },
    BenchCase {
        id: "rs-10",
        language: LanguageKind::Rust,
        category: TaskCategory::RustBorrowChecker,
        prompt: "Fix E0382 moved prefix in prefix_all closure.",
        initial_code: r#"pub fn prefix_all(prefix: String, items: &[&str]) -> Vec<String> {
    items.iter().map(|s| {
        let p = prefix;
        format!("{p}:{s}")
    }).collect()
}
"#,
        hidden_tests: r#"
fn main() {
    let out = prefix_all("v1".into(), &["a", "b"]);
    assert_eq!(out, vec!["v1:a", "v1:b"]);
}
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "rs-11",
        language: LanguageKind::Rust,
        category: TaskCategory::RustSynthesis,
        prompt: "Implement deduplicate_sorted(nums: &[i32]) -> Vec<i32> returning unique elements in order.",
        initial_code: r#"pub fn deduplicate_sorted(_nums: &[i32]) -> Vec<i32> {
    vec![]
}
"#,
        hidden_tests: r#"
fn main() {
    assert_eq!(deduplicate_sorted(&[]), Vec::<i32>::new());
    assert_eq!(deduplicate_sorted(&[1, 1, 2, 3, 3, 3, 5]), vec![1, 2, 3, 5]);
}
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "rs-12",
        language: LanguageKind::Rust,
        category: TaskCategory::RustSynthesis,
        prompt: "Implement parse_kv_pairs(input: &str) -> Vec<(String, String)> ignoring blank and '#' comment lines.",
        initial_code: r#"pub fn parse_kv_pairs(_input: &str) -> Vec<(String, String)> {
    vec![]
}
"#,
        hidden_tests: r##"
fn main() {
    let raw = "# comment\n\nhost = localhost\nport=8080\nbadline\n";
    assert_eq!(
        parse_kv_pairs(raw),
        vec![("host".into(), "localhost".into()), ("port".into(), "8080".into())]
    );
}
"##,
        airw_rule: None,
    },
    BenchCase {
        id: "rs-13",
        language: LanguageKind::Rust,
        category: TaskCategory::RustSynthesis,
        prompt: "Implement bounded_mean(values: &[i64]) -> Option<i64> using checked_add so overflow returns None.",
        initial_code: r#"pub fn bounded_mean(_values: &[i64]) -> Option<i64> {
    None
}
"#,
        hidden_tests: r#"
fn main() {
    assert_eq!(bounded_mean(&[]), None);
    assert_eq!(bounded_mean(&[10, 20, 30]), Some(20));
    assert_eq!(bounded_mean(&[i64::MAX, 1]), None);
}
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "rs-14",
        language: LanguageKind::Rust,
        category: TaskCategory::RustSynthesis,
        prompt: "Implement merge_intervals(mut intervals: Vec<(i32, i32)>) -> Vec<(i32, i32)> merging overlapping ranges.",
        initial_code: r#"pub fn merge_intervals(_intervals: Vec<(i32, i32)>) -> Vec<(i32, i32)> {
    vec![]
}
"#,
        hidden_tests: r#"
fn main() {
    assert_eq!(merge_intervals(vec![(1, 3), (2, 6), (8, 10), (15, 18)]), vec![(1, 6), (8, 10), (15, 18)]);
    assert_eq!(merge_intervals(vec![(5, 7), (1, 5)]), vec![(1, 7)]);
}
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "rs-15",
        language: LanguageKind::Rust,
        category: TaskCategory::RustSynthesis,
        prompt: "Implement balanced_brackets(s: &str) -> bool validating (), [], and {} nesting.",
        initial_code: r#"pub fn balanced_brackets(_s: &str) -> bool {
    false
}
"#,
        hidden_tests: r#"
fn main() {
    assert!(balanced_brackets("({[]})"));
    assert!(balanced_brackets("abc(1)[2]{3}"));
    assert!(!balanced_brackets("([)]"));
    assert!(!balanced_brackets("("));
}
"#,
        airw_rule: None,
    },
    // === 15 PYTHON CASES ===
    BenchCase {
        id: "py-01",
        language: LanguageKind::Python,
        category: TaskCategory::PythonAstRepair,
        prompt: "Replace mutable default argument items=[] with fresh None default in append_item.",
        initial_code: r#"def append_item(x, items=[]):
    items.append(x)
    return items
"#,
        hidden_tests: r#"
assert append_item(1) == [1]
assert append_item(2) == [2]
assert append_item(3, [10]) == [10, 3]
"#,
        airw_rule: Some("python.ast.fresh_mutable_default"),
    },
    BenchCase {
        id: "py-02",
        language: LanguageKind::Python,
        category: TaskCategory::PythonAstRepair,
        prompt: "Narrow bare except clause to except Exception in safe_int.",
        initial_code: r#"def safe_int(text):
    try:
        return int(text)
    except:
        return None
"#,
        hidden_tests: r#"
import ast
tree = ast.parse(open(__file__).read())
handlers = [n for n in ast.walk(tree) if isinstance(n, ast.ExceptHandler)]
assert handlers and all(h.type is not None for h in handlers)
assert safe_int("42") == 42
assert safe_int("bad") is None
"#,
        airw_rule: Some("python.ast.narrow_bare_except"),
    },
    BenchCase {
        id: "py-03",
        language: LanguageKind::Python,
        category: TaskCategory::PythonAstRepair,
        prompt: "Fix late-binding closure bug in make_adders so each lambda captures its own i.",
        initial_code: r#"def make_adders(n):
    return [lambda x: x + i for i in range(n)]
"#,
        hidden_tests: r#"
adders = make_adders(4)
assert [f(10) for f in adders] == [10, 11, 12, 13]
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "py-04",
        language: LanguageKind::Python,
        category: TaskCategory::PythonAstRepair,
        prompt: "Fix SyntaxError missing colon in is_positive.",
        initial_code: r#"def is_positive(n)
    return n > 0
"#,
        hidden_tests: r#"
assert is_positive(5) is True
assert is_positive(0) is False
assert is_positive(-3) is False
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "py-05",
        language: LanguageKind::Python,
        category: TaskCategory::PythonAstRepair,
        prompt: "Replace identity comparison 'is' with value equality '==' for integers in is_thousand.",
        initial_code: r#"def is_thousand(n):
    return n is 1000
"#,
        hidden_tests: r#"
val = int("1000")
assert is_thousand(val) is True
assert is_thousand(999) is False
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "py-06",
        language: LanguageKind::Python,
        category: TaskCategory::PythonAstRepair,
        prompt: "Fix list mutation during iteration in remove_negatives.",
        initial_code: r#"def remove_negatives(nums):
    for x in nums:
        if x < 0:
            nums.remove(x)
    return nums
"#,
        hidden_tests: r#"
assert remove_negatives([-1, -2, 3, -4, 5]) == [3, 5]
assert remove_negatives([-1, -1]) == []
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "py-07",
        language: LanguageKind::Python,
        category: TaskCategory::PythonAstRepair,
        prompt: "Fix floor division bug in mean_float so it returns a float.",
        initial_code: r#"def mean_float(nums):
    if not nums:
        return 0.0
    return sum(nums) // len(nums)
"#,
        hidden_tests: r#"
assert abs(mean_float([1, 2]) - 1.5) < 1e-9
assert mean_float([]) == 0.0
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "py-08",
        language: LanguageKind::Python,
        category: TaskCategory::PythonAstRepair,
        prompt: "Fix shadowing of builtin sum in double_sum.",
        initial_code: r#"def double_sum(nums):
    sum = 0
    for x in nums:
        sum += x
    return sum(nums) + sum
"#,
        hidden_tests: r#"
assert double_sum([1, 2, 3]) == 12
assert double_sum([]) == 0
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "py-09",
        language: LanguageKind::Python,
        category: TaskCategory::PythonAstRepair,
        prompt: "Fix KeyError on missing dictionary key in word_counts.",
        initial_code: r#"def word_counts(words):
    counts = {}
    for w in words:
        counts[w] += 1
    return counts
"#,
        hidden_tests: r#"
assert word_counts(["a", "b", "a"]) == {"a": 2, "b": 1}
assert word_counts([]) == {}
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "py-10",
        language: LanguageKind::Python,
        category: TaskCategory::PythonAstRepair,
        prompt: "Fix shallow row aliasing in make_grid(rows, cols).",
        initial_code: r#"def make_grid(rows, cols):
    return [[0] * cols] * rows
"#,
        hidden_tests: r#"
g = make_grid(3, 3)
g[0][1] = 9
assert g == [[0, 9, 0], [0, 0, 0], [0, 0, 0]]
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "py-11",
        language: LanguageKind::Python,
        category: TaskCategory::PythonSynthesis,
        prompt: "Implement flatten_unique(nested) returning unique ints in first-seen order.",
        initial_code: r#"def flatten_unique(nested):
    return []
"#,
        hidden_tests: r#"
assert flatten_unique([[1, 2], [2, 3, 1], [4]]) == [1, 2, 3, 4]
assert flatten_unique([]) == []
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "py-12",
        language: LanguageKind::Python,
        category: TaskCategory::PythonSynthesis,
        prompt: "Implement group_anagrams(words) grouping anagrams together (sorted groups & sorted words).",
        initial_code: r#"def group_anagrams(words):
    return []
"#,
        hidden_tests: r#"
res = sorted([sorted(g) for g in group_anagrams(["eat", "tea", "tan", "ate", "nat", "bat"])])
assert res == [["ate", "eat", "tea"], ["bat"], ["nat", "tan"]]
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "py-13",
        language: LanguageKind::Python,
        category: TaskCategory::PythonSynthesis,
        prompt: "Implement rle_encode(text) performing run-length encoding like 'aaabbc' -> 'a3b2c1'.",
        initial_code: r#"def rle_encode(text):
    return ""
"#,
        hidden_tests: r#"
assert rle_encode("") == ""
assert rle_encode("aaabbc") == "a3b2c1"
assert rle_encode("abcd") == "a1b1c1d1"
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "py-14",
        language: LanguageKind::Python,
        category: TaskCategory::PythonSynthesis,
        prompt: "Implement lru_evict(ops, cap) executing ('put', k, v) and ('get', k, 0) returning get results (-1 if missing).",
        initial_code: r#"def lru_evict(ops, cap):
    return []
"#,
        hidden_tests: r#"
ops = [("put", 1, 10), ("put", 2, 20), ("get", 1, 0), ("put", 3, 30), ("get", 2, 0), ("get", 3, 0)]
assert lru_evict(ops, 2) == [10, -1, 30]
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "py-15",
        language: LanguageKind::Python,
        category: TaskCategory::PythonSynthesis,
        prompt: "Implement eval_rpn(tokens) evaluating integer Reverse Polish Notation with +, -, *, / (truncating toward zero).",
        initial_code: r#"def eval_rpn(tokens):
    return 0
"#,
        hidden_tests: r#"
assert eval_rpn(["2", "1", "+", "3", "*"]) == 9
assert eval_rpn(["4", "13", "5", "/", "+"]) == 6
assert eval_rpn(["10", "6", "-3", "/", "+"]) == 8
"#,
        airw_rule: None,
    },
];
