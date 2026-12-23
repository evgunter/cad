# The landing census

What stands between `embedgate/gate` and main, measured at the gate tip
`9053a00a6d` and partly again at `embedgate/merge-main` `85793e605a`.

- `reds.tsv`: every red found at `9053a00a6d`, one line each. Class: `a` also
  red on main, `b` blocks landing, `t` gives no verdict in its cap where main
  passes, `c` needs a re-pin, `d` unclear. The
  `cause` here is the first grouping, by face kinds or by the test's subject.
- `causes.tsv`: the `b` rows regrouped by the exit each body leaves at,
  wherever a refusal was logged. "Traced" means logged on the old gate. The
  merged-gate columns count only tests rerun there: the slow set and mesh by
  this lane, topo's and sweep's fast sets by the merge lane, default eps.
- `repins-owed.tsv`: every existing test whose expectation has still to change when
  the gate lands, what it pins today and what it would pin. Not yet re-pinned.
- `time-bar.tsv`: the fast-set tests over their CI time bar on the merged gate.
- `witnesses.md`: solids to ask that no test builds.
- `raw/buckets.py`: counts the refused tests by arm, shared cell and face kinds.
- `raw/`: the local runs' results and the scripts that make the tables.
- `refusal-trace.patch`: logs each finding of the at-rest gate with its face
  kinds and the departure arm's exits (`CAD_GATE_LOG=<file>`);
  `CAD_GATE_PASS=1` then lets the body finish. Measurement only.

Not covered: the tests in `never-run.txt` have no result from anyone.
`unreached.txt` is the longer list the tip probes missed. The slow set was run
at the default eps alone.

## Merging main from PR 9827 (`56ce68e7be`) on

Two things break when it meets the gate, both met on a local merge:
- a doc-comment conflict at the head of `crates/topo/src/injective.rs`;
- `crates/sweep/tests/germ_sphere_torus_placements.rs` builds a `Budgets`
  without the gate's `max_decisions`.
