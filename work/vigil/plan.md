# VIGIL: the plan

An orchestrator holds the track and looks at it every day (Ev, in chat,
2026-12-23): each day it takes up the open P0, P1 and unbanded rows, and on a
day with none it makes the tests better, first by making them faster. Live
state is the tail of `work/vigil/log.md` and the item files beside this plan; no table here
copies them (`python3 scripts/work.py status`).

The branch prefix is **`vigil/`**. The away-channel tag is
`(VIGIL orchestrator)`.

## Order

1. Any open P0, then any open P1. None on 2026-12-26.
2. Any unbanded row, banded before it is dispatched.
3. With none of these, one improvement to the tests a day, from the P2 rows or
   from the last nightly, timed before and after with the build included.

The P2 rows are mostly PR latency and nightly attribution. The P3 and P4
tail is gates and tests that pass while blind.

## The rules the rows came with

They hold here as they did on CIW, whose plan (`work/ciw/plan.md`) states
them in full:

- **A new check earns its place.** A row that adds a test, gate, step or
  job names the incidents it would have caught, shows no cheaper check
  catches them, and shows its cost per PR is under the fix cycles it
  saves. A row that cannot is closed or narrowed.
- **A guard that cannot go red gets a mechanical fix or a written reason
  it can have none.** For many of these rows the reason is the answer.
- **A gate never compares the tree with a stored copy of itself**
  (`scripts/gates/README.md`, PRs 8965 and 9505).
- **Review**: one style review per unit
  (`docs/prompts/reviewer-style-lane.md`), and a second, correctness
  reviewer for a change to what a gate accepts.

`work/ciw/latency-cut.md` is the evidence for what the per-PR gate
selects. It stays on CIW's page, where the workflows cite it.

## Beside this track

CIW's census lanes are live and edit many `crates/*/src` and
`crates/*/tests` files. A row here that turns out to need
`test_utils::source`, a recourse roster, a bracket read (`Bounds`), or a
site-marker gate is CIW's: move it back rather than building it here.
