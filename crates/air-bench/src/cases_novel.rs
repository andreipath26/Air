use crate::cases::{BenchCase, LanguageKind, TaskCategory};

/// 20-case held-out novel benchmark (10 Rust + 10 Python) with ZERO tailored
/// `.airw` or `tree-sitter` rules, forcing `air-native` to abstain/miss and
/// `air-hybrid` to rely on HTN decomposition + GBNF + `VerificationOracle` + SLM.
pub const NOVEL_GAUNTLET: [BenchCase; 20] = [
    // === 10 NOVEL RUST CASES ===
    BenchCase {
        id: "nov-rs-01",
        language: LanguageKind::Rust,
        category: TaskCategory::RustSynthesis,
        prompt: "Implement run-length encoding in rle_encode(s: &str) -> Vec<(char, usize)> returning consecutive (char, count) pairs.",
        initial_code: r#"pub fn rle_encode(s: &str) -> Vec<(char, usize)> {
    todo!()
}
"#,
        hidden_tests: r#"
fn main() {
    assert_eq!(rle_encode(""), vec![]);
    assert_eq!(rle_encode("aaabbc"), vec![('a', 3), ('b', 2), ('c', 1)]);
    assert_eq!(rle_encode("abba"), vec![('a', 1), ('b', 2), ('a', 1)]);
}
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "nov-rs-02",
        language: LanguageKind::Rust,
        category: TaskCategory::RustSynthesis,
        prompt: "Implement balanced_brackets(s: &str) -> bool validating (), [], and {} nesting while ignoring other characters.",
        initial_code: r#"pub fn balanced_brackets(s: &str) -> bool {
    todo!()
}
"#,
        hidden_tests: r#"
fn main() {
    assert!(balanced_brackets("([{}])"));
    assert!(balanced_brackets("fn a(x: [i32; 2]) { () }"));
    assert!(!balanced_brackets("([)]"));
    assert!(!balanced_brackets("((("));
    assert!(!balanced_brackets("]"));
}
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "nov-rs-03",
        language: LanguageKind::Rust,
        category: TaskCategory::RustSynthesis,
        prompt: "Implement merge_intervals(mut intervals: Vec<(i32, i32)>) -> Vec<(i32, i32)> to sort and merge overlapping inclusive intervals.",
        initial_code: r#"pub fn merge_intervals(mut intervals: Vec<(i32, i32)>) -> Vec<(i32, i32)> {
    todo!()
}
"#,
        hidden_tests: r#"
fn main() {
    assert_eq!(merge_intervals(vec![]), vec![]);
    assert_eq!(
        merge_intervals(vec![(5, 8), (1, 3), (2, 6), (10, 12)]),
        vec![(1, 8), (10, 12)]
    );
    assert_eq!(merge_intervals(vec![(1, 4), (4, 5)]), vec![(1, 5)]);
}
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "nov-rs-04",
        language: LanguageKind::Rust,
        category: TaskCategory::RustSynthesis,
        prompt: "Implement longest_with_prefix<'a>(a: &'a str, b: &'a str, prefix: &str) -> Option<&'a str> returning the longer of a or b that starts with prefix (a on tie).",
        initial_code: r#"pub fn longest_with_prefix<'a>(a: &'a str, b: &'a str, prefix: &str) -> Option<&'a str> {
    todo!()
}
"#,
        hidden_tests: r#"
fn main() {
    assert_eq!(longest_with_prefix("air_one", "air_three", "air_"), Some("air_three"));
    assert_eq!(longest_with_prefix("air_a", "other_long", "air_"), Some("air_a"));
    assert_eq!(longest_with_prefix("foo", "bar", "air_"), None);
    assert_eq!(longest_with_prefix("air_aa", "air_bb", "air_"), Some("air_aa"));
}
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "nov-rs-05",
        language: LanguageKind::Rust,
        category: TaskCategory::RustSynthesis,
        prompt: "Implement roman_to_int(s: &str) -> i32 converting standard Roman numerals (I,V,X,L,C,D,M including subtractive pairs) to i32.",
        initial_code: r#"pub fn roman_to_int(s: &str) -> i32 {
    todo!()
}
"#,
        hidden_tests: r#"
fn main() {
    assert_eq!(roman_to_int("III"), 3);
    assert_eq!(roman_to_int("IV"), 4);
    assert_eq!(roman_to_int("MCMXCIV"), 1994);
    assert_eq!(roman_to_int("XLII"), 42);
}
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "nov-rs-06",
        language: LanguageKind::Rust,
        category: TaskCategory::RustSynthesis,
        prompt: "Implement spiral_order(matrix: &[Vec<i32>]) -> Vec<i32> returning elements in clockwise spiral order.",
        initial_code: r#"pub fn spiral_order(matrix: &[Vec<i32>]) -> Vec<i32> {
    todo!()
}
"#,
        hidden_tests: r#"
fn main() {
    assert_eq!(spiral_order(&[]), vec![]);
    let m = vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]];
    assert_eq!(spiral_order(&m), vec![1, 2, 3, 6, 9, 8, 7, 4, 5]);
    let m2 = vec![vec![1, 2, 3, 4], vec![5, 6, 7, 8]];
    assert_eq!(spiral_order(&m2), vec![1, 2, 3, 4, 8, 7, 6, 5]);
}
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "nov-rs-07",
        language: LanguageKind::Rust,
        category: TaskCategory::RustSynthesis,
        prompt: "Implement top_k_frequent(nums: &[i32], k: usize) -> Vec<i32> returning the k most frequent numbers (ties broken by smaller number first).",
        initial_code: r#"pub fn top_k_frequent(nums: &[i32], k: usize) -> Vec<i32> {
    todo!()
}
"#,
        hidden_tests: r#"
fn main() {
    assert_eq!(top_k_frequent(&[1, 1, 1, 2, 2, 3], 2), vec![1, 2]);
    assert_eq!(top_k_frequent(&[4, 4, 2, 2, 9], 2), vec![2, 4]);
    assert_eq!(top_k_frequent(&[5], 1), vec![5]);
}
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "nov-rs-08",
        language: LanguageKind::Rust,
        category: TaskCategory::RustSynthesis,
        prompt: "Implement evaluate_rpn(tokens: &[&str]) -> i64 evaluating Reverse Polish Notation with +, -, *, / (truncating toward zero).",
        initial_code: r#"pub fn evaluate_rpn(tokens: &[&str]) -> i64 {
    todo!()
}
"#,
        hidden_tests: r#"
fn main() {
    assert_eq!(evaluate_rpn(&["2", "1", "+", "3", "*"]), 9);
    assert_eq!(evaluate_rpn(&["4", "13", "5", "/", "+"]), 6);
    assert_eq!(evaluate_rpn(&["10", "6", "-"]), 4);
}
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "nov-rs-09",
        language: LanguageKind::Rust,
        category: TaskCategory::RustSynthesis,
        prompt: "Implement binary_search_range(nums: &[i32], target: i32) -> (isize, isize) returning first and last index of target in sorted slice, or (-1, -1).",
        initial_code: r#"pub fn binary_search_range(nums: &[i32], target: i32) -> (isize, isize) {
    todo!()
}
"#,
        hidden_tests: r#"
fn main() {
    assert_eq!(binary_search_range(&[5, 7, 7, 8, 8, 10], 8), (3, 4));
    assert_eq!(binary_search_range(&[5, 7, 7, 8, 8, 10], 6), (-1, -1));
    assert_eq!(binary_search_range(&[], 1), (-1, -1));
}
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "nov-rs-10",
        language: LanguageKind::Rust,
        category: TaskCategory::RustSynthesis,
        prompt: "Implement longest_common_prefix(strs: &[&str]) -> String returning the longest common prefix across all slices.",
        initial_code: r#"pub fn longest_common_prefix(strs: &[&str]) -> String {
    todo!()
}
"#,
        hidden_tests: r#"
fn main() {
    assert_eq!(longest_common_prefix(&["flower", "flow", "flight"]), "fl");
    assert_eq!(longest_common_prefix(&["dog", "racecar", "car"]), "");
    assert_eq!(longest_common_prefix(&[]), "");
}
"#,
        airw_rule: None,
    },
    // === 10 NOVEL PYTHON CASES ===
    BenchCase {
        id: "nov-py-01",
        language: LanguageKind::Python,
        category: TaskCategory::PythonSynthesis,
        prompt: "Implement group_anagrams(words: list[str]) -> list[list[str]] grouping anagrams with each group sorted and groups sorted by first element.",
        initial_code: r#"def group_anagrams(words: list[str]) -> list[list[str]]:
    raise NotImplementedError
"#,
        hidden_tests: r#"
assert group_anagrams(["eat", "tea", "tan", "ate", "nat", "bat"]) == [["ate", "eat", "tea"], ["bat"], ["nat", "tan"]]
assert group_anagrams([]) == []
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "nov-py-02",
        language: LanguageKind::Python,
        category: TaskCategory::PythonSynthesis,
        prompt: "Implement lru_cache_sim(capacity: int, ops: list[tuple]) -> list[int] supporting ('put', k, v) and ('get', k) returning -1 on miss.",
        initial_code: r#"def lru_cache_sim(capacity: int, ops: list[tuple]) -> list[int]:
    raise NotImplementedError
"#,
        hidden_tests: r#"
ops = [("put", 1, 10), ("put", 2, 20), ("get", 1), ("put", 3, 30), ("get", 2), ("put", 4, 40), ("get", 1), ("get", 3), ("get", 4)]
assert lru_cache_sim(2, ops) == [10, -1, -1, 30, 40]
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "nov-py-03",
        language: LanguageKind::Python,
        category: TaskCategory::PythonSynthesis,
        prompt: "Implement dijkstra_shortest_path(n: int, edges: list[tuple[int, int, int]], start: int) -> list[int] returning shortest distance from start to 0..n-1 or -1 if unreachable.",
        initial_code: r#"def dijkstra_shortest_path(n: int, edges: list[tuple[int, int, int]], start: int) -> list[int]:
    raise NotImplementedError
"#,
        hidden_tests: r#"
assert dijkstra_shortest_path(4, [(0, 1, 4), (0, 2, 1), (2, 1, 2), (1, 3, 1)], 0) == [0, 3, 1, 4]
assert dijkstra_shortest_path(3, [(0, 1, 5)], 0) == [0, 5, -1]
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "nov-py-04",
        language: LanguageKind::Python,
        category: TaskCategory::PythonSynthesis,
        prompt: "Implement word_break(s: str, word_dict: list[str]) -> bool returning True if s can be segmented into space-separated dictionary words.",
        initial_code: r#"def word_break(s: str, word_dict: list[str]) -> bool:
    raise NotImplementedError
"#,
        hidden_tests: r#"
assert word_break("leetcode", ["leet", "code"]) is True
assert word_break("applepenapple", ["apple", "pen"]) is True
assert word_break("catsandog", ["cats", "dog", "sand", "and", "cat"]) is False
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "nov-py-05",
        language: LanguageKind::Python,
        category: TaskCategory::PythonSynthesis,
        prompt: "Implement matrix_rotate_90(matrix: list[list[int]]) -> list[list[int]] returning a new n x n matrix rotated 90 degrees clockwise.",
        initial_code: r#"def matrix_rotate_90(matrix: list[list[int]]) -> list[list[int]]:
    raise NotImplementedError
"#,
        hidden_tests: r#"
assert matrix_rotate_90([[1, 2, 3], [4, 5, 6], [7, 8, 9]]) == [[7, 4, 1], [8, 5, 2], [9, 6, 3]]
assert matrix_rotate_90([]) == []
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "nov-py-06",
        language: LanguageKind::Python,
        category: TaskCategory::PythonSynthesis,
        prompt: "Implement eval_infix(expr: str) -> int evaluating integer arithmetic with +, -, *, (, ) and spaces without calling eval() or exec().",
        initial_code: r#"def eval_infix(expr: str) -> int:
    raise NotImplementedError
"#,
        hidden_tests: r#"
assert eval_infix("2 + 3 * (4 - 1)") == 11
assert eval_infix("(10 - 2) * (3 + 4)") == 56
assert eval_infix("42") == 42
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "nov-py-07",
        language: LanguageKind::Python,
        category: TaskCategory::PythonSynthesis,
        prompt: "Implement topological_sort(n: int, deps: list[tuple[int, int]]) -> list[int] where (u, v) means u must precede v, returning the lexicographically smallest order or [] on cycle.",
        initial_code: r#"def topological_sort(n: int, deps: list[tuple[int, int]]) -> list[int]:
    raise NotImplementedError
"#,
        hidden_tests: r#"
assert topological_sort(4, [(0, 2), (1, 2), (2, 3)]) == [0, 1, 2, 3]
assert topological_sort(2, [(0, 1), (1, 0)]) == []
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "nov-py-08",
        language: LanguageKind::Python,
        category: TaskCategory::PythonSynthesis,
        prompt: "Implement min_window_substring(s: str, t: str) -> str returning the shortest substring of s containing all chars of t (with multiplicity), or '' if none.",
        initial_code: r#"def min_window_substring(s: str, t: str) -> str:
    raise NotImplementedError
"#,
        hidden_tests: r#"
assert min_window_substring("ADOBECODEBANC", "ABC") == "BANC"
assert min_window_substring("a", "aa") == ""
assert min_window_substring("a", "a") == "a"
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "nov-py-09",
        language: LanguageKind::Python,
        category: TaskCategory::PythonSynthesis,
        prompt: "Fix the greedy bug in coin_change(coins: list[int], amount: int) -> int using DP to return the minimum number of coins to make amount, or -1 if impossible.",
        initial_code: r#"def coin_change(coins: list[int], amount: int) -> int:
    count = 0
    for c in sorted(coins, reverse=True):
        take = amount // c
        count += take
        amount -= take * c
    return count if amount == 0 else -1
"#,
        hidden_tests: r#"
assert coin_change([1, 3, 4], 6) == 2
assert coin_change([2], 3) == -1
assert coin_change([1, 2, 5], 11) == 3
assert coin_change([1], 0) == 0
"#,
        airw_rule: None,
    },
    BenchCase {
        id: "nov-py-10",
        language: LanguageKind::Python,
        category: TaskCategory::PythonSynthesis,
        prompt: "Implement json_flatten(obj: dict, prefix: str = '') -> dict flattening nested dicts with '.'-joined keys.",
        initial_code: r#"def json_flatten(obj: dict, prefix: str = "") -> dict:
    raise NotImplementedError
"#,
        hidden_tests: r#"
assert json_flatten({"a": 1, "b": {"c": 2, "d": {"e": "x"}}}) == {"a": 1, "b.c": 2, "b.d.e": "x"}
assert json_flatten({}) == {}
"#,
        airw_rule: None,
    },
];
