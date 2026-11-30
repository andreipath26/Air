//! Bounded typed control-flow IR for executable, compositional AIR procedures.
//! This is an explicit operation layer; it does not claim unrestricted English understanding.
use crate::indexed::Result;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

pub const MAX_STEPS: usize = 100_000;
pub const MAX_NESTING: usize = 32;
pub const MAX_COLLECTION: usize = 4_096;
pub const MAX_NAME: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "value",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum Value {
    Unit,
    Bool(bool),
    Int(i64),
    Text(String),
    List(Vec<Value>),
    Point {
        x: i64,
        y: i64,
    },
    Grid {
        width: u32,
        height: u32,
        blocked: Vec<(u32, u32)>,
    },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Mod,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Expr {
    Literal {
        value: Value,
    },
    Variable {
        name: String,
    },
    Binary {
        operator: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Not {
        value: Box<Expr>,
    },
    Choose {
        condition: Box<Expr>,
        when_true: Box<Expr>,
        when_false: Box<Expr>,
    },
    List {
        items: Vec<Expr>,
    },
    Map {
        source: Box<Expr>,
        item: String,
        body: Box<Expr>,
    },
    Filter {
        source: Box<Expr>,
        item: String,
        predicate: Box<Expr>,
    },
    Reduce {
        source: Box<Expr>,
        item: String,
        accumulator: String,
        initial: Box<Expr>,
        body: Box<Expr>,
    },
    Search {
        source: Box<Expr>,
        item: String,
        predicate: Box<Expr>,
    },
    Point {
        x: Box<Expr>,
        y: Box<Expr>,
    },
    InBounds {
        point: Box<Expr>,
        grid: Box<Expr>,
    },
    Collides {
        left: Box<Expr>,
        right: Box<Expr>,
    },
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "step", rename_all = "snake_case", deny_unknown_fields)]
pub enum Statement {
    Assign {
        name: String,
        value: Expr,
    },
    Emit {
        value: Expr,
    },
    If {
        condition: Expr,
        then_steps: Vec<Statement>,
        else_steps: Vec<Statement>,
    },
    Repeat {
        count: u32,
        body: Vec<Statement>,
    },
    ForEach {
        source: Expr,
        item: String,
        body: Vec<Statement>,
    },
    Push {
        list: String,
        value: Expr,
    },
    Invoke {
        operation: String,
        args: Vec<Expr>,
        output: String,
    },
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Program {
    pub inputs: Vec<String>,
    pub body: Vec<Statement>,
    pub output: Option<Expr>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Execution {
    pub variables: BTreeMap<String, Value>,
    pub events: Vec<Value>,
    pub result: Value,
    pub steps: usize,
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_NAME
        && name
            .bytes()
            .next()
            .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
fn truth(v: Value) -> Result<bool> {
    if let Value::Bool(b) = v {
        Ok(b)
    } else {
        Err("expected boolean".into())
    }
}
fn integer(v: Value) -> Result<i64> {
    if let Value::Int(n) = v {
        Ok(n)
    } else {
        Err("expected integer".into())
    }
}

fn eval(
    expr: &Expr,
    vars: &mut HashMap<String, Value>,
    steps: &mut usize,
    depth: usize,
) -> Result<Value> {
    if depth > MAX_NESTING {
        return Err("expression nesting limit".into());
    }
    *steps += 1;
    if *steps > MAX_STEPS {
        return Err("execution step budget exceeded".into());
    }
    match expr {
        Expr::Literal { value } => {
            if let Value::List(v) = value {
                if v.len() > MAX_COLLECTION {
                    return Err("collection bound".into());
                }
            }
            Ok(value.clone())
        }
        Expr::Variable { name } => vars
            .get(name)
            .cloned()
            .ok_or_else(|| "unknown variable".into()),
        Expr::Not { value } => Ok(Value::Bool(!truth(eval(value, vars, steps, depth + 1)?)?)),
        Expr::Choose {
            condition,
            when_true,
            when_false,
        } => {
            if truth(eval(condition, vars, steps, depth + 1)?)? {
                eval(when_true, vars, steps, depth + 1)
            } else {
                eval(when_false, vars, steps, depth + 1)
            }
        }
        Expr::Binary {
            operator,
            left,
            right,
        } => {
            let a = eval(left, vars, steps, depth + 1)?;
            let b = eval(right, vars, steps, depth + 1)?;
            match operator {
                BinaryOp::Eq => Ok(Value::Bool(a == b)),
                BinaryOp::Ne => Ok(Value::Bool(a != b)),
                BinaryOp::And => Ok(Value::Bool(truth(a)? && truth(b)?)),
                BinaryOp::Or => Ok(Value::Bool(truth(a)? || truth(b)?)),
                BinaryOp::Add => Ok(Value::Int(
                    integer(a)?
                        .checked_add(integer(b)?)
                        .ok_or("integer overflow")?,
                )),
                BinaryOp::Sub => Ok(Value::Int(
                    integer(a)?
                        .checked_sub(integer(b)?)
                        .ok_or("integer overflow")?,
                )),
                BinaryOp::Mul => Ok(Value::Int(
                    integer(a)?
                        .checked_mul(integer(b)?)
                        .ok_or("integer overflow")?,
                )),
                BinaryOp::Mod => {
                    let x = integer(a)?;
                    let y = integer(b)?;
                    if y == 0 {
                        return Err("division by zero".into());
                    }
                    Ok(Value::Int(x.checked_rem(y).ok_or("integer overflow")?))
                }
                BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => {
                    let x = integer(a)?;
                    let y = integer(b)?;
                    Ok(Value::Bool(match operator {
                        BinaryOp::Lt => x < y,
                        BinaryOp::Le => x <= y,
                        BinaryOp::Gt => x > y,
                        _ => x >= y,
                    }))
                }
            }
        }
        Expr::List { items } => {
            if items.len() > MAX_COLLECTION {
                return Err("collection bound".into());
            }
            let mut out = Vec::with_capacity(items.len());
            for x in items {
                out.push(eval(x, vars, steps, depth + 1)?)
            }
            Ok(Value::List(out))
        }
        Expr::Map { source, item, body } => {
            let Value::List(xs) = eval(source, vars, steps, depth + 1)? else {
                return Err("map source must be a list".into());
            };
            if xs.len() > MAX_COLLECTION {
                return Err("collection bound".into());
            }
            let old = vars.get(item).cloned();
            let mut out = Vec::with_capacity(xs.len());
            for x in xs {
                vars.insert(item.clone(), x);
                out.push(eval(body, vars, steps, depth + 1)?);
            }
            restore(vars, item, old);
            Ok(Value::List(out))
        }
        Expr::Filter {
            source,
            item,
            predicate,
        } => {
            let Value::List(xs) = eval(source, vars, steps, depth + 1)? else {
                return Err("filter source must be a list".into());
            };
            if xs.len() > MAX_COLLECTION {
                return Err("collection bound".into());
            }
            let old = vars.get(item).cloned();
            let mut out = Vec::new();
            for x in xs {
                vars.insert(item.clone(), x.clone());
                if truth(eval(predicate, vars, steps, depth + 1)?)? {
                    out.push(x);
                }
            }
            restore(vars, item, old);
            Ok(Value::List(out))
        }
        Expr::Reduce {
            source,
            item,
            accumulator,
            initial,
            body,
        } => {
            let Value::List(xs) = eval(source, vars, steps, depth + 1)? else {
                return Err("reduce source must be a list".into());
            };
            if xs.len() > MAX_COLLECTION {
                return Err("collection bound".into());
            }
            let old_i = vars.get(item).cloned();
            let old_a = vars.get(accumulator).cloned();
            let mut acc = eval(initial, vars, steps, depth + 1)?;
            for x in xs {
                vars.insert(item.clone(), x);
                vars.insert(accumulator.clone(), acc);
                acc = eval(body, vars, steps, depth + 1)?;
            }
            restore(vars, item, old_i);
            restore(vars, accumulator, old_a);
            Ok(acc)
        }
        Expr::Search {
            source,
            item,
            predicate,
        } => {
            let Value::List(xs) = eval(source, vars, steps, depth + 1)? else {
                return Err("search source must be a list".into());
            };
            if xs.len() > MAX_COLLECTION {
                return Err("collection bound".into());
            }
            let old = vars.get(item).cloned();
            let mut found = Value::Unit;
            for x in xs {
                vars.insert(item.clone(), x.clone());
                if truth(eval(predicate, vars, steps, depth + 1)?)? {
                    found = x;
                    break;
                }
            }
            restore(vars, item, old);
            Ok(found)
        }
        Expr::Point { x, y } => Ok(Value::Point {
            x: integer(eval(x, vars, steps, depth + 1)?)?,
            y: integer(eval(y, vars, steps, depth + 1)?)?,
        }),
        Expr::InBounds { point, grid } => {
            let Value::Point { x, y } = eval(point, vars, steps, depth + 1)? else {
                return Err("expected point".into());
            };
            let Value::Grid { width, height, .. } = eval(grid, vars, steps, depth + 1)? else {
                return Err("expected grid".into());
            };
            Ok(Value::Bool(
                x >= 0 && y >= 0 && (x as u64) < width as u64 && (y as u64) < height as u64,
            ))
        }
        Expr::Collides { left, right } => {
            let a = eval(left, vars, steps, depth + 1)?;
            let b = eval(right, vars, steps, depth + 1)?;
            match (&a, &b) {
                (Value::Point { x, y }, Value::Point { x: bx, y: by }) => {
                    Ok(Value::Bool(x == bx && y == by))
                }
                (
                    Value::Point { x, y },
                    Value::Grid {
                        width,
                        height,
                        blocked,
                    },
                )
                | (
                    Value::Grid {
                        width,
                        height,
                        blocked,
                    },
                    Value::Point { x, y },
                ) => {
                    let hit = *x < 0
                        || *y < 0
                        || (*x as u64) >= *width as u64
                        || (*y as u64) >= *height as u64
                        || blocked
                            .iter()
                            .any(|(bx, by)| *x == *bx as i64 && *y == *by as i64);
                    Ok(Value::Bool(hit))
                }
                _ => Err("collision expects points or point and grid".into()),
            }
        }
    }
}
fn restore(vars: &mut HashMap<String, Value>, name: &str, old: Option<Value>) {
    if let Some(v) = old {
        vars.insert(name.into(), v);
    } else {
        vars.remove(name);
    }
}
fn run_steps(
    body: &[Statement],
    vars: &mut HashMap<String, Value>,
    events: &mut Vec<Value>,
    steps: &mut usize,
    depth: usize,
    caps: &CapabilityRegistry,
) -> Result<()> {
    if depth > MAX_NESTING {
        return Err("control-flow nesting limit".into());
    }
    for statement in body {
        *steps += 1;
        if *steps > MAX_STEPS {
            return Err("execution step budget exceeded".into());
        }
        match statement {
            Statement::Assign { name, value } => {
                let evaluated = eval(value, vars, steps, depth + 1)?;
                vars.insert(name.clone(), evaluated);
            }
            Statement::Emit { value } => {
                events.push(eval(value, vars, steps, depth + 1)?);
                if events.len() > MAX_COLLECTION {
                    return Err("event bound".into());
                }
            }
            Statement::If {
                condition,
                then_steps,
                else_steps,
            } => {
                if truth(eval(condition, vars, steps, depth + 1)?)? {
                    run_steps(then_steps, vars, events, steps, depth + 1, caps)?
                } else {
                    run_steps(else_steps, vars, events, steps, depth + 1, caps)?
                }
            }
            Statement::Repeat { count, body } => {
                if *count as usize > MAX_COLLECTION {
                    return Err("loop bound".into());
                }
                for _ in 0..*count {
                    run_steps(body, vars, events, steps, depth + 1, caps)?
                }
            }
            Statement::ForEach { source, item, body } => {
                let Value::List(xs) = eval(source, vars, steps, depth + 1)? else {
                    return Err("iteration source must be a list".into());
                };
                if xs.len() > MAX_COLLECTION {
                    return Err("collection bound".into());
                }
                let old = vars.get(item).cloned();
                for x in xs {
                    vars.insert(item.clone(), x);
                    run_steps(body, vars, events, steps, depth + 1, caps)?;
                }
                restore(vars, item, old);
            }
            Statement::Push { list, value } => {
                let v = eval(value, vars, steps, depth + 1)?;
                let Some(Value::List(xs)) = vars.get_mut(list) else {
                    return Err("push target must be a list".into());
                };
                if xs.len() >= MAX_COLLECTION {
                    return Err("collection bound".into());
                }
                xs.push(v);
            }
            Statement::Invoke {
                operation,
                args,
                output,
            } => {
                let cap = caps
                    .operations
                    .get(operation)
                    .ok_or("missing operation capability")?;
                if args.len() != cap.inputs.len() {
                    return Err("operation arity mismatch".into());
                }
                let mut call = HashMap::new();
                for (name, arg) in cap.inputs.iter().zip(args) {
                    call.insert(name.clone(), eval(arg, vars, steps, depth + 1)?);
                }
                let result = eval(&cap.output, &mut call, steps, depth + 1)?;
                vars.insert(output.clone(), result);
            }
        }
    }
    Ok(())
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Example {
    pub inputs: BTreeMap<String, Value>,
    pub expected: Value,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OperationCapability {
    pub name: String,
    pub inputs: Vec<String>,
    pub output: Expr,
    pub examples: Vec<Example>,
}
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilityRegistry {
    pub operations: BTreeMap<String, OperationCapability>,
}
impl CapabilityRegistry {
    fn validate_capability(cap: &OperationCapability) -> Result<()> {
        if !valid_name(&cap.name)
            || cap.inputs.is_empty()
            || cap.inputs.len() > 16
            || cap.examples.len() < 2
            || cap.examples.len() > 64
        {
            return Err("invalid capability bounds".into());
        }
        let mut names = std::collections::BTreeSet::new();
        for n in &cap.inputs {
            if !valid_name(n) || !names.insert(n) {
                return Err("invalid capability inputs".into());
            }
        }
        for example in &cap.examples {
            if example.inputs.len() != cap.inputs.len()
                || example.inputs.keys().any(|k| !names.contains(k))
            {
                return Err("example input mismatch".into());
            }
            let mut vars: HashMap<String, Value> = example
                .inputs
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
            let mut steps = 0;
            let actual = eval(&cap.output, &mut vars, &mut steps, 0)?;
            if actual != example.expected {
                return Err("capability example mismatch".into());
            }
        }
        Ok(())
    }
    /// Validate untrusted serialized registries before they can be executed.
    pub fn validate(&self) -> Result<()> {
        if self.operations.len() > 128 {
            return Err("too many capabilities".into());
        }
        for (key, cap) in &self.operations {
            if key != &cap.name {
                return Err("capability key/name mismatch".into());
            }
            Self::validate_capability(cap)?;
        }
        Ok(())
    }
    /// Acquisition accepts only bounded executable definitions that pass independent examples.
    pub fn acquire(&mut self, cap: OperationCapability) -> Result<()> {
        Self::validate_capability(&cap)?;
        self.operations.insert(cap.name.clone(), cap);
        Ok(())
    }
}
pub fn execute(
    program: &Program,
    inputs: BTreeMap<String, Value>,
    caps: &CapabilityRegistry,
) -> Result<Execution> {
    caps.validate()?;
    if program.inputs.len() > 64 || program.body.len() > MAX_COLLECTION {
        return Err("program bounds".into());
    }
    let declared: std::collections::BTreeSet<_> = program.inputs.iter().collect();
    if declared.len() != program.inputs.len()
        || program.inputs.iter().any(|k| !valid_name(k))
        || inputs.len() != program.inputs.len()
        || inputs.keys().any(|k| !declared.contains(k))
    {
        return Err("program input mismatch".into());
    }
    let mut vars: HashMap<String, Value> = inputs.into_iter().collect();
    let mut events = Vec::new();
    let mut steps = 0;
    run_steps(&program.body, &mut vars, &mut events, &mut steps, 0, caps)?;
    let result = if let Some(out) = &program.output {
        eval(out, &mut vars, &mut steps, 0)?
    } else {
        Value::Unit
    };
    Ok(Execution {
        variables: vars.into_iter().collect(),
        events,
        result,
        steps,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transition {
    pub from: String,
    pub event: String,
    pub when: Option<Expr>,
    pub to: String,
    pub assignments: BTreeMap<String, Expr>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StateMachine {
    pub states: Vec<String>,
    pub initial: String,
    pub transitions: Vec<Transition>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MachineState {
    pub state: String,
    pub variables: BTreeMap<String, Value>,
}
impl StateMachine {
    pub fn validate(&self) -> Result<()> {
        let states: std::collections::BTreeSet<_> = self.states.iter().collect();
        if states.len() != self.states.len()
            || !states.contains(&&self.initial)
            || self.states.len() > 128
            || self.transitions.len() > 1024
        {
            return Err("invalid state machine bounds".into());
        }
        for t in &self.transitions {
            if !states.contains(&&t.from) || !states.contains(&&t.to) || !valid_name(&t.event) {
                return Err("invalid transition".into());
            }
        }
        Ok(())
    }
    pub fn dispatch(&self, current: &MachineState, event: &str) -> Result<Option<MachineState>> {
        self.validate()?;
        let candidates: Vec<_> = self
            .transitions
            .iter()
            .filter(|t| t.from == current.state && t.event == event)
            .collect();
        let mut selected = None;
        for t in candidates {
            let mut vars: HashMap<String, Value> = current.variables.clone().into_iter().collect();
            let mut steps = 0;
            let matches = if let Some(g) = &t.when {
                truth(eval(g, &mut vars, &mut steps, 0)?)?
            } else {
                true
            };
            if matches {
                if selected.is_some() {
                    return Err("ambiguous state transition".into());
                }
                selected = Some((t, vars));
            }
        }
        let Some((t, mut vars)) = selected else {
            return Ok(None);
        };
        for (name, expr) in &t.assignments {
            let value = eval(expr, &mut vars, &mut 0, 0)?;
            vars.insert(name.clone(), value);
        }
        Ok(Some(MachineState {
            state: t.to.clone(),
            variables: vars.into_iter().collect(),
        }))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decomposition {
    pub operations: Vec<String>,
    pub missing: Vec<String>,
    pub supported: bool,
}
/// Conservative phrase-to-operation routing. Unknown semantic work is returned as missing
/// capabilities so a caller can escalate only those operations to its neural model.
pub fn decompose_goal(goal: &str, available: &[String]) -> Decomposition {
    let text = goal.to_ascii_lowercase();
    let mut found = std::collections::BTreeSet::new();
    let cues: [(&[&str], &str); 12] = [
        (&["if ", "when ", "unless ", "otherwise"], "conditional"),
        (
            &["choose", "branch", "predicate", "condition"],
            "branch_predicate",
        ),
        (
            &["map ", "transform", "filter ", "reduce ", "search", "find "],
            "collection_ops",
        ),
        (
            &["each ", "every ", "iterate", "loop", "repeat", "traverse"],
            "bounded_iteration",
        ),
        (
            &["state machine", "stateful", "state ", "transition"],
            "state_machine",
        ),
        (
            &["event", "on click", "on key", "on input"],
            "event_handling",
        ),
        (
            &["coordinate", "position", "grid", "tile"],
            "spatial_coordinates",
        ),
        (&["collision", "collide", "overlap"], "collision_detection"),
        (&["score", "mutable", "update state"], "mutable_state"),
        (&["goal", "create", "build", "make"], "goal_decomposition"),
        (
            &["learn ", "reuse ", "capability"],
            "capability_acquisition",
        ),
        (&["compose ", "combine "], "operation_composition"),
    ];
    for (words, op) in cues {
        if words.iter().any(|w| text.contains(w)) {
            found.insert(op.to_string());
        }
    }
    let operations: Vec<_> = found.into_iter().collect();
    let missing = operations
        .iter()
        .filter(|op| !available.iter().any(|a| a == *op))
        .cloned()
        .collect::<Vec<_>>();
    let supported = missing.is_empty();
    Decomposition {
        operations,
        missing,
        supported,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartialEscalation {
    pub reuse: Vec<String>,
    pub unresolved: Vec<String>,
    pub prompt: String,
}
/// Build a narrow model request only when locally executable operations are missing.
/// Callers pass this prompt to Qwen; AIR's existing operation results remain locked in.
pub fn partial_escalation(goal: &str, available: &[String]) -> Option<PartialEscalation> {
    let plan = decompose_goal(goal, available);
    if plan.missing.is_empty() {
        return None;
    }
    let reuse = plan
        .operations
        .into_iter()
        .filter(|op| available.iter().any(|a| a == op))
        .collect();
    let unresolved = plan.missing;
    let prompt=format!(
        "Resolve only these missing executable operation definitions: {}.\nOriginal goal: {}\nReturn bounded AIR operation IR definitions for the listed operations only. Do not rewrite the goal, regenerate existing operations, or emit a complete application.",
        unresolved.join(", "),goal
    );
    Some(PartialEscalation {
        reuse,
        unresolved,
        prompt,
    })
}
