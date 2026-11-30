# Executable capability composition, first bounded slice

AIR now has an experimental native coding route for a typed integer expression IR. It learns operations from independent train/validation examples using bounded enumerative synthesis, compiles to checked i64 stack instructions, stores the learned expression and evidence in AIRW, and substitutes compiled operations into novel compositions. Rust/Python source is emitted from instructions, not replayed. It is not a natural-language semantic engine or a general replacement for neural weights.

Example:
```sh
printf '%s\n' '{"train":[[2,3,7],[3,5,16],[4,7,29]],"validation":[[6,9,55],[11,13,144]]}' > samples.json
air coding learn-procedure product_plus_one samples.json learned.airw
air coding native learned.airw rust 'compose novel: a b product_plus_one 2 mul'
air coding native learned.airw python 'compose novel: a b product_plus_one 2 mul'
```
The resulting program computes twice the product-plus-one for new inputs with checked i64 intermediate arithmetic. No model calls are required. Inputs a and b, integer literals, add/sub/mul and named learned capabilities form a postfix grammar. Substitution is lazy; unused operands are not evaluated. Unknown capabilities abstain, malformed expressions fail, output remains an unverified proposal. Finite validation is not formal semantic proof; examples must be independently supplied by the operator. The initial CLI writes a new archive only; no automatic online mutation. Other task families and unrestricted English are not handled by this route. A complete Snake game still requires further semantic, control-flow, collection and state-machine synthesis work. Do not count this as a general coding benchmark pass.
