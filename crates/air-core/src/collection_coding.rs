//! Restricted executable collection IR: bounded traversal, predicates, transforms,
//! conditional reduction and cross-language source lowering. No stored programs.
use crate::indexed::Result;
use serde::{Deserialize, Serialize};

const MAX_ITEMS: usize = 4096;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Predicate {
    All,
    Positive,
    Negative,
    Even,
    Odd,
    Nonzero,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Transform {
    Identity,
    Double,
    Square,
    Negate,
    Absolute,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reduce {
    Sum,
    Count,
    First,
    Maximum,
    Minimum,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Program {
    pub predicate: Predicate,
    pub transform: Transform,
    pub reduce: Reduce,
}
fn selected(p: Predicate, x: i64) -> bool {
    match p {
        Predicate::All => true,
        Predicate::Positive => x > 0,
        Predicate::Negative => x < 0,
        Predicate::Even => x % 2 == 0,
        Predicate::Odd => x % 2 != 0,
        Predicate::Nonzero => x != 0,
    }
}
fn apply(t: Transform, x: i64) -> Option<i64> {
    match t {
        Transform::Identity => Some(x),
        Transform::Double => x.checked_mul(2),
        Transform::Square => x.checked_mul(x),
        Transform::Negate => x.checked_neg(),
        Transform::Absolute => x.checked_abs(),
    }
}
/// None means empty first/min/max, arithmetic overflow, or exceeded input budget.
pub fn execute(p: Program, items: &[i64]) -> Option<i64> {
    if items.len() > MAX_ITEMS {
        return None;
    }
    let mut acc = match p.reduce {
        Reduce::Sum | Reduce::Count => Some(0i64),
        _ => None,
    };
    for &x in items {
        if !selected(p.predicate, x) {
            continue;
        }
        let y = apply(p.transform, x)?;
        acc = match p.reduce {
            Reduce::Sum => Some(acc?.checked_add(y)?),
            Reduce::Count => Some(acc?.checked_add(1)?),
            Reduce::First => return Some(y),
            Reduce::Maximum => Some(acc.map_or(y, |v| v.max(y))),
            Reduce::Minimum => Some(acc.map_or(y, |v| v.min(y))),
        };
    }
    acc
}
/// Strict controlled request syntax. Unknown terms abstain; no keyword guessing.
/// Example: collect positive_square_sum: positive square sum
pub fn parse(task: &str) -> Result<Option<(String, Program)>> {
    let Some(rest) = task.strip_prefix("collect ") else {
        return Ok(None);
    };
    let (name, body) = rest
        .split_once(':')
        .ok_or("expected collect NAME: PREDICATE TRANSFORM REDUCE")?;
    let name = name.trim();
    if !valid_name(name) {
        return Err("invalid collection function name".into());
    }
    let parts: Vec<_> = body.split_whitespace().collect();
    if parts.len() != 3 {
        return Err("collection requires exactly three operations".into());
    }
    let predicate = match parts[0] {
        "all" => Predicate::All,
        "positive" => Predicate::Positive,
        "negative" => Predicate::Negative,
        "even" => Predicate::Even,
        "odd" => Predicate::Odd,
        "nonzero" => Predicate::Nonzero,
        _ => return Ok(None),
    };
    let transform = match parts[1] {
        "identity" => Transform::Identity,
        "double" => Transform::Double,
        "square" => Transform::Square,
        "negate" => Transform::Negate,
        "absolute" => Transform::Absolute,
        _ => return Ok(None),
    };
    let reduce = match parts[2] {
        "sum" => Reduce::Sum,
        "count" => Reduce::Count,
        "first" => Reduce::First,
        "max" => Reduce::Maximum,
        "min" => Reduce::Minimum,
        _ => return Ok(None),
    };
    Ok(Some((
        name.into(),
        Program {
            predicate,
            transform,
            reduce,
        },
    )))
}

/// Compositional natural-language reducer for bounded collection tasks.
/// Requires an explicit `air_*` function name and an explicit reduction operator;
/// unknown tasks return `None` (abstain) rather than guessing.
pub fn reduce_natural_language(task: &str) -> Option<(String, Program)> {
    let name = task
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .find(|tok| valid_name(tok))?
        .to_owned();
    let lower = task.to_ascii_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .filter(|w| !w.is_empty())
        .collect();
    let has = |targets: &[&str]| words.iter().any(|w| targets.contains(w));

    let reduce = if has(&["sum", "total"]) {
        Reduce::Sum
    } else if has(&["count", "number"]) {
        Reduce::Count
    } else if has(&["first"]) {
        Reduce::First
    } else if has(&["max", "maximum", "largest"]) {
        Reduce::Maximum
    } else if has(&["min", "minimum", "smallest"]) {
        Reduce::Minimum
    } else {
        return None;
    };

    let predicate = if has(&["positive"]) {
        Predicate::Positive
    } else if has(&["negative"]) {
        Predicate::Negative
    } else if has(&["even"]) {
        Predicate::Even
    } else if has(&["odd"]) {
        Predicate::Odd
    } else if has(&["nonzero"]) {
        Predicate::Nonzero
    } else {
        Predicate::All
    };

    let transform = if has(&["square", "squares", "squared"]) {
        Transform::Square
    } else if has(&["double", "doubled"]) {
        Transform::Double
    } else if has(&["negate", "negated"]) {
        Transform::Negate
    } else if has(&["absolute", "abs"]) {
        Transform::Absolute
    } else {
        Transform::Identity
    };

    Some((
        name,
        Program {
            predicate,
            transform,
            reduce,
        },
    ))
}
fn valid_name(name: &str) -> bool {
    // A deliberately narrow cross-language identifier namespace, avoiding keywords.
    name.starts_with("air_")
        && name.len() > 4
        && name.len() <= 64
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
/// Lower the same typed program to either language; no arbitrary source interpolation.
pub fn render(language: &str, name: &str, p: Program) -> Result<String> {
    if !valid_name(name) {
        return Err("collection function name must start with air_".into());
    }
    let predicate = match p.predicate {
        Predicate::All => "true",
        Predicate::Positive => "x > 0",
        Predicate::Negative => "x < 0",
        Predicate::Even => "x % 2 == 0",
        Predicate::Odd => "x % 2 != 0",
        Predicate::Nonzero => "x != 0",
    };
    let initial = matches!(p.reduce, Reduce::Sum | Reduce::Count);
    match language {
        "rust" => {
            let transform = match p.transform {
                Transform::Identity => "x",
                Transform::Double => "x.checked_mul(2)?",
                Transform::Square => "x.checked_mul(x)?",
                Transform::Negate => "x.checked_neg()?",
                Transform::Absolute => "x.checked_abs()?",
            };
            let reduction = match p.reduce {
                Reduce::Sum => "acc = Some(acc?.checked_add(y)?);",
                Reduce::Count => "acc = Some(acc?.checked_add(1)?);",
                Reduce::First => "return Some(y);",
                Reduce::Maximum => "acc = Some(acc.map_or(y, |v| v.max(y)));",
                Reduce::Minimum => "acc = Some(acc.map_or(y, |v| v.min(y)));",
            };
            let init = if initial { "Some(0)" } else { "None" };
            Ok(format!("pub fn {name}(items: &[i64]) -> Option<i64> {{\n    if items.len() > {MAX_ITEMS} {{ return None; }}\n    let mut acc: Option<i64> = {init};\n    for &x in items {{\n        if !({predicate}) {{ continue; }}\n        let y = {transform};\n        {reduction}\n    }}\n    acc\n}}"))
        }
        "python" => {
            let predicate = if predicate == "true" {
                "True"
            } else {
                predicate
            };
            let transform = match p.transform {
                Transform::Identity => "x",
                Transform::Double => "x * 2",
                Transform::Square => "x * x",
                Transform::Negate => "-x",
                Transform::Absolute => "abs(x)",
            };
            let reduction=match p.reduce{Reduce::Sum=>"acc += y\n        if not -(1 << 63) <= acc < (1 << 63):\n            return None",Reduce::Count=>"acc += 1",Reduce::First=>"return y",Reduce::Maximum=>"acc = y if acc is None else max(acc, y)",Reduce::Minimum=>"acc = y if acc is None else min(acc, y)"};
            let init = if initial { "0" } else { "None" };
            Ok(format!("def {name}(items):\n    if type(items) not in (list, tuple) or len(items) > {MAX_ITEMS}:\n        return None\n    if any(type(x) is not int or not -(1 << 63) <= x < (1 << 63) for x in items):\n        return None\n    acc = {init}\n    for x in items:\n        if not ({predicate}):\n            continue\n        y = {transform}\n        if not -(1 << 63) <= y < (1 << 63):\n            return None\n        {reduction}\n    return acc"))
        }
        _ => Err("unsupported collection target".into()),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn composition_and_boundaries() {
        let (name, p) = parse("collect air_positive_square_sum: positive square sum")
            .unwrap()
            .unwrap();
        assert_eq!(execute(p, &[-4, 0, 2, 3]), Some(13));
        assert_eq!(execute(p, &[]), Some(0));
        assert_eq!(execute(p, &[i64::MAX]), None);
        assert_eq!(execute(p, &vec![0; 4097]), None);
        assert!(render("rust", &name, p).unwrap().contains("checked_mul(x)"));
        assert!(render("python", &name, p)
            .unwrap()
            .contains("for x in items"));
        let (_, q) = parse("collect air_negative_absolute_max: negative absolute max")
            .unwrap()
            .unwrap();
        assert_eq!(execute(q, &[-2, -9, 100]), Some(9));
        assert_eq!(execute(q, &[2, 0]), None);
        assert_eq!(execute(q, &[i64::MIN]), None);
        let (_, r) = parse("collect air_first_odd: odd identity first")
            .unwrap()
            .unwrap();
        assert_eq!(execute(r, &[2, -3, 5]), Some(-3));
        assert!(parse("collect air_unknown: all missing sum")
            .unwrap()
            .is_none());
        assert!(parse("collect air_bad;: all identity sum").is_err());
    }
    #[test]
    fn every_composition_is_renderable() {
        for predicate in [
            Predicate::All,
            Predicate::Positive,
            Predicate::Negative,
            Predicate::Even,
            Predicate::Odd,
            Predicate::Nonzero,
        ] {
            for transform in [
                Transform::Identity,
                Transform::Double,
                Transform::Square,
                Transform::Negate,
                Transform::Absolute,
            ] {
                for reduce in [
                    Reduce::Sum,
                    Reduce::Count,
                    Reduce::First,
                    Reduce::Maximum,
                    Reduce::Minimum,
                ] {
                    let p = Program {
                        predicate,
                        transform,
                        reduce,
                    };
                    assert!(render("rust", "air_test", p).is_ok());
                    assert!(render("python", "air_test", p).is_ok());
                }
            }
        }
    }
    #[test]
    fn nl_reduction_composes_without_prefix() {
        let (name, prog) =
            reduce_natural_language("Implement air_pos_sq returning the sum of positive squares")
                .unwrap();
        assert_eq!(name, "air_pos_sq");
        assert_eq!(prog.predicate, Predicate::Positive);
        assert_eq!(prog.transform, Transform::Square);
        assert_eq!(prog.reduce, Reduce::Sum);
        assert_eq!(execute(prog, &[-3, 2, 4]), Some(20));
        assert!(reduce_natural_language("sort a graph topologically").is_none());
    }
}
