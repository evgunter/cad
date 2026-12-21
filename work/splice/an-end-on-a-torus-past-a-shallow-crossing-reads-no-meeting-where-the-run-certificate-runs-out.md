---
id: an-end-on-a-torus-past-a-shallow-crossing-reads-no-meeting-where-the-run-certificate-runs-out
kind: issue
title: an arc whose end stands on a torus past a shallow crossing reads no meeting where the run certificate runs out of its budget
status: open
opened: 2026-12-17
priority: P0
cost: M
refs: [9508]
---


Filed by SPLICE lane I, 2026-12-17. It comes from the 864-arc battery of `a-conic-arc-starting-on-a-torus-beside-a-crossing-reads-no-meeting`; the battery is `analysis/oneround/conic-distance-walk/cdw_edge_pos.rs` on `oneround/conic-distance-walk-wip-alt-probe`. It is the same C5 violation as that row, which PR 9508 closed on the rest.

## The finding

C5's end rule (`crates/geom-brep/src/curve_pair/span.rs`, "The end rule", `Span::place_root`) is read by `curve_face::cross::place_past` for a located root. That is a crossing the walk located and whose place its slack meter refused, over a window wholly past a span end.

The reading certifies a run with `carrier_distance::run_within`. Where the run is long beside the torus's reach, `run_within` runs out of `RUN_BUDGET` (64 pieces) and answers `false`. The root and both ends of its slack then read `Past`, and the arc answers **0 meetings** at an end that stands on the surface. C5 owes that end a meeting, or a refusal.

The instances:

- **The battery** (PR 9508's head): 13 of its 98 rows. All are ε 1e-12, the crossing 1e-5 m (1e7 ε) before the start, on R 100 / r 0.01 and R 300 / r 299.99. By `f64` sampling (2000 points) the run stays within ε of the torus. On these two tori the reach is about 0.01 m, so the curl term is about 100 m⁻¹. Holding `curl·ℓ²/2` under 1e-12 then needs pieces about 1.4e-7 m long, around 140 pieces of bisection over a 1e-5 m run.
- **PR 9508's second reviewer (R2)**: the PR's own `near_villarceau` fixture in `curve_face::slack_end_rows`, at ε 1e-9: R 100 / r 0.01, the radius off by −1e-7. Arcs starting 3e-4, 1e-3 and 1e-2 m past either crossing stand 3e-13 to 1e-11 m off the surface. `run_on` fails on RUN_BUDGET and the answer is 0 meetings. So at ε 1e-9 the threshold is about 3e-4 m; this is not an ε 1e-12 effect alone.
- **PR 9508's first reviewer (R1)**: 28 more at ε 1e-12, on the R 100 / r 0.01 and R 400 / r 0.5 Villarceau circles, the start 1e-4 m past the crossing.
- **R2, in the delta review**: a fat torus too. On R 1 / r 0.25 at ε 1e-9 (the same `near_villarceau` fixture), the arc meets at its start up to about 4e-4 m past the crossing and gives 0 meetings from about 1.2e-3 m past. The threshold is set by the run's length against the budget and the curl. A thin torus brings it in closer, but it is there on every torus.

## The fail-loud gap

`run_within` answers two values. `true` is a certificate. `false` means either "a point of the run is decided off the surface" or "the run was not certified within the budget", and its own doc says so. The end rule reads `false` as "not joined", so a run it could not certify reads as a root past the span: a quiet "no meeting" where the reader could not decide. That two-valued answer is where this row's answers stop failing loud.

## What would close it

- **(a) A larger budget, or a tighter piece bound**, that certifies these runs. It is to be done with its cost measured: every end reading pays for the budget on runs that are not on the surface. On the battery, `RUN_BUDGET = 1024` (an experiment, not landed) answers 12 of the 13 with the start's meeting, and 1 of the 17 gap-band rows too. A larger budget moves the threshold; it does not remove it.
- **(b) A three-valued run reading (on / off / not certified)** that refuses typed where the run is not certified. This is the C5 fix, the fail-loud reading. It also moves the 17 gap-band rows the parent row left open: arcs whose start lies in the band's gap, where whether "a stretch holding no meeting escalates" applies is unsettled. That makes (b) a possible design question. It is not decided here; if it is chosen, it goes to Ev as an `[ev]` fork first.

## Where it stands (PR 9591)

**The P0 half is closed by PR 9591** (`oneround/conic-distance-walk`), on the ConicTorus and ConicQuadric doors, by (b). There `run_within` reads three ways: on, off, or not certified (`carrier_distance::RunReading`). `cross::place_by_runs` places a root twice, a run not certified read once as not joined and once as joined. Where the two places differ, the door refuses typed.

On the 864-arc battery, the 13 rows that answered 0 meetings at a start on the surface now refuse, and no row answers 0 meetings there. `curve_face::slack_end_rows::a_root_beside_the_start_meets_there_or_refuses` holds R2's `near_villarceau` arcs, 1e-4 to 1e-2 m past the crossing, to a meeting or a refusal, judged by the exact oracle's distance.

**The gap-band half is still open.** A run whose end the band reads in its gap is still read off, as the two-valued reading read it (the comment at that arm of `carrier_distance::run_within_reading` names this issue). So the 17 gap-band rows keep main's answer. Whether such an end is owed a meeting, a refusal or neither is the open question in "What would close it" (b).

## A stacking instance on the plane door (2026-12-21)

The `one-owner-of-an-end` unit (PR 9688) makes a joined root its end's on every door. On the plane door the run reading is still two-valued, so a vertex decided on the object, with its carrier's end in the band's gap, is handed its joined root and the refusal moves downstream. One fixture shows it: `sweep`'s `bisector_nodes::a_rim_near_a_node_answers_alike_in_either_operand_order`, pose *the rim's vertex* (`B` through), one zero off the node. On main all six cells escalate `Crossing(OnEdge)` on `curve_pair_span_end_chord`. On the branch all six, in both operand orders, end `BooleanError::Join` on the minted chord's description: `DescriptionUncertified { edge: Minted, error: Escalated { check: EndpointStart } }`, predicate `carrier_endpoint_start`, margin `1.00000016e-9` (`A` first) and `1.00000003e-9` (`B` first) against zero `1e-9`.

The refusal surfaces where the join certifies a minted chord, not at the reader. It stands `Aborts`, the class of `work/embedcorner/a-cap-ten-zeros-off-a-node-aborts-at-the-join.md`. The typed refusal at the reader is owed by this row's gap-band half: a run the reading cannot certify, read three ways as on the ConicTorus and ConicQuadric doors. The fixture's pin names that cell (`stacked_at_the_join`) and moves when the gap-band half lands.

