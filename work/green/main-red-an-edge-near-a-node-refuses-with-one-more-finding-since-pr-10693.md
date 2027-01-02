---
id: main-red-an-edge-near-a-node-refuses-with-one-more-finding-since-pr-10693
kind: issue
title: Main red: an edge near a node refuses with a turn left undecided beside its narrow lune, since PR 10693
status: closed
opened: 2026-12-24
priority: P2
cost: E
branch: oneround/a-tied-pairs-turn
closed: 2026-12-26
pr: 11635
---

`sweep::all bisector_nodes::an_edge_near_a_node_crosses_through_the_bisector_planes`
fails at ε 1e-9 at `A's cap δ = 3e-7, direct (A, B), ∪`: "the cap's lune,
narrower than the zero, got `Err(ResultInvalid { .. })`". First seen in the
slow set of PR 10298's hosted run on `272340248166`, whose merge base is
`fddb81423c5`; the run on its merge with `259ccde7793` passed it.

**The body still refuses, typed.** The findings are the four
`TiedVertexUnread { cause: Narrow(Zero) }` that the row expects and one more:
`LoopTurnUndecided { why: Together([Edge(..), Edge(..)]) }`, margin `4.5e-14`,
on the two edges of one of those ties. The row's predicate `narrow`
(`crates/sweep/tests/bisector_nodes.rs`) admits no such finding.

**Cause, read and not run.** `why: Together(..)` came with PR 10693 (check 6
refuses a loop whose turn it cannot read), merged between the two bases. It has
not been run on a bare main yet, and PR 10298's own change, to the interior-loop
guard, writes no such finding.

**Done when** the row passes on main: `narrow` admits a turn left undecided by
exactly a tied pair of the same result, or check 6 leaves that turn to the tie
that already refuses it, whichever its owner finds right.

## Closed (2026-12-26)

By the first of the two: the rows' `narrow` admits a turn left undecided by
exactly a tied pair of the same result, as it admits that pair's
`LoopSelfMeetingUndecided`. Check 6 is left as it is: `topo` pins that both
findings stand where two edges stand together
(`planar_turn_rows`, `a_slit_on_a_spline_is_refused_at_its_tips_too`).

A second row was red by it, at ε 1e-6 alone:
`bisector_nodes::a_single_cap_just_past_the_band_builds_as_the_parting_leaves_it`,
at `A's cap δ = 1e-4, direct (A, B), ∪`, on main `dca04290bb` and on `4933959796`. It shares the
predicate, and is cured with it.
