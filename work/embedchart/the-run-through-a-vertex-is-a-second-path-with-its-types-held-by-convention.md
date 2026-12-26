---
id: the-run-through-a-vertex-is-a-second-path-with-its-types-held-by-convention
kind: issue
title: The run through a vertex is a second path beside the corner block, and several of its types are held by convention: the structure items of PR 7320's review, not done
status: open
opened: 2026-11-23
priority: P2
cost: M
---

## Finding

From lane `embed/tangent-corner` (PR 7320, 2026-11-23): what its two
reviews asked of the structure of the run through a vertex in
`crates/topo/src/injective.rs` and the lane did not do. None is a
soundness finding; each is a place the next reader has to hold a
convention in their head.

- **A second path.** The run is a branch inside `graph_read`'s corner
  block (`if th.corner.run || l.leaves != Leaves::Face`), beside the
  old reading. The sentence that says which of the two a corner gets
  is spread over that branch, `leaving` and `present_plane_corner`'s
  fallback. Wanted: the sentence at the branch, and
  `Leaves::Undecided` / `Leaves::Reflex` read by one `match` (today
  they are folded for the reading and told apart, two lines on, for
  the typing).
- **`leaves_graph`** survives as a wrapper over `leaving` for
  `present_wall` alone.
- **The things named `run`.** `Graph::run`, `Corner::run`,
  `Curved::run` (`RunOn`), `On::run` (`RunEnd`), the `runs` of a
  curve's pieces and `run_on` (a side's edges past a corner) are six
  different things. `RunEnd` is `RunOn` plus the vertex and its
  parameter.
- **`Curved` holding two edges by convention.** In the `Corner::run`
  case the zero's curve is the conic and its part on the shared cell
  is the line's; `sign_on` keeps it off `Curved::psi`, and
  `a_run_is_not_zero_under_the_plane_of_its_conic` pins that, but no
  type does.
- **One row guards five mutants.** `the_graph_runs_on_along_a_runs_other_edge`
  is the only red row for three of the lane's mutants (a run zero
  under a graph not run on; the slopes its own edge's alone; a run
  `stuck`) and one of two for two more (the graph's own edge not
  stopped at the vertex; a side read to the vertex whatever it stops
  at). It should be several rows.
- **The proof's steps** at `present_corner` ("One run through the
  vertex") are not marked as guard, type or prose.
- `docs/predicate-dimension-audit.md` names `leaves_graph` and does
  not list the quantities `SELF_INTERSECTION_COLUMN` and
  `SELF_INTERSECTION_GRAPH` gained (the lane was not to touch `docs/`).

## What is needed

The items above, as one change with no behaviour in it: the 14 mutants
of PR 7320's body red on the same or finer rows afterwards.

## Re-measured 2026-12-17 on `bf4bee2c0d` (`embedchart/p2-triage`)

Shape only, not re-measured: structure items with no behaviour.

## Read 2026-12-26 (nothing run)

Which items still hold on current main (`crates/topo/src/injective.rs`):
- **Moved.** The branch quoted above is gone. `graph_read` now asks
  `th.corner.on == OnShared::Run || th.stops || !(l.leaves == Leaves::Face || horn)`,
  with a comment at the branch on when the two edges are one run. `Corner::run`
  is now `Corner::on`, an `OnShared`.
- **Still so.** `Leaves::Undecided` and `Leaves::Reflex` are still told apart
  by separate comparisons in that block (`horn` asks for `Undecided`, the error
  arm for `Reflex`), not by one `match`. `leaves_graph` still wraps `leaving`
  for `present_wall` alone, its only call site. `RunOn`, `RunEnd`,
  `Curved::run`, `On::run` and `Graph::run` (now a `GraphRun`) all remain.
- `docs/predicate-dimension-audit.md` still names `leaves_graph`. It has rows
  for `self_intersection_column` and `self_intersection_graph`; whether they
  list the quantities this row says were gained was not compared.

Not looked at: the mutants, and the proof's steps at `present_corner`.
