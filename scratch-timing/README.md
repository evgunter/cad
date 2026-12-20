# Census in-solid search vs `embedded`: wall time (measurement, scratch)

Branch `embed/census-question-timing`, off `embed/census-question-parity` @ 0936398d8. Never for main.
Answers Ev on PR 9621: "is the census much slower?"

Profile: the gate `test` job's env (opt-level 1 libs, LTO off, line-tables debug,
integration binaries at opt 0 via `scripts/rustc-test-crates-opt0.sh`; `env.sh`).
f64, ε = 1e-9. Local 4-core box, `--test-threads 1`, nothing else running.

Probe (`CAD_CENSUS_TIMING=1`): at the top of `census_with` (untraced calls, first
10 per test), the census is re-run twice:
- **full**: as shipped;
- **between**: with a thread-local switch on, under which every discovery sweep skips a
  pair whose two cells `census_entity_solid` places in one solid (vertex–vertex,
  vertex–edge, vertex–curved-edge, vertex–face, edge–face, edge–edge, curved-edge–edge),
  and the two same-solid-only lanes (edge-in-curved-face, same-solid tangent lines) are not run.
  The face-pair arms already skip same-solid pairs. `confirm_records`, `declared.confirm` and the
  self-touch read at ties still run: the work the proposal keeps.
- **in-solid** = full − between: the census's in-solid search, i.e. the work PR 9621 removes.
Each is the median of up to 7 runs (fewer once 2 s is spent).
`embedded` is asked of each solid, whole (budgets: depth 40 / 65 536 pairs), median of up to 7.
For a touch body, the time is that of the solid it refuses, to its refusal. For a valid
body, it is the sum over its solids.

With `CAD_PARITY_FINISH=1`, `AtRestBody::validate` also runs the census at the finish, so valid finishes are timed.

Caveats: the in-solid number is a difference of two medians, so below ~0.02 ms it is noise.
The skip check's own lookups count against "between", so the in-solid share is a slight undercount.
The table rows are the touch rows (a run with a finding placed in one solid) and the valid rows
(no finding, every solid Embedded), grouped by test × face count.
