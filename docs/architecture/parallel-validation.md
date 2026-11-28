# Parallel validation lanes

Six independent GitHub Actions jobs validate core correctness, knowledge/storage, cognition/language, compiler/security, AMT, and performance. No job depends on another runner's local files. Shared prerequisite fixtures are recreated in each lane. All original CI checks are retained; failures are independently visible. The separate real-model experiment workflow remains an optional seventh lane. These are concurrent validation workers, not autonomous coding agents. Scientific claims require inspecting experiment outputs, not merely workflow success.

The consolidated branch also has separate pipeline-smoke and native/hybrid Linux candidate workflows. Final pre-merge evidence: [CI](https://github.com/andreipath26/Air/actions/runs/46194958240), [smoke](https://github.com/andreipath26/Air/actions/runs/46194958194), [Linux candidates](https://github.com/andreipath26/Air/actions/runs/46194958198). See [current state](current-state.md).
