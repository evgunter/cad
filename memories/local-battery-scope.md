---
name: local-battery-scope
description: Verify whichever way is faster, locally or on hosted CI, and only once — a local run that covers the gate counts; committed measurements come from hosted CI only
metadata:
  type: feedback
---

**A change is verified once, whichever way is faster, locally or on
hosted CI** (Ev, 2026-12-23). What a local run has to cover to stand in
for the gate is in section 2 of
`docs/prompts/implementer-discipline.md`. Running the gate locally "to
be safe" and then waiting for CI pays twice for one check.

**Which is faster changes.** Hosted jobs run in parallel, and one
machine runs them one after another, so a cold local build can outlast
the whole gate. Against that, count the wait for a runner (
`python3 scripts/ci-busy.py queue`), and whether the machine is otherwise idle,
as a lane's own cloud session often is.

**While iterating, run what is likely to fail for this kind of change**
and shows it in minutes:

- a feature: the touched crates' suites at the default ε, Interval rows
  included;
- a mechanical sweep over many crates: `cargo check` on the workspace,
  the unit's own test, and one suite for each kind of site that was
  converted;
- a gate failure that you know of: always reproduce it locally first.

An implementer's brief names that scope, and says which of the two
verifies the finished change.

**Committed measurements come from hosted CI only.** A timing or a
rendered frame means nothing without the machine that made it, so one
kind of machine makes them all. A local run reads that history and is
never committed ([[perf-measurement-lane]], [[freecad-render-lane]]).
