# AIR executable control-flow IR

This layer adds a bounded interpreter for explicit executable operations. It is complementary to PR #62's checked integer expressions and keeps execution inside AIR's typed IR; it does not accept arbitrary source text.

## Current operation set

- Boolean predicates, comparisons and conditional branches
- Bounded `repeat` and list traversal, plus `map`, `filter`, `reduce` and `search`
- Mutable variables, list append and emitted events
- Named operation invocation from a capability registry
- State-machine transitions with event names, guards and assignments
- Integer coordinates, grid bounds and point/grid collision checks
- Capability acquisition from an explicit IR definition after every supplied example passes
- Goal decomposition into operation families and a partial-escalation plan containing only locally missing families

The interpreter caps execution at 100,000 steps, nested expressions/control flow at 32 levels, collection sizes at 4,096, repeated iterations at 4,096 and names at 64 bytes. Arithmetic is checked. Unknown operations fail explicitly. Capabilities are executable IR, never injected source.

## CLI

```sh
air-cli coding ir-run PROGRAM.json INPUTS.json [CAPABILITIES.json]
air-cli coding ir-decompose "Create a grid game with collision detection" available-operations.json
air-cli coding ir-resolve "Create a grid game with collision detection" available-operations.json 8080 Qwen2.5-Coder
```

`ir-run` takes a `Program`, a JSON object of typed inputs, and an optional `CapabilityRegistry`. Each input value uses the tagged value format, such as `{"kind":"int","value":5}`. The command executes only this bounded IR and prints its resulting variables, events, output and step count.

`ir-decompose` emits the locally reusable operation families, the missing family names and a prompt scoped to those missing operations. The hybrid-only \`ir-resolve\` command sends only that missing-operation prompt to the supplied local Qwen endpoint and returns its text as an unverified proposal. It refuses model IDs that do not contain \`qwen\`; it makes no request when all detected operation families are already available. It does not automatically install model output. Capability definitions must still be supplied as IR and validated against independent examples before execution. The decomposition remains a conservative cue-based router, not a general language understanding system. Acquired operations must pass independent examples through `CapabilityRegistry::acquire` before execution.

## Example program shape

```json
{
  "inputs": ["values"],
  "body": [
    {
      "step": "assign",
      "name": "doubled",
      "value": {
        "op": "map",
        "source": {"op": "variable", "name": "values"},
        "item": "n",
        "body": {
          "op": "binary",
          "operator": "mul",
          "left": {"op": "variable", "name": "n"},
          "right": {"op": "literal", "value": {"kind": "int", "value": 2}}
        }
      }
    },
    {
      "step": "if",
      "condition": {
        "op": "binary",
        "operator": "gt",
        "left": {
          "op": "reduce",
          "source": {"op": "variable", "name": "doubled"},
          "item": "n",
          "accumulator": "total",
          "initial": {"op": "literal", "value": {"kind": "int", "value": 0}},
          "body": {
            "op": "binary",
            "operator": "add",
            "left": {"op": "variable", "name": "total"},
            "right": {"op": "variable", "name": "n"}
          }
        },
        "right": {"op": "literal", "value": {"kind": "int", "value": 10}}
      },
      "then_steps": [{"step": "emit", "value": {"op": "literal", "value": {"kind": "text", "value": "large"}}}],
      "else_steps": [{"step": "emit", "value": {"op": "literal", "value": {"kind": "text", "value": "small"}}}]
    }
  ],
  "output": {"op": "variable", "name": "doubled"}
}
```

This is an executable representation and interpreter foundation. The phrase router is deliberately conservative: it maps a small cue vocabulary to operation families. It is not a general natural-language compiler, a source-code generator for complete applications, or a proof that a program meets its user's intent. Rust/Python source emission, AIRW persistence for this general IR, and integrated model-assisted acquisition remain follow-on work.
