//! Executable compositional arithmetic capabilities, not source templates.
//! The domain is deliberately narrow: checked i64 binary integer procedures.
//! Learning uses independent examples; equivalence beyond those is not proved.
use crate::indexed::Result;
use crate::skills::{self, Instruction, Skill};
use air_weights::{ArchiveBuilder, ArchiveReader};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const SECTION: &str = "coding.procedures";
const MAX_CAPABILITIES: usize = 128;
const MAX_SECTION: usize = 1024 * 1024;
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Capability {
    pub skill: Skill,
    pub train: Vec<(i64, i64, i64)>,
    pub validation: Vec<(i64, i64, i64)>,
}
fn identifier(s: &str) -> bool {
    let mut bytes = s.bytes();
    bytes
        .next()
        .is_some_and(|b| b.is_ascii_alphabetic() && b != b'_')
        && s.len() <= 64
        && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
        && ![
            "fn", "let", "mut", "pub", "self", "Self", "super", "crate", "type", "impl", "struct",
            "enum", "trait", "const", "static", "match", "loop", "for", "while", "if", "else",
            "return", "break", "continue", "move", "async", "await", "unsafe", "extern", "use",
            "mod", "in", "ref", "as", "where", "dyn", "true", "false", "abstract", "become", "box",
            "do", "final", "macro", "override", "priv", "typeof", "unsized", "virtual", "yield",
            "try", "gen", "def", "class", "import", "from", "pass", "lambda", "with", "raise",
            "except", "finally", "del", "global", "nonlocal", "assert", "and", "or", "not", "is",
            "None", "True", "False",
        ]
        .contains(&s)
}
impl Capability {
    pub fn validate(&self) -> Result<()> {
        if !identifier(&self.skill.name)
            || self.skill.arity != 2
            || self.train.len() < 3
            || self.train.len() > 64
            || self.validation.len() < 2
            || self.validation.len() > 64
        {
            return Err("invalid capability bounds".into());
        }
        let train: BTreeSet<_> = self.train.iter().map(|(a, b, _)| (*a, *b)).collect();
        let validation: BTreeSet<_> = self.validation.iter().map(|(a, b, _)| (*a, *b)).collect();
        if train.len() != self.train.len()
            || validation.len() != self.validation.len()
            || !train.is_disjoint(&validation)
        {
            return Err("non-independent examples".into());
        }
        let program = skills::compile(&self.skill)?;
        if !self
            .train
            .iter()
            .chain(&self.validation)
            .all(|(a, b, y)| skills::run(&program, &[*a, *b], 256).ok() == Some(*y))
        {
            return Err("capability failed examples".into());
        }
        Ok(())
    }
}
pub fn learn(name: &str, samples: crate::synthesis::Samples) -> Result<Option<Capability>> {
    if !identifier(name) {
        return Err("invalid capability name".into());
    }
    let Some(candidate) = crate::synthesis::discover(name, &samples)? else {
        return Ok(None);
    };
    let cap = Capability {
        skill: candidate.skill,
        train: samples.train,
        validation: samples.validation,
    };
    cap.validate()?;
    Ok(Some(cap))
}
pub fn load(archive: &ArchiveReader) -> Result<Vec<Capability>> {
    let Some(bytes) = archive.section(SECTION) else {
        return Ok(Vec::new());
    };
    if bytes.len() > MAX_SECTION {
        return Err("capability section too large".into());
    }
    let caps: Vec<Capability> = serde_json::from_slice(bytes)?;
    validate_all(&caps)?;
    Ok(caps)
}
fn validate_all(caps: &[Capability]) -> Result<()> {
    if caps.len() > MAX_CAPABILITIES {
        return Err("too many capabilities".into());
    }
    let mut names = BTreeSet::new();
    for cap in caps {
        cap.validate()?;
        if !names.insert(&cap.skill.name) {
            return Err("duplicate capability".into());
        }
    }
    Ok(())
}
pub fn pack(caps: &[Capability]) -> Result<Vec<u8>> {
    validate_all(caps)?;
    let bytes = serde_json::to_vec(caps)?;
    if bytes.len() > MAX_SECTION {
        return Err("capability section too large".into());
    }
    let mut archive = ArchiveBuilder::new("air-executable-procedures-v1");
    archive.add_language("rust")?;
    archive.add_language("python")?;
    archive.add_section(SECTION, "procedures", &bytes)?;
    Ok(archive.finish()?)
}
/// Compose compiled procedures using a bounded postfix expression.
/// Grammar: "compose NAME: a b CAPABILITY ..."; no arbitrary code accepted.
/// Built-in checked add/sub/mul are primitives, not learned capabilities.
/// Each activation substitutes arguments into executable instructions.
pub fn compose(task: &str, caps: &[Capability]) -> Result<Option<(String, Vec<Instruction>)>> {
    let Some(rest) = task.strip_prefix("compose ") else {
        return Ok(None);
    };
    let (name, expr) = rest
        .split_once(':')
        .ok_or("expected compose NAME: postfix expression")?;
    if !identifier(name.trim()) {
        return Err("invalid function name".into());
    }
    let mut stack: Vec<Vec<Instruction>> = Vec::new();
    let mut count = 0;
    for token in expr.split_whitespace() {
        count += 1;
        if count > 64 {
            return Err("composition token bound".into());
        }
        if token == "a" || token == "b" {
            stack.push(vec![Instruction::Arg(u8::from(token == "b"))]);
            continue;
        }
        if let Ok(value) = token.parse::<i64>() {
            stack.push(vec![Instruction::Const(value)]);
            continue;
        }
        let operation = match token {
            "add" => vec![Instruction::Arg(0), Instruction::Arg(1), Instruction::Add],
            "sub" => vec![Instruction::Arg(0), Instruction::Arg(1), Instruction::Sub],
            "mul" => vec![Instruction::Arg(0), Instruction::Arg(1), Instruction::Mul],
            _ => {
                let Some(cap) = caps.iter().find(|cap| cap.skill.name == token) else {
                    return Ok(None);
                };
                skills::compile(&cap.skill)?
            }
        };
        let b = stack.pop().ok_or("missing right operand")?;
        let a = stack.pop().ok_or("missing left operand")?;
        let mut code = Vec::new();
        for op in operation {
            match op {
                Instruction::Arg(0) => code.extend_from_slice(&a),
                Instruction::Arg(1) => code.extend_from_slice(&b),
                Instruction::Arg(_) => return Err("invalid argument".into()),
                _ => code.push(op),
            }
            if code.len() > 256 {
                return Err("composition instruction bound".into());
            }
        }
        // Substitution may discard an argument that would otherwise overflow.
        // The IR defines lazy expression substitution, not eager function calls.
        stack.push(code);
    }
    if stack.len() != 1 {
        return Err("invalid composition stack".into());
    }
    Ok(Some((name.trim().into(), stack.pop().unwrap())))
}
/// Emit source from instructions; Rust and Python have matching checked i64 semantics.
pub fn render(language: &str, name: &str, code: &[Instruction]) -> Result<String> {
    if !identifier(name) || code.len() > 256 {
        return Err("source bounds".into());
    }
    let mut stack: Vec<String> = Vec::new();
    let mut lines = Vec::new();
    for op in code {
        match op {
            Instruction::Arg(i) => stack.push(match i {
                0 => "a".into(),
                1 => "b".into(),
                _ => return Err("argument index".into()),
            }),
            Instruction::Const(v) => stack.push(if language == "rust" {
                format!("{v}i64")
            } else {
                v.to_string()
            }),
            _ => {
                let b = stack.pop().ok_or("stack underflow")?;
                let a = stack.pop().ok_or("stack underflow")?;
                let (method, symbol) = match op {
                    Instruction::Add => ("checked_add", "+"),
                    Instruction::Sub => ("checked_sub", "-"),
                    Instruction::Mul => ("checked_mul", "*"),
                    _ => unreachable!(),
                };
                let var = format!("_v{}", lines.len());
                if language == "rust" {
                    lines.push(format!("    let {var} = ({a}).{method}({b})?;"))
                } else if language == "python" {
                    lines.push(format!("    {var} = ({a}) {symbol} ({b})\n    if not -(1 << 63) <= {var} < (1 << 63):\n        return None"))
                } else {
                    return Err("unsupported language".into());
                }
                stack.push(var);
            }
        }
    }
    if stack.len() != 1 {
        return Err("invalid final stack".into());
    }
    let value = stack.pop().unwrap();
    match language{
        "rust"=>Ok(format!("pub fn {name}(a: i64, b: i64) -> Option<i64> {{\n{}\n    Some({value})\n}}",lines.join("\n"))),
        "python"=>Ok(format!("def {name}(a, b):\n    if type(a) is not int or type(b) is not int or not (-(1 << 63) <= a < (1 << 63) and -(1 << 63) <= b < (1 << 63)):\n        return None\n{}\n    return {value}",lines.join("\n"))),
        _=>Err("unsupported language".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn learned_procedure_composes_on_unseen_inputs() {
        let samples = crate::synthesis::Samples {
            train: vec![(2, 3, 7), (3, 5, 16), (4, 7, 29)],
            validation: vec![(6, 9, 55), (11, 13, 144)],
        };
        let cap = learn("product_plus_one", samples).unwrap().unwrap();
        let archive = ArchiveReader::from_bytes(pack(&[cap]).unwrap()).unwrap();
        let caps = load(&archive).unwrap();
        let (name, code) = compose("compose novel: a b product_plus_one 2 mul", &caps)
            .unwrap()
            .unwrap();
        assert_eq!(skills::run(&code, &[8, 10], 256).unwrap(), 162);
        assert_eq!(skills::run(&code, &[-3, 5], 256).unwrap(), -28);
        assert!(skills::run(&code, &[i64::MAX, 2], 256).is_err());
        assert!(render("rust", &name, &code)
            .unwrap()
            .contains("checked_mul"));
        assert!(render("python", &name, &code)
            .unwrap()
            .contains("def novel"));
        assert!(compose("compose unknown: a b missing", &caps)
            .unwrap()
            .is_none());
        assert!(compose("compose invalid: a add", &caps).is_err());
    }
    #[test]
    fn rejects_invalid_evidence_and_injection() {
        let samples = crate::synthesis::Samples {
            train: vec![(2, 3, 7), (3, 5, 16), (4, 7, 29)],
            validation: vec![(2, 3, 7), (11, 13, 144)],
        };
        assert!(learn("bad", samples).is_err());
        assert!(compose("compose x;evil: a b add", &[]).is_err());
        assert!(compose("compose fn: a b add", &[]).is_err());
        assert!(compose("write arbitrary game", &[]).unwrap().is_none());
    }
}
