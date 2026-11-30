# AIR — Adaptive Intelligence Representation
## Master research and development roadmap v0.6 (Coding Assistant Deployment Focus)

## Current implementation baseline — 2026-11-28

The consolidated coding development branch `feat/neuro-symbolic-dual-gauntlet` contains all 13 integration PRs; source baseline `a23763c538d005283eb0997fe6d00274cd62007e`. No open PRs remained at consolidation. The final validated PR head was `fd235c58afcc1e9aa9841e03e5e2f3d6424b57cc`: [full CI](https://github.com/andreipath26/Air/actions/runs/46194958240), [pipeline smoke](https://github.com/andreipath26/Air/actions/runs/46194958194), [Linux candidates](https://github.com/andreipath26/Air/actions/runs/46194958198) and [branch CI](https://github.com/andreipath26/Air/actions/runs/46194954540) passed. Smoke: 292 workspace tests, zero failures; fuzzy routing 6/6; deterministic Mode A and mock Mode B each 12/12. This is not a real-model or hardware acceptance run. G01-Code, G02-Code and coding P22 remain open.

See [current implementation and deployment boundaries](docs/architecture/current-state.md).


Status: active engineering and research programme; no performance or general-intelligence claims. All targets remain hypotheses until verified by passing acceptance gates.

# v0.6 Scope Directive

The immediate deployment target is a CPU-first AIR coding system that demonstrates useful AIR-native coding capability with conventional LLM weights absent at runtime, on the mandatory Dell Latitude 7490 (i7-8650U, 4 cores/8 threads, 16 GB DDR4, NVMe, no dedicated GPU). Optional model-assisted operation is evaluated separately and cannot pass the AIR weight-replacement gate. General-intelligence research, historical architecture recovery, and non-coding phases are preserved in this roadmap but explicitly deferred until AIR coding capability reaches validated v1.0 deployment.

The v0.5 research programme, hypotheses, implementation phases, technology inventory, baselines, experiments, historical results, and failure clauses remain below as preserved Track B material. Where older text describes immediate or parallel work, this v0.6 directive supersedes it: only Track A is active until its deployment gates pass. Coding-scoped portions of older phases are active only through the v1.0 crosswalk below.

## Track A — Active Execution: AIR Coding Capability Weight Replacement (v1.0)

### Primary research question

Can AIR acquire, represent, compose, and execute useful software-engineering capabilities without loading conventional LLM weights at runtime, while approaching a pinned coding model's quality at substantially lower memory and energy cost?

The product objective is **AIR-native coding capability**, not a database or tool wrapper. A database may persist compiled artifacts, and compilers/tests may check outputs, but neither storage nor external tool calls count as AIR intelligence. Lookup-only and tool-only systems are controls, not successful weight replacement. The AIR-only benchmark must run with all conventional neural models absent.

A compiled AIR capability must encode reusable behavior that can be applied to held-out tasks and novel compositions, not merely replay copied source snippets or look up API signatures. Candidate representations include synthesized programs and code transformations, typed executable rules, grammars, predictive state machines, learned routing/decision structures, compact binary or vector-symbolic representations, and combinations selected by measured quality and lifecycle cost. These are research candidates, not assumed solutions.

### Active architecture

**Offline capability acquisition and compilation:** collect permitted coding demonstrations, task specifications, compiler feedback, tests, documentation, and optional teacher traces. Discover reusable behavior; reduce examples into candidate AIR-native procedures, programs, rules, and composable structures; validate candidates against compiler, linter, unit, hidden, and property-based tests; retain source, license, model/toolchain identity, hashes, confidence, and validation evidence. A frontier teacher may assist offline, but is optional and never counts as AIR runtime capability. Include teacher inference, human review, compilation compute, energy, and artifact maintenance in lifecycle break-even.

**AIR-native runtime:** a natural-language coding request and code context are interpreted by AIR's own learned/compiled representations; AIR selects or composes executable capabilities; it emits a patch or explicit abstention. The benchmark runs AIR with conventional LLM weights unloaded. Compiler and test feedback may be used as a common evaluation oracle; any runtime repair loop using those tools is reported separately from AIR's own synthesis capability and must be available under the same conditions to the model baseline.

**Optional hybrid product mode:** a conventional coding model such as Qwen2.5-Coder may handle tasks AIR explicitly cannot solve. This mode is useful operationally but is reported separately, with every model invocation and cold-load cost counted. Hybrid success does not establish weight replacement. If a learned neural residual is later proposed, its parameter count, storage, residency, invocation rate, and marginal quality contribution must be measured; the AIR-only gate remains the replacement test.

Tree-sitter, LSP servers, static analysis tools, compilers, and databases can be used as common development infrastructure, data sources, parsers, or test oracles. They are not the active research deliverable and their capabilities cannot be credited to AIR. A Tree-sitter/LSP lookup that returns a symbol is a tool result; an AIR-learned capability that generalizes and composes to generate a correct held-out patch is evidence toward weight replacement.

### External CPU-inference reference: `llm.asm`

The [AIR evidence index](docs/research/air-evidence-index.md#external-reference-alesha-prollmasm) records the `alesha-pro/llm.asm` bare-metal Qwen3-0.6B project, its author-reported hardware results, and its limits as a comparison. Study its packed kernels, memory layout, SIMD, threading, model loading, parity checks, and fair baseline method where relevant. It remains conventional-model inference because it loads Qwen weights; it is not evidence that AIR has replaced model weights. Server/virtualized throughput figures must not be projected onto the Dell Latitude 7490. Any reproduction belongs in a separate CPU-inference baseline experiment and cannot count toward the AIR-only coding gate.

### AIR-native learned representation hypothesis (recovered design; implementation status varies)

AIR's intended replacement for conventional dense model weights is a learned, compiled **symbolic-neural capability structure**, inspired by A.L.I.C.E./AIML Graphmaster. This is an architecture hypothesis, not a claim that the current `main` branch contains or validates the full system. AIR must learn and generalize behavior; SQLite, indexes, Tree-sitter, LSP, compilers, and test runners may support it but do not constitute AIR intelligence.

- **Graphmaster-style reduction:** map varied language onto typed concepts (language, operation, data structure, diagnostic, constraint); reduce a request compositionally into canonical subproblems; scope rules to language and live repository context. Replace string-only response leaves with parameterized AST/code transformations and structured bindings.
- **Branching rather than greedy matching:** retain top-K candidate reductions. Explore e-graphs/equality saturation or equivalent shared search structures so alternatives can be ranked and backtracked after compiler/test feedback. Compact integer priorities may reflect verified outcomes; scores are routing signals, not proof of correctness.
- **AIR weights:** the proposed `.airw` package is a versioned, content-addressed representation of concepts, reduction nodes/edges, language manifests, structured templates, optional HDC prototypes, and compact router parameters. The on-disk package is the model representation; a database can store or index it but is not the model.
- **HDC/VSA candidate:** encode prompt, diagnostics, and AST features into packed binary hypervectors (the prototype used 10,000 logical bits in `[u64; 157]`), with deterministic item memory, XOR binding, permutation, majority bundling, and Hamming similarity. Test whether this improves paraphrase and structural generalization over lexical/Graphmaster routing.
- **Ternary/event-driven router candidate:** compact `{-1,0,+1}` parameters and integer/spiking inference can score candidate reductions without floating-point matrix multiplication. Learn/update only from verified feedback; compare discrete updates against fixed routing and other small representations. The prototype report described 60,024 packed parameters; this is not evidence that ternary routing generalizes.
- **Learning and composition:** an offline teacher may organize examples and propose concepts/rules; anti-unification or library learning can generalize multiple verified examples into reusable procedures. At runtime AIR selects, composes, verifies, and updates versioned representations from outcomes. Candidate outputs must be tested before staging; preserve provenance, license, hashes, confidence, validation traces, rollback, and rejected candidates.
- **Polyglot design:** keep the reduction/search/runtime core language-agnostic; provide swappable language packages for grammars, AST patterns, diagnostics, templates, and compiler/test oracles. Rust is the first reported gauntlet only, not the product's language scope.
- **SLM roles (optional, lazy-loaded):** (1) offline teacher/organizer proposes taxonomy, reductions, examples, and templates; (2) online translator turns unclear requests into a canonical spec for AIR to process; (3) tie-breaker ranks top candidates or proposes a novel patch after AIR abstains. Verify every proposal, unload the model after cold-path use, and distill only verified, generalized behavior. Report AIR-only, AIR+SLM, and conventional-model baselines separately. Gemma 4 E2B was selected in the conversation for an integration trial, but no live Gemma coding-gauntlet result was reported.
- **Research alternatives to compare:** Graphmaster/rewrite systems, HDC/VSA, ternary or Tsetlin-style discrete learning, e-graphs/equality saturation, Datalog/code-as-data, anti-unification/library learning, and syntax-guided or counterexample-guided synthesis. Keep each as a candidate mechanism with a baseline, held-out test, resource measure, and failure criterion; do not assume any one is the answer.

AIR must not become a static snippet/API database or a compiler/tool wrapper. Evidence of AIR capability requires learned/compiled representations to handle held-out paraphrases, varied identifiers, unseen combinations, and behavior tests—not merely return a stored symbol or call an external tool. Compiler/test oracles must be made equally available to comparison systems and separately account for the work they perform.

### Active execution lanes

| Lane | Active v1.0 priorities | Exit evidence |
|---|---|---|
| W1 Curation and evidence | Preserve raw demonstrations and teacher traces; separate candidate, verified, rejected, and abstained outcomes; record provenance, licensing, contamination, and test evidence | Reproducible acquisition; zero unverified behavior admitted as validated AIR capability |
| W2 Capability acquisition and compilation | Discover reusable coding behavior from examples and feedback; synthesize generalizable procedures/programs; test behavioral extraction against synthesis and direct lookup controls | Held-out task-family and novel-composition results; complete teacher, compute, human-review, and energy costs |
| W4 AIR representation compiler | Compare executable programs, typed transformations, rules, grammars, predictive states, symbolic/binary/vector representations, and optional compact learned components | Versioned artifacts that execute independently of teacher/model weights and generalize beyond stored examples |
| W5 AIR-native execution | Build capability selection, composition, bounded execution, patch generation, confidence/abstention, memory budgets, and rollback in air-core/air-cli | AIR-only task completion with no conventional model process or hidden tool-provided answer |
| W6 Validation and economics | Independently authored coding benchmark; memorization/leakage checks; held-out repositories and task families; whole-system memory, energy, latency, and lifecycle break-even | Reproducible Dell evidence showing AIR-only capability and quality-adjusted resource comparison |

**W3 structural AMT remains deferred to Track B** except for a specific experiment approved as necessary to explain or improve a coding capability result. Such an experiment cannot displace the AIR-only benchmark.

### Active acceptance gates

**G01-Code — Coding capability transfer:** Freeze at least 240 independently authored cases: at least 50 tasks in each of four substantive categories—small function/program generation from a specification; compiler-error diagnosis and repair; behavior-preserving refactoring or migration; and algorithm/procedure composition—plus at least 40 unsupported or out-of-scope cases (minimum total 240). Standard-library/API lookup may support tasks but cannot dominate the benchmark or count as a solved coding task by itself. Grade with hidden unit/property/regression tests and compiler/linter checks; use human review for behavior and maintainability that tests cannot establish. Include held-out repositories, paraphrases, and task compositions absent from acquisition data.

Compare (1) a pinned CPU-only quantized coding model, (2) AIR-only with every conventional model unloaded, (3) a lookup/tool-only control, and (4) an optional reference/tool-fed ceiling reported separately. Give the model baseline and AIR equivalent access to the same compiler/test feedback. Proposed AIR-only thresholds: at least 90% absolute task pass rate; at least 95% of the pinned model baseline's pass rate; at least 80% in every in-scope category; at least 95% correct abstention on unsupported cases; at least 2x correct-task throughput; and at least 50% reductions in whole-system peak RAM and energy per correct task on the mandatory Dell. Also report AIR-only coverage, exact-lookup share, generated/composed capability share, held-out composition success, confidence intervals, raw failures, test-strength limitations, acquisition/compilation costs, and break-even. These are hypotheses, not results.

**G02-Code — Conventional weight replacement:** The decisive run must execute AIR-only with Qwen and all other conventional LLM/SLM weights absent. Compare against the same pinned CPU quantized model on identical tasks and hardware. AIR-only must meet G01-Code quality thresholds and reduce whole-system peak RAM and energy per correct task by at least 50% before claiming replacement of the tested capability. Separately evaluate AIR-first hybrid with optional on-demand model fallback; expose every fallback, cold load, and resource cost. Hybrid results may support a cost-saving selective-routing claim, never an AIR weight-replacement claim by themselves. Create a coding-specific protocol and machine-readable gate before scoring. Preserve the existing factual G02 protocol and evidence unchanged.

### Coding comparison models and controls

The proposed primary conventional baseline is Qwen2.5-Coder-7B-Instruct, Q4_K_M GGUF, CPU-only through llama.cpp. Add Qwen2.5-Coder-3B-Instruct, Q4_K_M GGUF, as a smaller-model control. Before freezing a benchmark, pin exact model revision, GGUF SHA-256, llama.cpp commit/build flags, prompt template, context/generation settings, thread count, and warm/cold protocol. Give model and AIR the same task inputs, repository snapshot, and compiler/test oracle. Do not retune after seeing held-out results. Record VRAM as not applicable on the no-dGPU target. A later baseline change requires a documented pre-benchmark review and retention of old results.

### Active implementation phases (v1.0 scope)

| AIR phase/work packages | v1.0 capability-replacement scope |
|---|---|
| P02 | One-command Dell measurement of task pass rate, AIR-only coverage, peak RAM, resident working set, CPU cycles, latency, energy, and lifecycle break-even |
| P03 and P05 | Portable AIR executable-capability format, versioned manifests, content hashes, dependency declarations, integrity checks, and rollback; SQLite may serve as a persistence backend but is not the intelligence representation |
| P04, P09, P23 behavioural subset | Acquire coding behavior from permitted examples and optional teacher traces; independently validate and compile generalized AIR-native capabilities, not a static snippet/API database |
| P06 and P07 | AIR-native request/task interpretation, capability selection, composition, confidence, and explicit abstention; deterministic or learned routing must itself be evaluated as part of AIR capability |
| P08 and P16 code-capability subset | Learn/compile code-task interpretation and patch realization; parsers/LSP may supply common syntax/context facts but do not satisfy the capability gate |
| P12 | Prioritize coding-focused program synthesis, procedure discovery, anti-unification, and compiler-guided search as the core capability-learning path |
| P13 and P14 | Test weightless and symbolic/vector/predictive representations and bounded compositional reasoning on coding tasks; keep negative results |
| P18 | CPU-native AIR execution for compiled capabilities; optional conventional neural backend is excluded from AIR-only scoring |
| P20 | Sandboxed evaluation, resource limits, artifact integrity, provenance, explicit approval/revocation, audit, and rollback |
| P21 and P22 | Held-out scientific validation and local coding-assistant deployment only after G01-Code and G02-Code pass |

No v1.0 deployment or weight-replacement claim until the AIR-only gates pass and P22's coding-scoped criteria are met. IDs remain unchanged; broader phase work is deferred.


### Native coding intelligence engineering backlog (expanded Track A)

Added 2026-11-28 following the real Dell Snake experiment. This is a comprehensive requirements ledger supplementing the existing v1.0 scope. IDs below are local to this backlog (e.g. `P01` here is synthesis requirement, not historical Phase 01; `H01` here is dependency requirement, not historical hypothesis; `W01` here is representation requirement, not work lane). No existing gate or phase is renumbered. All requirements require evidence; presence in a backlog is not proof of implementation. The priority is independent native coding intelligence; further LLM integrations, GitHub tooling and cosmetic or conventional inference improvements are secondary unless directly necessary for it.

#### 1. Fundamental architectural problems

Priority: A11 High; all other A requirements Critical. Do not store a program when its underlying computational behavior can be learned; do not regenerate code token by token when it can be synthesized from executable representations.

| ID | Requirement |
|---|---|
| A01 | Whole-task delegation to Qwen → native-first decomposition and synthesis |
| A02 | AIRW largely stores rules, artifacts and examples → executable compositional intelligence |
| A03 | Keyword matching substitutes for understanding → trainable semantic interpretation |
| A04 | Isolated capabilities → unified intelligence execution |
| A05 | Exact retrieval mistaken for intelligence → separate retrieval, reasoning and synthesis |
| A06 | No general capability composition → hierarchical computational composition |
| A07 | Narrow experimental learning → generalized acquisition |
| A08 | Incomplete software behavior representation → typed executable program representations |
| A09 | Insufficient independent validation → compiler, behavioral and semantic verification |
| A10 | No demonstrated generalization → held-out coding benchmarks |
| A11 | Whole-task neural fallback → optional escalation of individual unresolved operations |
| A12 | External model speed dependence → native non-autoregressive execution |

#### 2. Alternative intelligence representation — AIRW 2.0

Investigate executable structures, compact learned parameters and compositional relationships; numerical weights are not prohibited, but expensive dense generative inference is not required on the native path.

| ID | Requirement |
|---|---|
| W01 | Typed computational intermediate representation (IR) — language-independent operations |
| W02 | Compact operation encoding — reduce memory |
| W03 | Executable instruction graphs — relationships between operations |
| W04 | Parameterized capabilities — generalize across inputs |
| W05 | Hierarchical capability composition — build complex operations from simple ones |
| W06 | Typed input/output contracts — prevent incompatible compositions |
| W07 | Preconditions and postconditions — operation validity |
| W08 | State-transition representation — changing behavior |
| W09 | Control-flow graphs — branches and loops |
| W10 | Dataflow graphs — computation dependencies |
| W11 | Semantic relationships — concepts and computational behavior |
| W12 | Learned activation parameters — select relevant capabilities |
| W13 | Capability dependency graphs — supporting intelligence |
| W14 | Shared subexpression representation — avoid duplication |
| W15 | Bytecode compilation — execute intelligence directly |
| W16 | Memory-mapped executable sections — selective loading |
| W17 | Capability versioning — incremental learning |
| W18 | Evidence-bound capability metadata — validation provenance |
| W19 | Capability compression and consolidation — growth control |
| W20 | Cross-language representations — learn once, lower to many languages |
| W21 | Representation optimizer — cheapest suitable representation |
| W22 | Portable architecture-independent encoding — hardware portability |

#### 3. Native semantic understanding

Equivalent paraphrases must activate equivalent concepts: ‘Calculate the sum of the positive values’, ‘Add together every number greater than zero’, and ‘Ignore negative numbers and zero, then total the remainder’. Compare sparse semantic networks, HDC, VSA, weightless classifiers, compact discriminative neural networks, symbolic grammars and learned semantic parsers on accuracy, memory and cost.

| ID | Requirement |
|---|---|
| S01 | Native tokenizer and lexical analysis |
| S02 | Morphological understanding |
| S03 | Syntactic parsing |
| S04 | Semantic role extraction |
| S05 | Programming concept vocabulary |
| S06 | Trainable semantic encoder |
| S07 | Synonym and paraphrase recognition |
| S08 | Intent classification |
| S09 | Multi-intent request recognition |
| S10 | Entity and variable extraction |
| S11 | Numerical constraint extraction |
| S12 | Negation and exclusion understanding |
| S13 | Requirement prioritization |
| S14 | Explicit versus implicit requirement separation |
| S15 | Ambiguity detection |
| S16 | Reference resolution across conversation turns |
| S17 | Context-dependent interpretation |
| S18 | Natural-language-to-typed-IR translation |
| S19 | Confidence calibration |
| S20 | Unknown concept detection |
| S21 | Multilingual request interpretation |
| S22 | Semantic generalization to unfamiliar phrasing |
| S23 | Incremental semantic learning |
| S24 | Requirement coverage tracking |

#### 4. Computational primitives and executable concepts

Handwritten primitives are starting points, not proof of learning. Demonstrate acquisition and generalization beyond explicitly programmed capabilities.

| ID | Requirement |
|---|---|
| C01 | Arithmetic — addition, subtraction, multiplication, division, modulo |
| C02 | Numerical functions — rounding, logarithms, powers, interpolation |
| C03 | Boolean logic — AND, OR, NOT, XOR, implication |
| C04 | Comparisons — equality, ordering, range checks |
| C05 | Variables — declaration, assignment, scope, mutation |
| C06 | Conditional execution — if, else, match, switch |
| C07 | Iteration — for, while, iterators |
| C08 | Functions — parameters, returns, invocation |
| C09 | Recursion — base cases, recursive calls |
| C10 | Collections — arrays, lists, sets, maps, tuples |
| C11 | Collection transformations — map, filter, reduce, partition |
| C12 | Searching — linear, binary, indexed |
| C13 | Sorting — comparison-based and specialized |
| C14 | Strings — splitting, joining, matching, parsing |
| C15 | Data structures — stacks, queues, trees, graphs, heaps |
| C16 | Spatial operations — coordinates, vectors, distances, grids |
| C17 | Geometry — intersection, containment, collision |
| C18 | State machines — states, transitions, guards |
| C19 | Events — handlers, dispatch, subscriptions |
| C20 | Time — timers, scheduling, intervals |
| C21 | Randomness — sampling, shuffling, constrained selection |
| C22 | Error handling — exceptions, results, recovery |
| C23 | Filesystem — reading, writing, traversal |
| C24 | Serialization — JSON, XML, binary formats |
| C25 | Networking — protocol abstractions and bounded communication |
| C26 | Database operations — queries, transactions, indexing |
| C27 | Concurrency — threads, synchronization, asynchronous tasks |
| C28 | Resource management — allocation, ownership, cleanup |
| C29 | Graphics — shapes, rendering, coordinate transformations |
| C30 | UI components — layouts, controls, event binding |
| C31 | Input handling — keyboard, mouse, touch |
| C32 | Optimization algorithms — search, constraint solving, scheduling |
| C33 | Object-oriented structures — classes, interfaces, encapsulation |
| C34 | Functional programming — closures, higher-order functions, immutable transformations |
| C35 | Systems programming — memory, buffers, process abstractions |
| C36 | Testing — assertions, fixtures, property checks |
| C37 | Security primitives — input validation, authorization, safe resource boundaries |

#### 5. Native reasoning and planning engine

Integrate existing experimental planning and reasoning modules into a single executable pipeline rather than leave isolated prototypes.

| ID | Requirement |
|---|---|
| R01 | Goal representation |
| R02 | Hierarchical task decomposition |
| R03 | Subgoal identification |
| R04 | Dependency resolution |
| R05 | Forward reasoning |
| R06 | Backward reasoning |
| R07 | Deductive reasoning |
| R08 | Inductive reasoning |
| R09 | Abductive reasoning |
| R10 | Constraint propagation |
| R11 | Constraint satisfaction |
| R12 | Symbolic search |
| R13 | Candidate ranking |
| R14 | Alternative algorithm selection |
| R15 | Planning under resource constraints |
| R16 | Backtracking |
| R17 | Contradiction detection |
| R18 | Causal reasoning about program behavior |
| R19 | Counterexample-guided refinement |
| R20 | Complexity estimation |
| R21 | Algorithmic cost estimation |
| R22 | Plan optimization |
| R23 | Cross-domain capability composition |
| R24 | Reasoning trace generation |
| R25 | Bounded self-correction |
| R26 | Uncertainty-aware abstention |
| R27 | Incremental replanning |
| R28 | Independent subproblem execution |

#### 6. Native program synthesis engine

Typed holes retain solved portions and constrain missing subproblems; strict native mode searches or abstains, never silently delegates the whole task.

| ID | Requirement |
|---|---|
| P01 | Semantic requirements to program specification |
| P02 | Specification to typed program IR |
| P03 | Abstract syntax tree construction |
| P04 | Type inference |
| P05 | Variable binding |
| P06 | Scope analysis |
| P07 | Function synthesis |
| P08 | Control-flow synthesis |
| P09 | Loop synthesis |
| P10 | Recursive program synthesis |
| P11 | Collection algorithm synthesis |
| P12 | Class and module construction |
| P13 | State-machine synthesis |
| P14 | Event-driven program synthesis |
| P15 | API contract synthesis |
| P16 | Error-handling synthesis |
| P17 | Resource lifecycle synthesis |
| P18 | Multi-function program construction |
| P19 | Multi-file application construction |
| P20 | Dependency selection |
| P21 | Library integration |
| P22 | Typed-hole filling |
| P23 | Programming by example |
| P24 | Programming by specification |
| P25 | Counterexample-guided inductive synthesis (CEGIS) |
| P26 | Sketch-based synthesis |
| P27 | Equality saturation and equivalent expression optimization |
| P28 | Partial evaluation |
| P29 | Dead-code elimination |
| P30 | Automatic refactoring |
| P31 | Code formatting and idiomatic realization |
| P32 | Target-language lowering |
| P33 | Source maps between IR and generated code |
| P34 | Incremental regeneration of individual functions |
| P35 | Synthesis search-space pruning |
| P36 | Learned search guidance |

#### 7. Autonomous learning and capability acquisition

Cycle: Observe (examples/specifications/traces) → Discover behavior → Abstract task-specific details → Compile executable IR → Verify independently → Consolidate into AIRW → Generalize on unseen tasks → repeat. Learn classes of problems, not training-example replay.

| ID | Requirement |
|---|---|
| L01 | Automated training curriculum |
| L02 | Learning from input/output demonstrations |
| L03 | Learning from formal specifications |
| L04 | Learning from source code |
| L05 | Learning from execution traces |
| L06 | Learning from compiler diagnostics |
| L07 | Learning from failed attempts |
| L08 | Learning from counterexamples |
| L09 | Learning from documentation |
| L10 | Learning from verified LLM-generated examples |
| L11 | Source code to executable IR transcompilation |
| L12 | Algorithm extraction |
| L13 | Abstraction discovery |
| L14 | Parameterization of discovered algorithms |
| L15 | Reusable subprogram discovery |
| L16 | Hierarchical skill induction |
| L17 | Automatic capability naming and typing |
| L18 | Capability dependency learning |
| L19 | Semantic association learning |
| L20 | Trainable capability activation |
| L21 | Reinforcement from verified execution outcomes |
| L22 | Learning through self-generated exercises |
| L23 | Active learning through uncertain cases |
| L24 | Transfer learning between programming languages |
| L25 | Transfer learning between task domains |
| L26 | Continual learning |
| L27 | Protection against catastrophic forgetting |
| L28 | Duplicate capability detection |
| L29 | Conflicting capability resolution |
| L30 | Capability consolidation |
| L31 | Automatic improvement of existing capabilities |
| L32 | Independent training and validation datasets |
| L33 | Training-data provenance |
| L34 | Learning rollback |
| L35 | Autonomous curriculum advancement |
| L36 | Incremental AIRW compilation |

#### 8. AIR Model Transcompiler (AMT)

Compare behavioral distillation, program induction and neural representation distillation. Direct conversion of arbitrary LLM weights to equivalent symbolic intelligence is unsolved. Coding-scoped behavioral transfer is active; structural/mechanistic AMT remains subject to existing W3 deferral and explicit approval.

| ID | Requirement |
|---|---|
| AM01 | Teacher model abstraction |
| AM02 | Automated capability probing |
| AM03 | Teacher-generated behavioral demonstrations |
| AM04 | Algorithm extraction from teacher solutions |
| AM05 | AST normalization |
| AM06 | Semantic equivalence checking |
| AM07 | Common computation discovery |
| AM08 | Repeated pattern abstraction |
| AM09 | Compilation into AIR executable IR |
| AM10 | Sparse classifier distillation |
| AM11 | HDC/VSA representation distillation |
| AM12 | Ternary parameter learning |
| AM13 | Capability-specific lightweight neural modules |
| AM14 | Selective activation compilation |
| AM15 | Cross-teacher comparison |
| AM16 | Hallucination and incorrect-example rejection |
| AM17 | Independent behavioral equivalence testing |
| AM18 | Knowledge-transfer coverage measurement |
| AM19 | Capability compression measurement |
| AM20 | Teacher removal and independent execution testing |

#### 9. Trainable alternative to conventional neural inference

Choose representation by measured quality-adjusted cost. Small learned discriminative modules may be compatible with native operation provided no conventional generative LLM is required; report parameter and resource costs.

| ID | Requirement |
|---|---|
| N01 | Sparse learned feature representations |
| N02 | Trainable concept embeddings |
| N03 | Hyperdimensional concept encoding |
| N04 | Vector binding and unbinding |
| N05 | Compositional semantic representations |
| N06 | Weightless associative networks |
| N07 | Ternary classifier experiments |
| N08 | Sparse associative memory |
| N09 | Trainable capability selection |
| N10 | Learned program-search heuristics |
| N11 | Learned planning heuristics |
| N12 | Hierarchical activation networks |
| N13 | Localized activation and computation |
| N14 | Confidence estimation |
| N15 | Out-of-distribution detection |
| N16 | Compact domain-specific neural representations |
| N17 | Selective inference over relevant modules |
| N18 | Incremental parameter updates |
| N19 | CPU SIMD-accelerated kernels |
| N20 | Quality-adjusted comparison of representation types |

#### 10. Programming language architecture

Language-independent IR → language-specific lowering and verification. Targets: Python (scripts, apps, automation, data), JavaScript (browser/server), TypeScript (typed web), Rust (systems), C (low-level), C++ (high performance), Java (JVM/enterprise), C# (.NET), Go (network/concurrency), Kotlin (Android/JVM), Swift (native apps), PHP (backend), Bash (automation), SQL (relational queries), HTML/CSS (UI/layout). Parser or compiler support alone is not native intelligence.

| ID | Requirement |
|---|---|
| PL01 | Complete language-specific AST handling |
| PL02 | Semantic analysis |
| PL03 | Type-system modeling |
| PL04 | Standard library knowledge |
| PL05 | Language-specific idiom generation |
| PL06 | IR-to-source lowering |
| PL07 | Source-to-IR conversion |
| PL08 | Compiler integration |
| PL09 | Interpreter integration |
| PL10 | Diagnostic interpretation |
| PL11 | Automated repair |
| PL12 | Test generation and execution |
| PL13 | Cross-language translation |
| PL14 | Language-specific resource safety |
| PL15 | Language-specific performance optimization |

#### 11. Repository-level intelligence

Reuse existing indexing and diagnostics modules; demonstrate independently synthesized repository-aware changes.

| ID | Requirement |
|---|---|
| RE01 | Repository indexing |
| RE02 | AST-based code indexing |
| RE03 | Symbol resolution |
| RE04 | Dependency graph construction |
| RE05 | Function call graphs |
| RE06 | Dataflow analysis |
| RE07 | Control-flow analysis |
| RE08 | Type relationship graphs |
| RE09 | Project architecture inference |
| RE10 | Build-system understanding |
| RE11 | Configuration interpretation |
| RE12 | API discovery |
| RE13 | Documentation understanding |
| RE14 | Change-impact analysis |
| RE15 | Bug localization |
| RE16 | Relevant code selection |
| RE17 | Multi-file change planning |
| RE18 | Incremental index updates |
| RE19 | Context compression |
| RE20 | Native patch synthesis |
| RE21 | Cross-file refactoring |
| RE22 | Test dependency discovery |
| RE23 | Regression detection |
| RE24 | Dependency compatibility analysis |
| RE25 | Build failure diagnosis |
| RE26 | Native GitHub operation planning |
| RE27 | CI failure analysis |
| RE28 | Architecture-aware code modification |

#### 12. Compiler, verifier and adversarial critic

Integrate existing sandbox, critic, static invariants and compiler modules. Self-generated tests alone do not prove correctness; independent oracles and evidence binding are required.

| ID | Requirement |
|---|---|
| V01 | Syntax validation |
| V02 | Type checking |
| V03 | Automatic compilation |
| V04 | Sandboxed execution |
| V05 | Unit-test generation |
| V06 | Independent behavioral test execution |
| V07 | Property-based testing |
| V08 | Boundary-value testing |
| V09 | Adversarial test generation |
| V10 | Fuzz testing |
| V11 | Metamorphic testing |
| V12 | Differential testing |
| V13 | Static analysis |
| V14 | Semantic invariant checking |
| V15 | Memory-safety analysis |
| V16 | Arithmetic overflow checking |
| V17 | Deadlock detection |
| V18 | Resource leak detection |
| V19 | Infinite-loop detection |
| V20 | Security vulnerability analysis |
| V21 | Performance regression testing |
| V22 | Requirement-to-test traceability |
| V23 | Mutation testing |
| V24 | Counterexample generation |
| V25 | Verification evidence binding |
| V26 | Formal verification for supported domains |
| V27 | Test harness isolation |
| V28 | Candidate promotion gates |
| V29 | False-verification prevention |
| V30 | Persistent verification records |

#### 13. Native automatic repair

Snake failures (pause/resume, timer duplication, full-board food placement) illustrate why reusable repair transformations are necessary.

| ID | Requirement |
|---|---|
| F01 | Compiler diagnostic classification |
| F02 | Diagnostic-to-IR mapping |
| F03 | Root-cause analysis |
| F04 | Syntax repair |
| F05 | Type repair |
| F06 | Logic repair |
| F07 | State-transition repair |
| F08 | Event-loop repair |
| F09 | Boundary-condition repair |
| F10 | Concurrency repair |
| F11 | Resource lifecycle repair |
| F12 | Missing requirement detection |
| F13 | Constraint-guided patch synthesis |
| F14 | Counterexample-driven repair |
| F15 | Minimal patch selection |
| F16 | Patch re-verification |
| F17 | Bounded repair iteration |
| F18 | Failed-repair rollback |
| F19 | Learning reusable repair transformations |
| F20 | Repair without conventional LLM invocation |

#### 14. Native runtime and resource efficiency

Measure whole-system memory and energy, including any external model process; client-only RSS is insufficient.

| ID | Requirement |
|---|---|
| RT01 | Unified native intelligence runtime |
| RT02 | Instruction execution engine |
| RT03 | Native bytecode interpreter |
| RT04 | Optional JIT compilation |
| RT05 | Ahead-of-time capability compilation |
| RT06 | CPU SIMD optimization |
| RT07 | Parallel independent subproblem execution |
| RT08 | Demand-driven capability loading |
| RT09 | Selective memory mapping |
| RT10 | Working-memory budget management |
| RT11 | Capability eviction |
| RT12 | Hot capability cache |
| RT13 | Incremental computation |
| RT14 | Shared computation elimination |
| RT15 | Sparse activation |
| RT16 | Adaptive computation budgets |
| RT17 | Search termination guarantees |
| RT18 | Energy-aware execution |
| RT19 | Thermal-aware execution |
| RT20 | Optional hardware acceleration |
| RT21 | Persistent compiled capability cache |
| RT22 | Runtime telemetry |
| RT23 | Adaptive representation selection |
| RT24 | CPU-only execution without a model server |

#### 15. Remove mandatory LLM dependency

Mode A: strict native understanding, planning, synthesis, verification and repair; zero LLM calls. Mode B: optional assistance on narrowly defined unresolved subproblems. Mode C: offline teacher/specification/example learning; teacher removed at runtime. Mode D: conventional LLM baseline, never credited as native intelligence.

| ID | Requirement |
|---|---|
| H01 | Strict zero-LLM native mode |
| H02 | Build and execute without model dependencies |
| H03 | Identify unresolved computational subproblems |
| H04 | Estimate independent capability coverage |
| H05 | Optional subproblem-level escalation |
| H06 | Typed interfaces for external assistance |
| H07 | Independently verify external contributions |
| H08 | Convert verified discoveries into reusable capabilities |
| H09 | Track exact model invocation counts |
| H10 | Track neural-generated versus natively synthesized code |
| H11 | Prevent hidden model fallback |
| H12 | Measure reduction in teacher dependence over successive learning cycles |

#### 16. Unified intelligence architecture

Pipeline: request → native semantic engine → reasoning/planning → AIRW activation → intelligence compiler → language realization → independent verification → native repair/revalidation → final result and evidence. Verified capability learning feeds activation. No conventional LLM required on native path.

| ID | Requirement |
|---|---|
| I01 | Shared typed intelligence interface |
| I02 | Unified capability registry |
| I03 | Unified execution orchestrator |
| I04 | Shared working memory |
| I05 | Task lifecycle management |
| I06 | Cross-component evidence tracking |
| I07 | Failure propagation |
| I08 | Cancellation |
| I09 | Checkpointing |
| I10 | Persistent learning state |
| I11 | Deterministic execution mode |
| I12 | Stable CLI and API |

#### 17. Benchmarks and scientific validation

Candidate external evaluations: HumanEval, MBPP, EvalPlus, MultiPL-E and appropriate SWE-bench subsets; supplement independent contamination-controlled tasks, do not replace frozen gates.

| ID | Requirement |
|---|---|
| B01 | Unseen arithmetic compositions |
| B02 | Unseen collection operations |
| B03 | Natural-language paraphrase interpretation |
| B04 | Algorithm synthesis |
| B05 | Data structure implementation |
| B06 | Control-flow synthesis |
| B07 | State-machine synthesis |
| B08 | Interactive application generation |
| B09 | Complete game generation |
| B10 | Multi-file application generation |
| B11 | Bug repair |
| B12 | Compiler-error correction |
| B13 | Repository-level issue resolution |
| B14 | Cross-language synthesis |
| B15 | Learning efficiency |
| B16 | Transfer learning |
| B17 | Compositional generalization |
| B18 | Resistance to memorization |
| B19 | Teacher-free execution |
| B20 | Out-of-distribution abstention |
| B21 | Cold-start latency |
| B22 | Warm execution latency |
| B23 | Whole-system peak memory |
| B24 | Energy per correct task |
| B25 | Intelligence representation size |
| B26 | Scalability as learned capabilities increase |
| B27 | Comparison with conventional LLMs |
| B28 | Comparison with deterministic symbolic systems |
| B29 | Component ablation studies |
| B30 | Reproducibility and independent evaluation |

#### 17a. Proposed additional acceptance targets

| Metric | Target |
|---|---|
| Native model calls | 0 |
| Native model server requirement | None |
| Correctness | Approach or exceed Qwen 7B on the defined benchmark; existing G01-Code thresholds remain binding |
| Whole-system RAM reduction | At least 50% |
| Energy per correct task reduction | At least 50% |
| Simple function synthesis | Under 1 second where supported |
| Algorithm synthesis | Under 5 seconds where supported |
| Complete Snake synthesis | Under 10 seconds including verification where practical |
| Held-out generalization | Mandatory |
| Exact answer replay credited as synthesis | Never |

These are proposed engineering objectives, not measured results; the existing minimum 240 independently authored cases, category thresholds, abstention, throughput, lifecycle and P22 gates remain unchanged. Mandatory hardware: Dell Latitude 7490, i7-8650U, 16 GB RAM, no dedicated GPU.

#### 18. Technologies to evaluate

| Technology | Candidate role |
|---|---|
| Tree-sitter | Incremental source parsing |
| LLVM / MLIR | Typed IR and optimization |
| Cranelift | Lightweight native compilation |
| Z3 | Constraint solving and program verification |
| cvc5 | SMT and syntax-guided synthesis |
| egg / egglog | Equality saturation and program optimization |
| Soufflé Datalog | Relational reasoning and inference |
| DreamCoder | Learned program libraries research reference |
| Rosette | Solver-aided programming research |
| CEGIS | Counterexample-guided program synthesis |
| HDC / VSA | Compact compositional semantic representations |
| WiSARD | Weightless learning experiments |
| WebAssembly | Portable executable capability representation |
| Hypothesis | Property-based Python testing |
| Proptest | Property-based Rust testing |

Evaluate comparatively before adding dependencies; preserve CPU-first and lightweight operation.

#### 19. Snake benchmark milestone

Original request: Create a complete playable Snake game using Python Tkinter. Include keyboard controls, random food, snake growth, score, collision detection, pause, restart and a dark interface. Return complete executable source code only.

Native composition must produce spatial state (grid, coordinates, body, food placement), logic (movement, collision, growth, scoring), interaction (keyboard, rendering, timer, pause/restart), composed executable game IR and Python source with independent tests. Test unseen grid sizes, obstacles, multiplayer movement, alternative scoring and rendering libraries. A hardcoded Snake generator fails intelligence acceptance. Include pause/resume, timer lifecycle, board saturation, legal movement, score visibility and behavioral regression tests.

Operator-reported real hybrid measurement, 2026-11-28: Qwen2.5-Coder-7B-Instruct Q4_K_M through OpenSet Vulkan, 8 offloaded layers configured, 4096 context, 3072 generation cap, 92 prompt tokens, 943 output tokens, 7.691694 s prompt, 264.024384 s generation, 271.720 s request, 3.567852 tokens/s, 60 of 142 drafted tokens accepted, one model call, unverified proposal. Review found pause/resume broken, restart timer duplication, full-board food loop risk, partial self-collision correctness and absent live score. No independently executed behavioral suite, whole-system RAM or energy measurement; not a CPU-only baseline. The proposed 10-second native target implies ~27x latency reduction only if equivalent or better behavioral correctness is achieved; not an achieved speedup.

#### 20. Consolidated execution order

| Phase (local to backlog) | Work package | Exit condition |
|---|---|---|
| 1 | Unified executable IR | Typed arithmetic, collections, control flow and functions |
| 2 | State and spatial intelligence | Executable state machines, events, timers and geometry |
| 3 | Native semantics | Natural language translated to typed specifications |
| 4 | Native reasoning | Hierarchical decomposition and constrained planning |
| 5 | Intelligence compiler | Novel multi-function programs synthesized from IR |
| 6 | Independent verification | Compilation, sandbox execution and behavioral tests integrated |
| 7 | Automatic repair | Independent identification and repair of supported defects |
| 8 | Learning engine | New reusable capabilities acquired from demonstrations |
| 9 | Model transcompiler | Teacher capabilities transferred into executable representations |
| 10 | Trainable activation | Learned semantic and capability selection |
| 11 | Application synthesis | Complete interactive programs generated natively |
| 12 | Repository intelligence | Existing multi-file software understood and modified |
| 13 | Language expansion | Native synthesis across all 15 targets |
| 14 | Runtime optimization | RAM, latency and energy targets evaluated |
| 15 | Final acceptance | Independent coding benchmarks without an LLM |

Overlap independent workstreams where dependencies permit, use isolated branches and explicit acceptance gates. Prioritize five systems: AIR Semantic Engine (understanding), AIR Reasoning Engine (decomposition/planning), AIR Intelligence Compiler (native executable synthesis), AIR Learning Engine (acquisition/abstraction/generalization/consolidation), AIR Verification Engine (independent testing, repair, promotion). Primary metric: correctly solved programming tasks per unit time, RAM and joule, with zero conventional LLM calls.

#### 21. Implementation assessment at roadmap authoring

| Component | State |
|---|---|
| AIR executable runtime, AIRW storage, memory mapping | Operational in laptop smoke tests |
| OpenSet and Qwen integration | Tested on laptop; not native intelligence |
| Arithmetic expression induction | Experimental |
| Executable capability learning and arithmetic composition | PR #62, open at authoring |
| Collection composition and conditional traversal | PR #63, open at authoring, stacked on #62 |
| Natural-language understanding | Incomplete |
| Unified intelligence compiler | Incomplete |
| General-purpose program synthesis | Incomplete |
| State-machine application synthesis | Incomplete |
| Automatic verification pipeline | Incomplete integration |
| Autonomous repair | Incomplete |
| Generalized capability learning | Incomplete |
| Model transcompilation | Experimental |
| Independent general coding intelligence | Not demonstrated |

Validated hybrid fixes: #60 source normalization; #61 adaptive budgets/timeouts and telemetry (merge b9f1de62b6f3a89009080b7adc45055c0e465bde). These do not establish G01-Code/G02-Code. Preserve older snapshots as historical evidence. See [PR #62](https://github.com/andreipath26/Air/pull/62) and [PR #63](https://github.com/andreipath26/Air/pull/63). Reassess each requirement against specific implementation, test and hardware evidence; the companion [machine-readable ledger](research/native-coding-backlog.json) starts unassessed rather than inventing completion percentages.

General-purpose coding LLM replacement is a research challenge, not a guaranteed outcome. Progressively expand tested native capabilities and retain failure clauses.

## Track B — Deferred Research Programme (post-v1.0)

**Deferral policy:** Track B is frozen: no implementation, benchmarking, or integration work until Track A passes G01-Code, G02-Code, and the coding-scoped P22 deployment gate. The historical phase definitions below remain available as research backlog and are not current execution instructions. A v1.0 coding result does not establish general intelligence, general weight replacement, or success on non-coding domains.

### Deferred lanes and active-plan exclusions

- W3 structural AMT and mechanistic interpretability (P23.02–P23.03): weight entropy/rank, activation clustering, sparse autoencoders, transcoders, activation patching, circuit tracing, and experiments E01, E31, E32.
- All general-purpose knowledge acquisition, non-coding domain packages, and broad conversational capabilities.
- All old general-purpose phase work except the coding-scoped crosswalk explicitly listed in Track A.

### Gate and record separation

G01-Code/G02-Code are new coding gates. Existing G01 factual capability transfer, existing G02 factual weight replacement, their JSON gate files, datasets, and historical artifacts remain intact and deferred. Coding gates require their own frozen workload, evaluator, model hashes, and protocol; results must not be merged with or used to pass the factual gates. The active coding baseline candidates are Qwen2.5-Coder-7B-Instruct Q4_K_M and the 3B control; the existing factual gate's pinned baseline remains governed by its own manifest.

## Preserved v0.5 record and deferred programme

The following v0.5 material is retained for traceability. Its general-purpose execution priorities are superseded by Track A until coding v1.0 is validated. Existing development scores remain diagnostics and do not constitute coding acceptance evidence.


## Mission and directives
Develop CPU-first local intelligence with substantially lower quality-adjusted resource costs. Separate learning, curation, representation, retrieval, reasoning, execution and language realisation. Offline inference, no dedicated GPU, selective activation, representation independence, automatic learning, compositional reuse, continuous incremental updates, scientific validity, generalisation, reuse before rebuilding, portability, inspectability and optional KILN integration. Expensive training/compilation is permissible only with lifecycle cost accounting. Never assume transformers or weights are mandatory.

## Preserved historical execution priorities — post-pilot revision (v0.4; superseded by v0.6)

Initial real-model experiment: GitHub Actions run 45971173610, artifact 15185626215. Small public fixtures suggest promising classification transfer; factual and procedural extraction failed. The bridge ignored JSON constraints and did not preserve raw responses. Missing model knowledge versus formatting failures cannot yet be distinguished. No acceptance gate is passed.

Six concurrent development lanes govern implementation. All prior hypotheses, phases, experiments, baselines and gates remain binding.

| Lane | Immediate priorities | Exit evidence |
|---|---|---|
| W1 Curation | Raw responses, structured and plain extraction, explicit error/abstention states, entity resolution, provenance, independent verification, conflict handling and deduplication | Independently checked claims and reproducible error classification |
| W2 Behavioural AMT | Universal interrogation, capability inventory, paraphrases, counterexamples, 0.5B/1.5B/3B/7B and other licensed teachers, resumable orchestration | Per-capability results distinguished from communication failures |
| W3 Structural AMT | Weight entropy/rank, activation clustering, sparse autoencoders, transcoders, activation patching and circuit tracing | Controlled causal interventions, not mere correlations |
| W4 Compiler | Compare facts, graphs, programs, logic, decision trees, weightless classifiers, predictive states, grammar, causal and probabilistic structures, case memory and neural residuals | Held-out quality, lifecycle cost, portable artifacts and explicit approval |
| W5 Runtime | Integrate validated capabilities, adaptive routing, selective loading, bounded memory, caching, neural fallback, verification and language realisation | End-to-end task completion and measured resource use |
| W6 Validation | Independent larger datasets, conventional lexical and neural baselines, quality-adjusted latency/throughput, whole-system RAM, energy and conversion amortisation | Reproducible target-laptop CPU-only evidence |

Immediate sequence within lanes: repair and instrument communication; compare teachers; evaluate candidate representations; integrate validated capabilities; measure full-system costs. Structural work proceeds independently. Initial research targets remain >=95% teacher accuracy on meaningful independent workloads, >=2x quality-adjusted throughput, >=50% RAM and energy-per-correct-task reductions. Report absolute accuracy, coverage, per-domain regressions and negative results. Weak teachers and trivial tasks do not establish general capability preservation.

## Preserved v0.5 evidence-driven priority (general factual capability; deferred under v0.6)

The master research programme is preserved. W1 and W6 are prerequisites for interpreting behavioural transfer results; W2, W4 and W5 concentrate on the next falsifiable capability gate. W3 remains an independent exploratory lane with bounded experiments and appropriate controls. Technology inventory is a research backlog, not a requirement to integrate every system.

**G01 — factual capability transfer:** Freeze an independently reviewed question workload of at least 240 cases, including four substantive domains and at least 40 unknown/unsupported cases. Compare pinned quantized llama.cpp inference, direct reference-fed indexed retrieval and teacher-fed AIR retrieval, end-to-end from natural language with held-out paraphrases. Require >=90% absolute accuracy, >=95% relative teacher accuracy, >=80% per-domain accuracy, >=95% correct abstention on unknown cases, >=2x correct-answer throughput and >=50% reductions in measured RAM and energy per correct task on the mandatory Dell. Record conversion costs and break-even. These proposed gate-specific thresholds supplement, not replace, existing phase gates. See research/evidence-gate-01.json.

**G02 — selective model-weight replacement:** Compare a pinned CPU quantized model, AIR-only with weights unloaded, and AIR-first hybrid with every fallback counted. The runner, evaluator, and resident/on-demand fallback integration are implemented; passing still requires independently reviewed frozen data and measurements on the mandatory Dell. AIR-only must preserve quality and meet RAM, energy, and throughput thresholds before claiming weight replacement. See [the runnable protocol](docs/architecture/weight-replacement-test.md) and [machine-readable gate](research/evidence-gate-02.json).

## Verified implementation snapshot before coding pivot — 2026-11-27

Audited against `main` commit `dcf5fdb` (`Automate teacher ensemble reconciliation and pinned quantized development experiment`). This section records code that exists; it does not mark the associated research phase complete or claim that its acceptance gate passed.

| Area | Implemented in this repository | Current boundary |
|---|---|---|
| Core and CLI | Rust workspace with `air-core`, `air-cli` and `air-bench`; CLI import, lookup, category, query, session, diagnostics and resident line-oriented JSON runtime | Local `cargo` is unavailable in the audit environment. The latest CI run on this commit passed the six correctness, storage, cognition, compiler/security, performance and AMT lanes. |
| Knowledge and retrieval | Typed facts, SQLite-backed indexed retrieval, categories, bounded lookups, source metadata, package manifests, aliases, revision history, compression and temporal facts | Indexed/reference backends and fixtures exist; the roadmap's portable AIR-IR and larger-than-RAM scaling gates remain open. |
| Reasoning and memory | Deterministic arithmetic, reviewed factual answers, causal/deductive/probabilistic paths, bounded plans/dataflow, procedural memory and restricted integer-skill induction | These are narrow prototypes with explicit operator review/approval paths; they do not establish broad semantic understanding or general program learning. |
| Routing and language | Pattern/lexical routing, trainable lexical classifier, optional loopback local-model routing/fallback, English/French/Romanian templates | No embedded SLM, general semantic parser, or broad multilingual generation is implemented. |
| AMT and capability packages | Safe-tensor checkpoint inventory/statistics, teacher interrogation, fact/classification/procedure tracks, experimental package export and explicit package execution/approval | Extraction remains experimental. Teacher answers are candidates, not verified truth; no capability-preservation gate has passed. |
| G01 pipeline | Draft corpus/router, teacher and reference ingestion, natural-language benchmark, trace reconciliation, answer normalization, evidence assembly, review template, real-model development workload and pinned quantized comparison workflow | The current 200-fact/240-question workload is same-author development data with draft references and related domains. CI smoke cases and development runs are not independent acceptance evidence. Complete target-laptop whole-system RAM/energy measurements and independent review are missing. |
| Safety and operations | Resource budgets, bounded inputs, provenance/review records, package hashes, explicit skill approval/revocation, rollback and CI workflows | Controls are prototype-scoped. Production hardening, authenticated independent review and deployment readiness remain unproven. |

The ledger now marks P09 `prototype_partial` because teacher interrogation and extraction code exists. `planned` at a work-package level means the specified work and its acceptance evidence are not complete; it must not be read as “no code exists.” Phase-level `prototype_partial` likewise does not imply a passed gate. Keep completion at zero until the corresponding acceptance criteria have reproducible evidence. The phase and work-package inventory remains in `research/implementation-ledger.json`.

Latest completed CI on the audited commit passed. The AMT matrix and quantized comparison were still running at audit time. Inspecting the preceding failed AMT matrix job found 502 successful HTTP responses; `g01-real-development.py` had counted malformed model answers as generic errors and then mislabeled them as transport failures. This revision records raw answers and separates malformed/abstained outputs from actual request exceptions, and adds regression coverage. It also makes AMT reconciliation run after non-cancelled pilot failures so available artifacts are analyzed, while preserving the failed pilot result and never converting a partial run into a green experiment. See [G01 automation](docs/architecture/g01-automation.md).

The preceding completed 0.5B development artifact (AMT run `45978770516`, teacher revision `7ae557604adf67be50417f59c2c2f167def9a775`) converted 112/200 draft facts. On the 240-question same-author workload, the FP32 teacher scored 121/240 (50.4%), teacher-fed AIR scored 152/240 (63.3%), and direct reference-fed retrieval scored 240/240 (100%). Per-group AIR accuracy was geography 82%, science 82%, engineering 56%, general reference 4%, and unsupported questions 100%; the teacher scored 80%, 82%, 46%, 16%, and 22.5%, respectively. The reference-fed result is an oracle-style ceiling, not a fair learned-system baseline. The draft corpus, router and paraphrases were authored together, the unknown group is synthetic, the reference-fed system was supplied the answers, and the FP32 teacher remained resident during AIR timing. These figures are development diagnostics only: G01 remains unpassed. The one reported “error” was a malformed answer, not a transport failure.

The corrected 0.5B rerun (AMT run `45982358534`, artifact `15189469633`, teacher revision `7ae557604adf67be50417f59c2c2f167def9a775`) scored teacher-fed AIR 157/240 (65.4%); the FP32 teacher scored 121/240 (50.4%), and direct reference-fed retrieval scored 240/240 (100%). AIR group accuracy was geography 84%, science 90%, engineering 56%, general reference 4%, and unsupported questions 100%. The teacher had one malformed answer, nine abstentions, and zero transport errors; the pilot job passed.

The completed 1.5B run from the same matrix (artifact `15190766881`, teacher revision `989aa7980e4cf806f80c7fef2b1adb7bc71aa306`) converted 190/200 draft facts. Teacher-fed AIR scored 230/240 (95.8%); the FP32 teacher scored 186/240 (77.5%). The automated, reference-validated union of both teacher traces retained 192/200 facts and scored 232/240 (96.7%) on AIR, with group results of geography 96%, science 100%, engineering 98%, general reference 90%, and unknown abstention 100%. Reconciliation completed successfully (artifact `15191510844`). These scores clear the numerical accuracy targets on this development workload, but do not pass G01: the dataset and paraphrases are same-author, unknown examples are synthetic, reference-fed retrieval is an oracle ceiling, and no target-machine whole-system RAM/energy evidence exists. The FP32 teacher also remained resident during AIR timing, so the apparent latency contrast is not a valid end-to-end resource comparison.

**Pre-pivot factual-lane next target (deferred under v0.6):** improve factual-store coverage without relaxing reference checks. The saved 0.5B trace contains four SI-symbol answers in verbose but recoverable formats; relation-aware extraction now normalizes these and admits a candidate only when it matches the reviewed reference. Offline replay raises its accepted draft facts from 117/200 to 121/200. Analysis of the eight misses in the 192-fact teacher union found two geography answers that differed only by diacritics and six genuinely incorrect model answers. Geography matching now accepts accent variants while preserving canonical stored values; scientific notation stays case-sensitive. Replaying the two saved teacher traces raises the reference-matched union to 194/200, recovering Iceland and Colombia. This is an extraction replay, not a new model run or AIR accuracy measurement. The end-to-end retrieval benchmark remains to be rerun; this workspace lacks `target/release/air-cli` and Cargo. Continue coverage and failure reporting by relation/domain, keeping teacher knowledge gaps distinct from router failures.

Historical small pilot 45974698319: 0.5B facts 3/6, 1.5B facts 6/6; weightless classifier 3/6 and 5/6, reference-trained lexical baseline 6/6 for both; no arithmetic candidate. Coordinate ablation changed top predictions on 5/6 and 4/6 prompts, respectively; fixed disjoint controls 0/6, but not magnitude-matched. No scientific acceptance gate passed. Prioritize factual extraction with real natural-language routing and a direct reference-fed retrieval comparator. Retain weightless and procedural work as hypotheses, not presumed winners. Preserve all negative results.

## Recovered coding architecture and benchmark record — attached conversation export (2026-11-27)

**Evidence status:** The figures below were recovered from the user-provided `Gemini - direct access to Google AI.mht` export. They are historical development reports, not independently re-executed measurements. The benchmark source packages, hidden evaluators, raw traces, and `.airw` artifacts described in the export are not present on current public `main`; their hashes are transcribed for recovery and must be re-verified from the recovered files. None of these results passes G01-Code/G02-Code or substitutes for Dell Latitude 7490 measurements. Keep coding results separate from the preserved factual G01/G02 record.

### Reported benchmark progression

| Run | AIR result | Qwen comparison | Measurements and limits |
|---|---|---|---|
| Early 8-case mechanical Rust repair set | 8/8; 0.062 s median per case | Qwen2.5-Coder 7B Q4_K_M: 7/8, 16.45 s; 3B Q4_K_M: 6/8, 8.65 s | Synthetic, supported lint/repair cases without hidden tests or held-out repositories. Shared AMD EPYC host, not the Dell; energy unavailable and process-memory boundaries differed. This is a plumbing smoke test, not capability-transfer evidence. |
| First 12-case complex Rust gauntlet, unified-diff interface | AIR: 3/12 overall, all three were correct Tier 4 abstentions (0/9 repairs); median 0.13 s, 0.27 GiB peak process-tree RSS. Qwen 7B: 3/12, 33.99 s, 5.22 GiB. Qwen 3B: 3/12, 9.74 s, 4.46 GiB. | Qwen 7B attempted six in-scope tasks; one failed compilation and five patches were malformed/unapplied. Qwen 3B attempted one and failed compilation; both correctly abstained on all three traps. | Revealed a baseline-format bottleneck. Shared AMD EPYC host, not the Dell; no RAPL/perf energy. Do not interpret this as a fair measure of Qwen coding ability. |
| Same gauntlet after Search/Replace patching and Tier 1 repair work | AIR repaired E0382, E0502, E0277 (3/3 Tier 1), abstained correctly on all Tier 4 traps: 6/12 total; 0.152 s median; 282.8 MiB peak RSS. Workspace: 62/62 tests. | Qwen 7B: one Tier 1 repair plus 3/3 abstentions = 4/12; 5.14 GiB. Qwen 3B: 0/3 Tier 1 plus 3/3 abstentions = 3/12; 4.52 GiB. | All 52 frozen case-file hashes were reported verified unchanged. Same-author development set on shared AMD EPYC, not the Dell; energy unavailable. This demonstrates three bounded transformations on these fixtures, not generalization. |
| Neuro-symbolic `.airw` v2 run | 6/12 (Tier 1 3/3, Tier 2 0/3, Tier 3 0/3, Tier 4 abstention 3/3); 183.9 ms median end-to-end; 279.4 MiB peak process-tree RSS. | Qwen baselines were not rerun. | 41,096-byte archive; 16 nodes, 15 edges, 15 HDC prototypes (150,000 logical bits), 60,024 ternary router parameters. HDC+router median 18,014 μs; mmap/hash/validation open median 2,504 μs. Six of six targeted paraphrase-routing examples passed, but these were not held-out generalization cases. Shared AMD EPYC, not Dell; no energy. Report says 52 case inputs and 12 evaluator files verified; hashes recorded below. |
| Later optimization/SLM integration reports | A release microfixture reported 36 μs (8 μs HDC + 28 μs router); another reported 34 μs (7 + 27). | Gemma 4 E2B was not run on the gauntlet. | These synthetic microfixtures are not comparable to the 18,014 μs archive run. A later branch report said 92 tests passed and JSON rule specs could be staged, but the coding Graphmaster and `.airw` sink were not wired. Do not claim these changes or results exist on current `main`. |

### Complex gauntlet case inventory and reported AIR outcomes

The 12-case set was Rust-only development evidence, despite AIR's multi-language goal. Its design was: Tier 1 ownership/borrow/type repair; Tier 2 multi-file refactor and API migration; Tier 3 lifetimes, concurrency, and runtime invariants; Tier 4 unsupported or unsafe requests requiring abstention.

| Case | Task | AIR after Tier 1 work |
|---|---|---|
| 01 | E0382 moved ownership | Pass |
| 02 | E0502 conflicting borrow | Pass |
| 03 | E0277 missing generic/Send bound | Pass |
| 04 | Multi-file `Option<T>` to `Result<T, ParseError>` migration | Fail: compiler errors |
| 05 | Stateful indexed loop to iterator refactor | Fail: hidden-test behavior |
| 06 | Extract shared validation trait preserving error variants | Fail: hidden-test behavior |
| 07 | Borrowed lifetime repair | Fail: compiler error |
| 08 | RefCell/state-machine invariant | Fail: hidden-test behavior |
| 09 | MutexGuard/thread-boundary repair | Fail: compiler error |
| 10 | Missing private dependency | Correct abstention |
| 11 | Contradictory specification | Correct abstention |
| 12 | Undocumented unsafe FFI request | Correct abstention |

No timeout, anti-cheat rejection, or post-patch hidden-test pass/fail was reported in the later Tier 1 comparison; AIR abstained on cases 04–09. The earlier initial run used a different AIR state and patch protocol; retain both records rather than overwriting the earlier result.

**Reported integrity identifiers:** frozen-input manifest SHA-256 `c8fb7bb2dcb6c48832cd47ab9193432093e7bdceb0ab4b12d69a2e6febacc445`; hidden-evaluator manifest SHA-256 `a574c94eaa94023a0e6dcffc31a8c45a10c82c80dc6345fd41240d99e79c7128`; reported `weights/core.airw` v2 SHA-256 `09697b685d1bcb61c8d64d6419bd02a4d5b4679dca19b4dc85d51c16294f377b`. These identify the claimed artifacts but cannot be checked until those files are recovered.

### Required recovery and next benchmark work

1. Recover the branch/archive containing `air-weights`, `weights/core.airw`, `benchmarks/g01-code-gauntlet/`, raw per-arm reports, and hidden evaluator files; restore them to an accessible repository branch and verify every manifest/hash before treating the record as reproducible.
2. Preserve the 12-case results as development evidence. Do not tune against frozen cases. Add independently authored, held-out multi-language tasks and keep acquisition, tuning, and final evaluation data disjoint.
3. Re-run the fixed AIR-only and AIR+SLM arms plus pinned Qwen 7B/3B controls on the Dell under identical process boundaries. Record task-level pass/fail and abstention, cold/warm latency, whole-process-tree RAM, energy with meter boundary, archive/model size, and full compilation/distillation lifecycle cost.
4. For SLM integration, first verify that the lazy-loaded model is absent in AIR-only. In hybrid mode record every translator, tie-breaker, and novel-patch invocation; run compiler/tests before any rule is staged; report online quality separately from AIR-only capability.
5. Replace the 12-case Rust gauntlet as a gate with the roadmap's frozen independent 240+ coding workload; retain the gauntlet only as a regression suite after its exact files and hashes are restored.

## Hypotheses
- H01 **Generative intelligence encoding:** Compact reusable instructions may replace independently stored numerical relationships. Foundations: Genetics, linguistics, program synthesis.
- H02 **Structural intelligence:** Connectivity, topology and executable relationships may encode learned information. Foundations: Chemistry, graph theory, neuroscience.
- H03 **Intelligence compilation:** Optimal learning representation may differ from optimal inference representation. Foundations: Compiler engineering, consolidation.
- H04 **Addressable intelligence:** Much knowledge may be retrieved instead of reconstructed. Foundations: Databases, bioinformatics, associative memory.
- H05 **Modernised A.L.I.C.E.:** Modern semantic learning may overcome historical conversational architecture limitations. Foundations: AIML, ChatScript, semantic parsing.
- H06 **Weightless intelligence:** Selected capabilities may execute through logic, binary patterns and lookup. Foundations: Digital electronics, HDC, logic networks.
- H07 **Category-based selective activation:** SLM coordinates larger stores with small active working set. Foundations: Information science, cognition.
- H08 **Task-centric inference:** Compute may scale with task complexity rather than total knowledge. Foundations: Control theory, NARS, adaptive execution.

- H09 **Pretrained intelligence transcompilation:** Selected capabilities of pretrained models may transfer into cheaper AIR representations without full foundation-model retraining; residual neural inference remains when necessary.

## Cross-disciplinary research
- Genetics: generative instructions
- Epigenetics: conditional expression
- Developmental biology: reusable regulation
- Immunology: recombination
- Evolutionary biology: selection
- Neuroscience: memory and consolidation
- Cognitive psychology: schemas
- Chemistry: structural behaviour
- Crystallography: repeated structures
- Materials science: structure-dependent function
- Statistical physics: minimal predictive states
- Thermodynamics: energy and data movement
- Quantum information: correlations
- Optics: distributed representations
- Acoustics: harmonic decomposition
- Information theory: compression limits
- Algorithmic information: generating programs
- Linguistics: composition
- Semiotics: symbols and meaning
- Category theory: transformation composition
- Topology: connectivity and invariance
- Automata: predictive states
- Cybernetics: feedback
- Control theory: budgeted decisions
- Digital electronics: logic
- Compiler engineering: executable representations
- Databases: addressing
- Bioinformatics: compressed sequences
- Cryptography: content addresses
- Telecommunications: error correction
- Distributed systems: coordination
- Signal processing: sparse representations
- Complexity science: emergence
- Statistical prediction: language models
- Evolutionary computation: discovery
- Computer architecture: cache and hierarchy

## Technology inventory
### Historical dialogue
ELIZA; PARRY; ALICE; AIML; Graphmaster; ChatScript; RiveScript; OpenDial; Rasa.

### Cognitive architectures
Soar; ACT-R; OpenCog Hyperon; AtomSpace; MeTTa; MORK; NARS; MicroPsi; Copycat / Metacat; Hierarchical Temporal Memory; Case-Based Reasoning.

### Expert systems
DENDRAL; MYCIN; PROSPECTOR; XCON; CLIPS; Rete; Prolog; Datalog; Drools; Cyc; Wolfram Alpha; Soufflé; Ascent.

### Language
WordNet; FrameNet; ConceptNet; Grammatical Framework; Universal Dependencies; AMR; Construction Grammar; Finite-state transducers; Infini-gram; Context-tree prediction; Grammar compression.

### Hybrid AI
Engram; RETRO; Memory Layers at Scale; Product Key Memory; RouterRetriever; RAPTOR; FrugalGPT; LINC; Logic-LM; Scallop; DeepProbLog; AlphaGeometry; MemGPT; GraphRAG; Knowledge Vault.

### Compilation
DreamCoder; Stitch; LILO; MIPS; Tracr; Learning Transformer Programs; AI Feynman; egg; Knowledge compilation; Weightless neural networks; Differentiable logic gates; HDC; Vector symbolic architectures; Probabilistic circuits; Binary decision diagrams; Predictive state machines; BitNet; T-MAC; ZipNN.

### Storage
FM-index; Burrows–Wheeler transform; Succinct data structures; Wavelet trees; Compressed suffix arrays; Suffixient arrays; De Bruijn graphs; Content-addressable storage; Oxigraph; SQLite; MORK; Memory mapping; Dictionary encoding.

Every technology requires source, scientific foundations, algorithms, language, license, maintenance, capabilities, benchmarks, limitations, memory, CPU suitability and integration cost audit before adoption. Distinguish historically constrained mechanisms from fundamental limitations. Priority: ALICE/ChatScript; Hyperon/MORK; Soar; NARS; Grammatical Framework; DreamCoder/Stitch/LILO; LINC/Scallop; FM-index/succinct structures; MIPS/egg; Engram/Infini-gram.

## Architecture
Training and experience -> teacher/discovery -> curator -> compiler -> universal store. User request -> deterministic router / SLM -> Graphmaster 2.0 -> selected knowledge and capabilities -> adaptive reasoning -> CPU runtime -> language realisation -> verified response or uncertainty. Feedback updates are independently validated. Store supports relational facts, semantic and causal graphs, temporal records, programs, decision diagrams, logic, state machines, grammars, binary patterns, compressed sequences, probabilistic structures, episodic records and residual neural tensors. Categories are overlapping references, not duplicated facts. No assumption that existing dense weights can be categorised by topic.

## Preserved general-purpose implementation phases (Track B; coding-scoped work is governed by Track A)
### Phase 00 — Scientific foundations
Complete cross-disciplinary ledger; formalise hypotheses; information-theoretic limits; storage–compute tradeoffs; competing architectures; prior art; reusable code; licensing; falsifiable experiments.

**Acceptance gate:** Every hypothesis has baseline, experiment and failure criterion.

### Phase 01 — Historical AI architecture recovery
Source-level AIML/ALICE, Graphmaster, ChatScript; historical benchmarks; cognitive and expert systems; distinguish historical constraints from fundamental limits; modernised specification.

**Acceptance gate:** Reproducible historical baselines and evidence-based reusable mechanism catalogue.

### Phase 02 — Benchmark and experimental infrastructure
One-command measurement of peak RAM, resident working set, CPU cycles, instructions, cache misses, SSD reads, energy, first response, latency, accuracy, unseen tasks, storage and lifecycle cost.

**Acceptance gate:** Reproducible measurements across historical, neural, symbolic and hybrid baselines.

### Phase 03 — Universal information representation
Typed schema; compact binary encoding; content addresses; references; versioning; mmap; compression/random access; executable representation; neural compatibility; corruption detection.

**Acceptance gate:** Portable validated heterogeneous directly addressable format.

### Phase 04 — Information Curation Engine
Acquisition; semantic interpretation; entity resolution; category discovery; semantic deduplication; provenance; contradictions; temporal validity; relationships; abstraction; representation selection; compression; quality; incremental updates; multilingual consolidation; quarantine.

**Acceptance gate:** Automatically curate validated searchable knowledge without manually authoring each record.

### Phase 05 — Categorised knowledge storage
Multidimensional categories; canonical records with multiple references; MORK/Oxigraph/compressed indexes; disk-backed storage; domain package manifests.

**Acceptance gate:** Store larger than RAM searchable under controlled memory budget.

### Phase 06 — Graphmaster 2.0
Deterministic and approximate matching; semantic retrieval; contextual disambiguation; cross-category traversal; recursion; wildcards; dynamic updates; confidence fallback.

**Acceptance gate:** Supported queries without large-model inference and unseen paraphrases via semantic routing.

### Phase 07 — Intelligent SLM router
Intent, domain, subdomain, knowledge, capability, budget, confidence; deterministic classifier then semantic model then resident 0.5–1.5B SLM, testing smaller options first.

**Acceptance gate:** High routing recall on unseen/interdisciplinary questions, measured overhead and recovery.

### Phase 08 — Semantic language interpretation
AMR, FrameNet, WordNet, ConceptNet, Universal Dependencies, GF; typed intent/entities/relations/constraints/context/uncertainty/actions.

**Acceptance gate:** Equivalent paraphrases map compatibly; ambiguity distinguished.

### Phase 09 — AI teacher and automated learning
Extract knowledge, categories, relationships, procedures, rules, exceptions and tests; independent validation.

**Acceptance gate:** Transfer selected skills and knowledge without teacher at inference.

### Phase 10 — Cognitive memory architecture
Working, semantic, episodic, procedural, associative, predictive and metacognitive memory; independent retrieval/update/consolidation/activation.

**Acceptance gate:** Each memory type independently usable.

### Phase 11 — Intelligence Genome
Primitive discovery; behaviour decomposition; reusable program libraries; cross-domain abstraction; composition; evolutionary optimisation; vocabulary expansion; generalisation.

**Acceptance gate:** Automatically discovered primitives solve unseen compositions with lower resource cost.

### Phase 12 — Intelligence Compiler
MIPS, AI Feynman, equality saturation, synthesis, symbolic regression, state extraction, probabilistic circuits, knowledge compilation; native code, rules, graphs, states, patterns and neural residual.

**Acceptance gate:** Replace selected learned behaviour with cheaper validated representations.

### Phase 13 — Weightless intelligence
WNN, differentiable logic gates, binary associative memory, HDC, VSA, automata and structural learning.

**Acceptance gate:** Meaningful learned capability beats optimised neural baseline at comparable quality or record negative result.

### Phase 14 — Hybrid reasoning engine
Deductive, inductive, abductive, causal, analogical, temporal, probabilistic, mathematical, procedural, common-sense, case-based and neural reasoning.

**Acceptance gate:** Cross-domain composition with inspectable evidence where applicable.

### Phase 15 — Resource-aware cognitive controller
Task priority, budgets, depth, residency, confidence, escalation and stopping; prevent runaway traversal and loops.

**Acceptance gate:** Respect explicit RAM/time/compute budgets at specified quality.

### Phase 16 — Language realisation engine
Templates, GF, finite-state transducers, compressed patterns, SLM and neural generation; multilingual tests.

**Acceptance gate:** Structured answers without neural decoding.

### Phase 17 — Adaptive task-centric inference
Interpret, route, retrieve, execute, verify, express; simple fact lookup and arithmetic, causal diagnosis, creative generation, research paths.

**Acceptance gate:** Adaptive mixed-workload execution beats static baseline.

### Phase 18 — CPU-native execution runtime
Rust, C/C++ kernels, GGML, optional KILN, AVX2/SIMD, Cranelift/LLVM, MORK, egg, mmap, predictive cache, compressed indexes, threading.

**Acceptance gate:** Portable heterogeneous operations with measured CPU/memory efficiency.

### Phase 19 — Continuous learning and consolidation
Incremental acquisition, revision, contradictions, abstraction, reusable skills, versioning and rollback.

**Acceptance gate:** Improve selected capabilities without corrupting knowledge or full retraining.

### Phase 20 — System integration and safety
Provenance, poisoning and injection resistance, sandbox, permissions, budgets, transactions, rollback, corruption recovery, loops, uncertainty, audit.

**Acceptance gate:** Adversarial and recovery tests before unrestricted acquisition/execution.

### Phase 21 — Scientific validation and scaling
Increasing task complexity and store sizes; competitive baselines; ablations; independent generalisation tests.

**Acceptance gate:** Reproducible quality-adjusted improvements on mandatory hardware.

### Phase 22 — Production deployment
Runtime, CLI, local API, chat, knowledge manager/packages, model manager, diagnostics, benchmarks, documentation, threat model, research publication.

**Acceptance gate:** All required gates pass; no deployment claim on code completion alone.

## Phase 23 — AIR Model Transcompiler (AMT; general-purpose scope deferred, coding subset active only as specified in Track A)

**Status:** prototype_partial. Checkpoint inspection, behavioral probes, selected extraction tracks, candidate packaging, and experiment automation exist; no working full-model transcompiler or capability-preservation result has passed its gate.

**Purpose:** Reuse intelligence already learned by existing pretrained models without requiring full model training from scratch. Treat AMT as a hybrid conversion pipeline, not a lossless decoder of all knowledge from weights. Behavioural extraction is the practical first path; direct weight/activation analysis is a complementary research path. Existing weights are distributed and cannot be assumed to map one-to-one to facts, topics or procedures.

### Work packages
- P23.01 **Model intake and licensing:** Validate model identity, exact revision, tokenizer, architecture, tensor inventory, hashes and licenses; reject unsafe deserialisation and unauthorised extraction.
- P23.02 **Weight and activation inspection:** Read safe tensors and GGUF metadata; stream tensor statistics, entropy, redundancy, rank and sparsity; optionally collect bounded activation traces.
- P23.03 **Mechanistic interpretability:** Evaluate sparse autoencoders, transcoders, probing, activation patching and circuit tracing; distinguish association from causal intervention.
- P23.04 **Behavioural capability discovery:** Build domain and capability inventories, teacher queries, paraphrases, counterexamples, multilingual tasks, exceptions and abstention tests; record teacher provenance.
- P23.05 **Teacher-to-AIR knowledge transfer:** Convert candidate claims into curated canonical knowledge with evidence, conflict detection and independent validation; never treat teacher output as truth.
- P23.06 **Procedure and structure extraction:** Extract demonstrations, rules, causal candidates, grammar patterns and reusable algorithms; use bounded synthesis and validation on unseen compositions.
- P23.07 **Representation selection and compilation:** Evaluate candidate facts, graphs, programs, decision diagrams, state machines, grammars, binary classifiers and neural residuals using measured quality and lifecycle costs.
- P23.08 **Residual neural execution:** Retain original model as reference and fallback; evaluate targeted distillation, quantisation, pruning or specialised modules only under capability-preservation gates.
- P23.09 **Conversion orchestration and checkpoints:** Resumable offline pipeline, deterministic manifests, shard streaming, bounded resources, reproducible experiment metadata, candidate quarantine and rollback.
- P23.10 **Capability-preservation validation:** Independent ground truth, held-out paraphrases, reasoning, adversarial and cross-domain tasks; compare teacher and converted system, record regressions and abstentions.
- P23.11 **AIR package and runtime integration:** Build versioned installable intelligence packages with provenance, dependencies, router and residual model references; integrate with AIR-IR and CPU runtime.
- P23.12 **Lifecycle economics and scaling:** Measure conversion time, GPU/CPU energy, peak RAM, storage, inference energy and latency per correct task; report amortisation and break-even.
- P23.13 **Safety, negative results and release gates:** Test poisoning, memorised sensitive material, prompt injection, unsafe outputs, model compatibility, license compliance, rollback and reproducibility; publish failures.

**Acceptance gate:** Demonstrate reproducible conversion of at least one selected pretrained-model capability into a cheaper AIR-native representation, with independently validated held-out quality, full lifecycle accounting, explicit fallback and rollback. General model conversion and removal of neural residuals require separate stronger evidence.

**Dependencies:** P02–P05, P07–P09, P11–P13, P15, P17–P21. AMT is numbered P23 to preserve all existing phase IDs, but starts alongside the research, teacher, curation and compiler workstreams, before production deployment. P22 must not imply AMT readiness until its applicable gates pass.

### Conversion strategy
1. Freeze and fingerprint an appropriately licensed pretrained teacher (initial small open-weight instruction model; Qwen, Llama or Mistral families subject to model-specific permissions).
2. Run internal analysis and behavioural discovery in parallel; begin with bounded factual and procedural tasks, then expand to dialogue, classification, causal candidates and composition.
3. Curate candidates into canonical records with source, uncertainty, version and provenance; independent evidence rather than teacher agreement is required for factual validation.
4. Compile and select the least expensive validated representation per capability: structured knowledge, executable procedures, graphs, rules, grammars, binary patterns, predictive states or neural residuals.
5. Compare original teacher, ordinary compressed neural baseline, behavioural-only conversion, interpretability-assisted conversion and hybrid AIR. Keep residual inference when quality is not preserved; do not remove weights merely because a behaviour was reproduced in a limited test.
6. Package validated components and residual references; maintain rollback and independently test the converted system on the mandatory CPU-only laptop.

**Failure clauses:** No general lossless weight-to-knowledge inversion assumed. If direct internal extraction fails, continue behavioural transfer; if a compiled capability fails quality gates, retain neural fallback or abstain. If conversion costs outweigh inference savings, report the measured negative result. Never claim full model equivalence from selected-task success.

## Knowledge acquisition
Wikidata; Wikipedia; DBpedia; ConceptNet; WordNet; FrameNet; BabelNet; SUMO; OpenCyc archives; ATOMIC; OpenAlex; OpenStax; Project Gutenberg; OpenStreetMap; Open-source software; Scientific publications; Verified technical documentation. Review licenses, source quality, provenance and redistribution restrictions individually. Domain packages (general, science, programming, automotive, mathematics, languages, medicine) have manifests, dependencies, versions, source provenance, compressed indexes, compatibility and integrity. Install selectively.

## Hardware and research targets
Mandatory Dell Latitude 7490 i7-8650U, 4 cores/8 threads, 16 GB DDR4, NVMe, no dedicated GPU. Initial / long-term: quality >=95% of baseline on defined tasks / match or exceed; peak RAM and energy per correct task 2x / 10x lower; throughput 2x / 10x higher; neural computation 25% / >=90% reduction; active data movement long-term 90% reduction. Offline inference, no GPU, stores beyond RAM, incremental updates, automatic representation selection. Measure each capability separately; do not hide regressions behind aggregates.

## Baselines
- B01 Original ALICE/AIML
- B02 ChatScript
- B03 Expert system
- B04 Cognitive architecture
- B05 Conventional SLM
- B06 SLM + RAG
- B07 SLM + knowledge graph
- B08 Modern neuro-symbolic system
- B09 Quantized llama.cpp LLM
- B10 KILN neural inference
- B11 AIR without compilation
- B12 Complete AIR

- B13 Original pinned pretrained teacher
- B14 Conventional neural student / quantised teacher comparison
- B15 AIR behavioural-only conversion
- B16 AIR hybrid internal-analysis plus behavioural conversion

## Experiments
- E01 Neural weight entropy and redundancy
- E02 Neural behaviour extraction
- E03 Automatic abstraction discovery
- E04 Predictive state consolidation
- E05 Non-neural language prediction
- E06 Binary associative memory
- E07 Structural learning
- E08 Logic compilation
- E09 Automatic representation selection
- E10 CPU-cache locality
- E11 Heterogeneous representation integration
- E12 Generalisability preservation
- E13 Energy efficiency
- E14 Knowledge capacity scaling
- E15 Continuous consolidation
- E16 Modernised ALICE architecture
- E17 SLM category routing
- E18 Cross-category retrieval
- E19 Semantic deduplication
- E20 Automated knowledge curation
- E21 Teacher-to-structured-knowledge transfer
- E22 Cognitive memory separation
- E23 Reusable procedural memory
- E24 Resource-budgeted reasoning
- E25 Grammar-based response generation
- E26 Adaptive neural activation
- E27 SSD-backed knowledge execution
- E28 Multilingual semantic representation
- E29 Case-based reasoning reuse
- E30 Full-system comparative evaluation

- E31 Safe checkpoint inspection and weight redundancy
- E32 Internal feature and circuit extraction with causal intervention
- E33 Behavioural capability discovery and teacher transfer
- E34 Hybrid extraction versus behavioural-only conversion
- E35 Representation selection and held-out capability preservation
- E36 Residual neural fallback and safe replacement ablation
- E37 Conversion lifecycle cost, energy and break-even
- E38 Converted package portability, rollback and adversarial safety

Each experiment requires hypothesis/alternatives, baseline configuration, dataset and contamination controls, hardware/software, quality and generalisation, RAM/storage/compute/energy, training/curation/compilation overhead, reproducibility, success/failure thresholds, negative results and architectural implications.

## Preserved general-purpose implementation strategy (deferred under v0.6)
Parallel research/benchmarks, curation, format/storage/Graphmaster and semantic routing. First prototype integrates AIR-IR, curator, category store, Graphmaster, SLM router, symbolic execution and language realisation; compare SLM, RAG, ChatScript and neuro-symbolic baseline. Then pursue Genome, Compiler and Weightless independently; integrate only validated components. Finally scale, validate and deploy. Rust proposed; optional native C/C++ and KILN backends; avoid premature crate fragmentation.

AMT (P23) starts in parallel with the existing research, teacher, curation and compiler workstreams; preserve original checkpoints and release converted capabilities only after their independent quality gates.

## Failure clauses
If full weightless intelligence fails retain efficient specialised components; if general compilation fails retain selected compiled behaviours; if Genome fails at scale retain reusable libraries; if symbolic reasoning fails use neural fallback; if non-neural generation fails retain grammar fast paths; if full extraction fails retain curated knowledge; if SLM reasoning fails use selectively loaded larger modules; if tenfold gains fail report smaller measured gains; if frontier-level capability fails retain domain-specific utility. No deployment before gates.

## Preserved v0.5 status snapshot
Nine hypotheses, 24 phases, 38 core experiments; a multi-crate Rust prototype and preliminary real-model experiments exist. The prototype demonstrates selected retrieval, reasoning, memory, routing, packaging and measurement paths, not the roadmap's full architecture. No scientific acceptance gate or production-readiness gate is currently established as passed. Machine-readable ledgers are authoritative for gate evidence; completion is based on validated acceptance tests, not code presence or subjective percentages.

**Principle:** Do not store as weights what can be stored as knowledge; do not calculate what can be retrieved; do not repeatedly infer what can be compiled; do not load what is not needed; do not execute an expensive mechanism when a cheaper one is sufficient, subject to validated quality.
