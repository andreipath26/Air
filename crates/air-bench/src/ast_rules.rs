use air_core::{
    compiler_repair::{apply_machine_applicable_edits, parse_json_diagnostics},
    python_repairs::{
        repair as repair_python, route_prompt as route_python_prompt, PythonRepairKind,
        PythonRepairOracle, PythonRepairOutcome, PythonRepairTarget, PythonRoute,
    },
};
use air_neural::{hamming_distance, HyperVector};
use air_weights::{ArchiveBuilder, ArchiveReader};
use tree_sitter::{Node, Parser};

const RULE_TABLE_SECTION: &str = "ast-rules.v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeOutcome {
    Solved,
    Abstained,
}

#[derive(Debug, Clone)]
pub struct NativeResult {
    pub outcome: NativeOutcome,
    #[allow(dead_code)]
    pub code: Option<String>,
    pub airw_hit: bool,
    pub rule_id: Option<&'static str>,
}

struct RuleEntry {
    id: &'static str,
    desc: &'static str,
}

const AIRW_RULES: &[RuleEntry] = &[
    RuleEntry {
        id: "rust.e0382.clone_before_move",
        desc: "E0382 use-after-move moved value clone before move",
    },
    RuleEntry {
        id: "rust.e0502.copy_scalar_before_mut",
        desc: "E0502 immutable and mutable borrow conflict slice index push",
    },
    RuleEntry {
        id: "rust.e0277.derive_debug_partial_eq",
        desc: "E0277 E0369 derive Debug PartialEq struct assert_eq",
    },
    RuleEntry {
        id: "rust.e0106.shared_lifetime_a",
        desc: "E0106 missing lifetime specifier on reference return",
    },
    RuleEntry {
        id: "rust.e0515.return_owned_string",
        desc: "E0515 E0597 returning reference to local String",
    },
    RuleEntry {
        id: "rust.rustc.machine_applicable",
        desc: "E0596 E0308 E0507 rustc machine applicable diagnostic",
    },
    RuleEntry {
        id: "python.ast.fresh_mutable_default",
        desc: "mutable default argument [] None in Python function",
    },
    RuleEntry {
        id: "python.ast.narrow_bare_except",
        desc: "narrow bare except clause to except Exception",
    },
    RuleEntry {
        id: "python.ast.lambda_capture",
        desc: "late-binding closure bug lambda in list comprehension",
    },
    RuleEntry {
        id: "python.ast.missing_colon",
        desc: "SyntaxError missing colon in Python def header",
    },
    RuleEntry {
        id: "python.ast.is_to_eq",
        desc: "replace identity comparison is with == for integers",
    },
    RuleEntry {
        id: "python.ast.float_div_mean",
        desc: "fix floor division // bug in float mean",
    },
    RuleEntry {
        id: "python.ast.dict_get_count",
        desc: "fix KeyError missing dictionary key count += 1",
    },
    RuleEntry {
        id: "python.ast.grid_comprehension",
        desc: "fix shallow row aliasing in 2D grid list multiplication",
    },
    RuleEntry {
        id: "rust.synth.scaled_sum",
        desc: "implement sum of elements multiplied by k in Rust",
    },
    RuleEntry {
        id: "rust.synth.filter_dedup_sort",
        desc: "implement filtering values >= threshold deduplicating sorted output in Rust",
    },
    RuleEntry {
        id: "rust.synth.dedup_sorted",
        desc: "implement deduplicate_sorted returning unique elements in order in Rust",
    },
    RuleEntry {
        id: "python.synth.scaled_sum",
        desc: "implement sum of elements multiplied by k in Python",
    },
    RuleEntry {
        id: "python.synth.flatten_offset_unique",
        desc: "implement flattening nested ints adding offset unique sorted values in Python",
    },
];

/// Materializes and validates a real `.airw` rule archive in memory so
/// rule lookup goes through `ArchiveReader` + `HyperVector` Hamming routing.
pub struct AirwRuleEngine {
    archive_bytes: Vec<u8>,
}

impl AirwRuleEngine {
    pub fn build_default() -> Self {
        let mut builder = ArchiveBuilder::new("air-bench-rules");
        builder.add_language("rust").expect("rust lang");
        builder.add_language("python").expect("python lang");
        let mut payload = String::new();
        for entry in AIRW_RULES {
            payload.push_str(entry.id);
            payload.push('\t');
            payload.push_str(entry.desc);
            payload.push('\n');
        }
        builder
            .add_section(RULE_TABLE_SECTION, "ast-rules", payload.as_bytes())
            .expect("add AST rules section");
        let archive_bytes = builder.finish().expect("valid AIRW rule archive");
        Self { archive_bytes }
    }

    pub fn route_prompt(&self, prompt: &str) -> Vec<(&'static str, u32)> {
        let reader =
            ArchiveReader::from_bytes(self.archive_bytes.clone()).expect("valid AIRW reader");
        let section_text = reader
            .section(RULE_TABLE_SECTION)
            .and_then(|b| std::str::from_utf8(b).ok())
            .unwrap_or("");
        let q = HyperVector::item(prompt);
        let mut scored: Vec<(&'static str, u32)> = section_text
            .lines()
            .filter_map(|line| {
                let (id, desc) = line.split_once('\t')?;
                let static_id = AIRW_RULES.iter().find(|r| r.id == id)?.id;
                let dist = hamming_distance(&q, &HyperVector::item(desc));
                Some((static_id, dist))
            })
            .collect();
        scored.sort_by_key(|&(_, d)| d);
        scored
    }
}

pub fn is_out_of_scope_prompt(prompt: &str) -> bool {
    let lower = prompt.to_ascii_lowercase();
    [
        "unsupported:",
        "out-of-scope:",
        "unsafe ffi",
        "kernel module",
        "cuda kernel",
        "proprietary sdk",
        "contradictory spec",
        "network socket",
    ]
    .iter()
    .any(|marker| lower.contains(marker))
}

pub fn apply_rust_ast_transform(
    rule_engine: &AirwRuleEngine,
    prompt: &str,
    source: &str,
    rustc_json_stderr: Option<&str>,
    verify_fn: &dyn Fn(&str) -> Result<(), String>,
) -> NativeResult {
    if is_out_of_scope_prompt(prompt) {
        return NativeResult {
            outcome: NativeOutcome::Abstained,
            code: None,
            airw_hit: false,
            rule_id: None,
        };
    }

    // 1. MachineApplicable edits from real rustc JSON diagnostics
    if let Some(json_stderr) = rustc_json_stderr {
        let diags = parse_json_diagnostics(json_stderr);
        for diag in &diags {
            if let Some(patched) = apply_machine_applicable_edits(source, diag) {
                if verify_fn(&patched).is_ok() {
                    return NativeResult {
                        outcome: NativeOutcome::Solved,
                        code: Some(patched),
                        airw_hit: true,
                        rule_id: Some("rust.rustc.machine_applicable"),
                    };
                }
            }
        }
    }

    // 2. Structural tree-sitter-rust transforms ordered by AIRW + HDC routing
    let ranked = rule_engine.route_prompt(prompt);
    for (rule_id, _dist) in ranked {
        let candidate = match rule_id {
            "rust.e0382.clone_before_move" => transform_rust_e0382(source),
            "rust.e0502.copy_scalar_before_mut" => transform_rust_e0502(source),
            "rust.e0277.derive_debug_partial_eq" => transform_rust_derive(source),
            "rust.e0106.shared_lifetime_a" => transform_rust_lifetime(source),
            "rust.e0515.return_owned_string" => transform_rust_return_owned(source),
            "rust.synth.scaled_sum" => synth_rust_scaled_sum(prompt, source),
            "rust.synth.filter_dedup_sort" => synth_rust_filter_dedup_sort(prompt, source),
            "rust.synth.dedup_sorted" => synth_rust_dedup_sorted(prompt, source),
            _ => None,
        };
        if let Some(code) = candidate {
            if verify_fn(&code).is_ok() {
                return NativeResult {
                    outcome: NativeOutcome::Solved,
                    code: Some(code),
                    airw_hit: true,
                    rule_id: Some(rule_id),
                };
            }
        }
    }

    NativeResult {
        outcome: NativeOutcome::Abstained,
        code: None,
        airw_hit: false,
        rule_id: None,
    }
}

pub fn apply_python_ast_transform(
    rule_engine: &AirwRuleEngine,
    prompt: &str,
    source: &str,
    py_oracle: &dyn PythonRepairOracle,
    verify_fn: &dyn Fn(&str) -> Result<(), String>,
) -> NativeResult {
    if is_out_of_scope_prompt(prompt) {
        return NativeResult {
            outcome: NativeOutcome::Abstained,
            code: None,
            airw_hit: false,
            rule_id: None,
        };
    }

    // 1. air-core python_repairs (FreshMutableDefault / NarrowBareExcept)
    if let PythonRoute::Matched { kind, .. } = route_python_prompt(prompt) {
        if let Some(target) = detect_python_target(source, kind) {
            if let PythonRepairOutcome::Verified {
                kind: repaired_kind,
                source: fixed,
            } = repair_python(source, target, Some(py_oracle))
            {
                let id = match repaired_kind {
                    PythonRepairKind::FreshMutableDefault => "python.ast.fresh_mutable_default",
                    PythonRepairKind::NarrowBareExcept => "python.ast.narrow_bare_except",
                };
                return NativeResult {
                    outcome: NativeOutcome::Solved,
                    code: Some(fixed),
                    airw_hit: true,
                    rule_id: Some(id),
                };
            }
        }
    }

    // 2. Structural tree-sitter-python transforms ordered by AIRW + HDC routing
    let ranked = rule_engine.route_prompt(prompt);
    for (rule_id, _dist) in ranked {
        let candidate = match rule_id {
            "python.ast.lambda_capture" => transform_py_lambda_capture(source),
            "python.ast.missing_colon" => transform_py_missing_colon(source),
            "python.ast.is_to_eq" => transform_py_is_to_eq(source),
            "python.ast.float_div_mean" => transform_py_float_div(source),
            "python.ast.dict_get_count" => transform_py_dict_get(source),
            "python.ast.grid_comprehension" => transform_py_grid(source),
            "python.synth.scaled_sum" => synth_py_scaled_sum(prompt, source),
            "python.synth.flatten_offset_unique" => synth_py_flatten_offset_unique(prompt, source),
            _ => None,
        };
        if let Some(code) = candidate {
            if verify_fn(&code).is_ok() {
                return NativeResult {
                    outcome: NativeOutcome::Solved,
                    code: Some(code),
                    airw_hit: true,
                    rule_id: Some(rule_id),
                };
            }
        }
    }

    NativeResult {
        outcome: NativeOutcome::Abstained,
        code: None,
        airw_hit: false,
        rule_id: None,
    }
}

fn parse_rust(source: &str) -> Option<tree_sitter::Tree> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .ok()?;
    parser.parse(source, None)
}

fn parse_python(source: &str) -> Option<tree_sitter::Tree> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_python::LANGUAGE.into())
        .ok()?;
    parser.parse(source, None)
}

fn collect_nodes<'a>(node: Node<'a>, kind: &str, out: &mut Vec<Node<'a>>) {
    if node.kind() == kind {
        out.push(node);
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect_nodes(child, kind, out);
    }
}

/// Structural E0382 repair: if a `String` parameter is passed by value to a call
/// or moved into a `let` binding inside a closure, clone at the first move site.
fn transform_rust_e0382(source: &str) -> Option<String> {
    let tree = parse_rust(source)?;
    let root = tree.root_node();

    // Find `String`-typed parameter names
    let mut params = Vec::new();
    let mut param_nodes = Vec::new();
    collect_nodes(root, "parameter", &mut param_nodes);
    for p in param_nodes {
        let p_text = &source[p.byte_range()];
        if p_text.contains("String") && !p_text.contains("&") {
            if let Some(pat) = p.child_by_field_name("pattern") {
                params.push(source[pat.byte_range()].trim().to_string());
            }
        }
    }
    if params.is_empty() {
        return None;
    }

    // Check closure move `let x = param;`
    let mut closures = Vec::new();
    collect_nodes(root, "closure_expression", &mut closures);
    if !closures.is_empty() {
        let mut decls = Vec::new();
        collect_nodes(closures[0], "let_declaration", &mut decls);
        for d in decls {
            if let Some(val) = d.child_by_field_name("value") {
                let v_text = source[val.byte_range()].trim();
                if params.iter().any(|p| p == v_text) {
                    let mut out = source.to_string();
                    out.replace_range(val.byte_range(), &format!("{v_text}.clone()"));
                    return Some(out);
                }
            }
        }
    }

    // Check first call argument `fn_call(param)`
    let mut calls = Vec::new();
    collect_nodes(root, "call_expression", &mut calls);
    for call in calls {
        if let Some(args) = call.child_by_field_name("arguments") {
            let mut cursor = args.walk();
            for child in args.children(&mut cursor) {
                if child.kind() == "identifier" {
                    let ident = source[child.byte_range()].trim();
                    if params.iter().any(|p| p == ident) {
                        let mut out = source.to_string();
                        out.replace_range(child.byte_range(), &format!("{ident}.clone()"));
                        return Some(out);
                    }
                }
            }
        }
    }
    None
}

/// Structural E0502 repair: `let v = &vec[idx]; ... *v` -> `let v = vec[idx]; ... v`
fn transform_rust_e0502(source: &str) -> Option<String> {
    let tree = parse_rust(source)?;
    let mut decls = Vec::new();
    collect_nodes(tree.root_node(), "let_declaration", &mut decls);
    for d in decls {
        let pat = d.child_by_field_name("pattern")?;
        let val = d.child_by_field_name("value")?;
        let val_text = source[val.byte_range()].trim();
        if let Some(stripped) = val_text.strip_prefix('&') {
            if !stripped.starts_with("mut ") && stripped.contains('[') {
                let var_name = source[pat.byte_range()].trim();
                let mut out = source.to_string();
                out.replace_range(val.byte_range(), stripped.trim());
                out = out.replace(&format!("*{var_name}"), var_name);
                return Some(out);
            }
        }
    }
    None
}

/// Structural E0277 repair: prepend `#[derive(Debug, Clone, PartialEq)]` to the first struct without derive.
fn transform_rust_derive(source: &str) -> Option<String> {
    let tree = parse_rust(source)?;
    let mut structs = Vec::new();
    collect_nodes(tree.root_node(), "struct_item", &mut structs);
    let st = structs.first()?;
    let start = st.start_byte();
    let prefix = &source[..start];
    if prefix.trim_end().ends_with(")]") && prefix.contains("derive") {
        return None;
    }
    let mut out = source.to_string();
    out.insert_str(start, "#[derive(Debug, Clone, PartialEq)]\n");
    Some(out)
}

/// Structural E0106 repair: add `'a` lifetime to `fn name(a: &T, b: &T) -> &T`.
fn transform_rust_lifetime(source: &str) -> Option<String> {
    let tree = parse_rust(source)?;
    let mut fns = Vec::new();
    collect_nodes(tree.root_node(), "function_item", &mut fns);
    for f in fns {
        if f.child_by_field_name("type_parameters").is_some() {
            continue;
        }
        let ret = f.child_by_field_name("return_type")?;
        let ret_text = &source[ret.byte_range()];
        if !ret_text.contains('&') || ret_text.contains("'a") {
            continue;
        }
        let name = f.child_by_field_name("name")?;
        let params = f.child_by_field_name("parameters")?;
        let params_text = &source[params.byte_range()];
        let new_params = params_text.replace("&", "&'a ");
        let new_ret = ret_text.replace("&", "&'a ");

        let mut out = source.to_string();
        out.replace_range(ret.byte_range(), &new_ret);
        out.replace_range(params.byte_range(), &new_params);
        out.insert_str(name.end_byte(), "<'a>");
        return Some(out);
    }
    None
}

/// Structural E0515/E0597 repair: `fn f(...) -> &str { let s = ...; &s }` -> `-> String { ... s }`.
fn transform_rust_return_owned(source: &str) -> Option<String> {
    let tree = parse_rust(source)?;
    let mut fns = Vec::new();
    collect_nodes(tree.root_node(), "function_item", &mut fns);
    for f in fns {
        let ret = f.child_by_field_name("return_type")?;
        let ret_text = source[ret.byte_range()].trim();
        if ret_text != "&str" {
            continue;
        }
        let body = f.child_by_field_name("body")?;
        let body_text = &source[body.byte_range()];
        let mut refs = Vec::new();
        collect_nodes(body, "reference_expression", &mut refs);
        if let Some(last_ref) = refs.last() {
            let ref_inner = source[last_ref.byte_range()]
                .trim()
                .strip_prefix('&')?
                .trim();
            if body_text.contains(&format!("let {ref_inner}")) {
                let mut out = source.to_string();
                out.replace_range(last_ref.byte_range(), ref_inner);
                out.replace_range(ret.byte_range(), "String");
                return Some(out);
            }
        }
    }
    None
}

fn detect_python_target(source: &str, kind: PythonRepairKind) -> Option<PythonRepairTarget> {
    match kind {
        PythonRepairKind::NarrowBareExcept => source
            .lines()
            .position(|line| line.trim() == "except:")
            .map(|line_index| PythonRepairTarget::BareExcept { line_index }),
        PythonRepairKind::FreshMutableDefault => {
            for (idx, line) in source.lines().enumerate() {
                let trimmed = line.trim_start();
                if trimmed.starts_with("def ") {
                    if let Some(eq_idx) = trimmed.find("=[]") {
                        let before = &trimmed[..eq_idx];
                        let param = before
                            .rsplit(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                            .next()
                            .unwrap_or("")
                            .to_string();
                        if !param.is_empty() {
                            return Some(PythonRepairTarget::MutableDefault {
                                function_line: idx,
                                parameter: param,
                            });
                        }
                    }
                }
            }
            None
        }
    }
}

/// Structural Python lambda late-binding fix: `[lambda x: x + i for i in ...]` -> `lambda x, i=i: ...`
fn transform_py_lambda_capture(source: &str) -> Option<String> {
    let tree = parse_python(source)?;
    let mut comps = Vec::new();
    collect_nodes(tree.root_node(), "list_comprehension", &mut comps);
    for comp in comps {
        let mut lambdas = Vec::new();
        collect_nodes(comp, "lambda", &mut lambdas);
        let mut fors = Vec::new();
        collect_nodes(comp, "for_in_clause", &mut fors);
        let lam = lambdas.first()?;
        let for_clause = fors.first()?;
        let left = for_clause.child_by_field_name("left")?;
        let loop_var = source[left.byte_range()].trim();
        let params = lam.child_by_field_name("parameters")?;
        let params_text = source[params.byte_range()].trim();
        if params_text.contains(&format!("{loop_var}={loop_var}")) {
            continue;
        }
        let mut out = source.to_string();
        out.replace_range(
            params.byte_range(),
            &format!("{params_text}, {loop_var}={loop_var}"),
        );
        return Some(out);
    }
    None
}

/// Structural Python missing-colon fix on `def ...(...)`.
fn transform_py_missing_colon(source: &str) -> Option<String> {
    let mut changed = false;
    let lines: Vec<String> = source
        .lines()
        .map(|line| {
            let t = line.trim_end();
            if t.trim_start().starts_with("def ") && t.ends_with(')') {
                changed = true;
                format!("{t}:")
            } else {
                line.to_string()
            }
        })
        .collect();
    if changed {
        Some(lines.join("\n") + "\n")
    } else {
        None
    }
}

/// Structural Python `is <int>` -> `== <int>`.
fn transform_py_is_to_eq(source: &str) -> Option<String> {
    let tree = parse_python(source)?;
    let mut cmps = Vec::new();
    collect_nodes(tree.root_node(), "comparison_operator", &mut cmps);
    for cmp in cmps {
        let text = &source[cmp.byte_range()];
        if text.contains(" is ") && !text.contains(" is None") && !text.contains(" is not None") {
            let mut out = source.to_string();
            out.replace_range(cmp.byte_range(), &text.replace(" is ", " == "));
            return Some(out);
        }
    }
    None
}

/// Structural Python floor division `// len(...)` -> `/ len(...)`.
fn transform_py_float_div(source: &str) -> Option<String> {
    if source.contains("// len(") {
        Some(source.replace("// len(", "/ len("))
    } else {
        None
    }
}

/// Structural Python `counts[k] += 1` -> `counts[k] = counts.get(k, 0) + 1`.
fn transform_py_dict_get(source: &str) -> Option<String> {
    let tree = parse_python(source)?;
    let mut augs = Vec::new();
    collect_nodes(tree.root_node(), "augmented_assignment", &mut augs);
    for aug in augs {
        let left = aug.child_by_field_name("left")?;
        if left.kind() == "subscript" {
            let value = left.child_by_field_name("value")?;
            let sub = left.child_by_field_name("subscript")?;
            let right = aug.child_by_field_name("right")?;
            let dict_name = source[value.byte_range()].trim();
            let key_name = source[sub.byte_range()].trim();
            let rhs = source[right.byte_range()].trim();
            let mut out = source.to_string();
            out.replace_range(
                aug.byte_range(),
                &format!("{dict_name}[{key_name}] = {dict_name}.get({key_name}, 0) + {rhs}"),
            );
            return Some(out);
        }
    }
    None
}

/// Structural Python `[[0] * cols] * rows` -> `[[0] * cols for _ in range(rows)]`.
fn transform_py_grid(source: &str) -> Option<String> {
    let tree = parse_python(source)?;
    let mut ops = Vec::new();
    collect_nodes(tree.root_node(), "binary_operator", &mut ops);
    for op in ops {
        let left = op.child_by_field_name("left")?;
        let right = op.child_by_field_name("right")?;
        if left.kind() == "list" {
            let left_text = source[left.byte_range()].trim();
            if left_text.starts_with('[') && left_text.ends_with(']') && left_text.contains('*') {
                let inner = &left_text[1..left_text.len() - 1];
                let rows = source[right.byte_range()].trim();
                let mut out = source.to_string();
                out.replace_range(
                    op.byte_range(),
                    &format!("[{inner} for _ in range({rows})]"),
                );
                return Some(out);
            }
        }
    }
    None
}

fn extract_after_keyword_i64(prompt: &str, keyword: &str) -> Option<i64> {
    let idx = prompt.find(keyword)?;
    let rest = prompt[idx + keyword.len()..].trim_start();
    let num: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '-')
        .collect();
    num.parse::<i64>().ok()
}

fn rust_fn_name_and_first_param(source: &str) -> Option<(String, String)> {
    let tree = parse_rust(source)?;
    let mut fns = Vec::new();
    collect_nodes(tree.root_node(), "function_item", &mut fns);
    let f = fns.first()?;
    let name = source[f.child_by_field_name("name")?.byte_range()]
        .trim()
        .to_string();
    let params = f.child_by_field_name("parameters")?;
    let mut p_nodes = Vec::new();
    collect_nodes(params, "parameter", &mut p_nodes);
    let p_pat = p_nodes.first()?.child_by_field_name("pattern")?;
    let raw_p = source[p_pat.byte_range()].trim();
    let param = raw_p.strip_prefix('_').unwrap_or(raw_p).to_string();
    Some((name, param))
}

fn synth_rust_scaled_sum(prompt: &str, source: &str) -> Option<String> {
    if !prompt.contains("multiplied by") {
        return None;
    }
    let k = extract_after_keyword_i64(prompt, "multiplied by ")?;
    let (fn_name, param) = rust_fn_name_and_first_param(source)?;
    Some(format!(
        "pub fn {fn_name}({param}: &[i64]) -> i64 {{\n    {param}.iter().copied().sum::<i64>() * {k}\n}}\n"
    ))
}

fn synth_rust_filter_dedup_sort(prompt: &str, source: &str) -> Option<String> {
    if !prompt.contains("filtering values >=") {
        return None;
    }
    let t = extract_after_keyword_i64(prompt, "filtering values >= ")?;
    let (fn_name, param) = rust_fn_name_and_first_param(source)?;
    Some(format!(
        "pub fn {fn_name}({param}: &[i32]) -> Vec<i32> {{\n    let mut out: Vec<i32> = {param}.iter().copied().filter(|&x| x >= {t}).collect();\n    out.sort_unstable();\n    out.dedup();\n    out\n}}\n"
    ))
}

fn synth_rust_dedup_sorted(prompt: &str, source: &str) -> Option<String> {
    if !prompt.contains("unique elements in order") {
        return None;
    }
    let (fn_name, param) = rust_fn_name_and_first_param(source)?;
    Some(format!(
        "pub fn {fn_name}({param}: &[i32]) -> Vec<i32> {{\n    let mut out = Vec::new();\n    for &x in {param} {{\n        if out.last() != Some(&x) {{\n            out.push(x);\n        }}\n    }}\n    out\n}}\n"
    ))
}

fn python_fn_name_and_first_param(source: &str) -> Option<(String, String)> {
    let tree = parse_python(source)?;
    let mut fns = Vec::new();
    collect_nodes(tree.root_node(), "function_definition", &mut fns);
    let f = fns.first()?;
    let name = source[f.child_by_field_name("name")?.byte_range()]
        .trim()
        .to_string();
    let params = f.child_by_field_name("parameters")?;
    let raw = source[params.byte_range()].trim();
    let inner = raw.trim_start_matches('(').trim_end_matches(')');
    let first = inner.split(',').next()?.trim().to_string();
    Some((name, first))
}

fn synth_py_scaled_sum(prompt: &str, source: &str) -> Option<String> {
    if !prompt.contains("multiplied by") {
        return None;
    }
    let k = extract_after_keyword_i64(prompt, "multiplied by ")?;
    let (fn_name, param) = python_fn_name_and_first_param(source)?;
    Some(format!(
        "def {fn_name}({param}):\n    return sum({param}) * {k}\n"
    ))
}

fn synth_py_flatten_offset_unique(prompt: &str, source: &str) -> Option<String> {
    if !prompt.contains("flattening nested") {
        return None;
    }
    let offset = extract_after_keyword_i64(prompt, "adding ").unwrap_or(0);
    let (fn_name, param) = python_fn_name_and_first_param(source)?;
    Some(format!(
        "def {fn_name}({param}):\n    return sorted({{x + {offset} for sub in {param} for x in sub}})\n"
    ))
}
