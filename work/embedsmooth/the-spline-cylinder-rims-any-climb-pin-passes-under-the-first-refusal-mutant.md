---
id: the-spline-cylinder-rims-any-climb-pin-passes-under-the-first-refusal-mutant
kind: issue
title: a_spline_cylinder_bounds_its_rim_as_its_analytic_twin no longer reaches its ladder's second rung, so the nightly's any-climb job is red
status: open
opened: 2026-12-23
priority: P4
cost: E
---


Filed by BOXFINISH from the 2026-12-23 nightly (run 51255719130, main
`d35fffba5b`), job `Any pins under the first-refusal mutant`:

`a_spline_cylinder_bounds_its_rim_as_its_analytic_twin: green under the first-refusal mutant, so it does not reach the answer past a kept rung`

The job passed on the 2026-12-20 nightly (main `3cee88e99a`) and failed on
12-21 (`206ab86912`), 12-22 and 12-23; the last two logs name this pin
alone. `git log` on `crates/geom-brep/src/edge_wedge.rs` puts the
cone-arm branch's contact-reader commits in that window; which one moved
it is not traced.

**What it says.** `WedgeWalk::carry` walks `CellResolution::LADDER` as an
`Answering::Any` climb, and this row is its named pin: the test's own doc
says the whole span cell is too loose for the walk's first span and a
finer rung carries it. Under the mutant the climb stops at its first kept
rung, and the row still passes, so either the first rung now answers, or
the refused rung is made up for by halving the span.

**Done when** the site has a pin that goes red under the mutant (a tighter
fixture, or an assertion on the rung or the halvings), or the climb is
shown to need no second rung and goes. The row's doc is then made true.
