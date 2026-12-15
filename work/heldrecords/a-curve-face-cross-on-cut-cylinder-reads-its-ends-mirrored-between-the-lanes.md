---
id: a-curve-face-cross-on-cut-cylinder-reads-its-ends-mirrored-between-the-lanes
kind: issue
title: A curve-face cross on cut_cylinder reads its ends mirrored between the f64 witness and the Interval replay, so the parity pin stays red
status: open
opened: 2026-12-14
priority: P1
cost: M
---

Filed by `heldrecords/one-foot-parity` (2026-12-14). It is the residue
of `the-one-foot-bracket-is-proved-at-the-replay-alone-so-cut-cylinders-vectors-part`
once the one foot's search is off the log (ledger row F55).

## What

`crates/editor-core/tests/witness_premises_rows.rs`
`a_point_replay_states_the_witnesss_vector_on_curved_documents` stays
pinned to stop on `["cup"]`, and this row holds it red on
`cut_cylinder`. The merge that moved it is #9203
(`scalar/one-foot-on-a-carrier`, merge `7e6ff5b634`).

With F55, every predicate count of `cut_cylinder`'s row 2 is equal
(4385 verdicts in each lane). The two vectors differ in one block of
four, indices 3180–3183:

| index | `f64` witness | `Interval` replay |
|---|---|---|
| 3180 | `curve_face_end_run_at` Negative | Positive |
| 3181 | `curve_face_end_run_at` Negative | Positive |
| 3182 | `curve_pair_span_end_side` Negative | Positive |
| 3183 | `curve_pair_span_end_side` Positive | Negative |

The six verdicts before it (`curve_pair_span_end_side` ×2,
`curve_face_pose_belly_graze`, `curve_face_pose_plane_parallel`,
`curve_pair_span_end_chord` ×2) and those after match. So it is one
`curve_face::cross` of an edge against a plane, whose end rule's runs
and sides read from the opposite side of the plane.

**Where.** Tier 3's check 7 → `topo::region::walk` → `read_path`
(`Path::Single`, `parallel = false`, forward and back) → `offer` →
`landings` → `curve_pair::on_surface::co_surface` → `curve_face::cross`
→ `place` → `carrier_distance::run_on` → `run_within`, on the face's
edge `(0, π)`, the query's chart `u ≈ 4.368`. The run read is
`(0, 4.368…)`, its middle `2.184…`, `|dist| = 0.4089…` in both lanes.

**What is equal across the lanes.** The plane is the ruling leg
through the query foot, normal `(0.9413, −0.3376, 0)` in both lanes to
about 1e-14; its two legs (forward, back) differ only in `u_ref = ±z`.
The query foot differs by about 1e-14: chart `uv` `(4.368004894237396,
1.9951250030080665)` at `f64` against `(4.368004894237382,
1.99512500300804)` at `Interval`, its point about 1e-13 apart in `z`.
Both are legitimate feet well inside the band. The input is the chart
point through `QueryFoot`, not the one foot's returned candidate.

**Not traced.** Instrumented, each lane makes the same sequence of
readings for this query: the same path order, forward order and signs
(− − − − + + + +). Three hypotheses remain:

1. an upstream difference in which query or edge the walk reads first,
   so the witness's block at 3180 is another query's or edge's read
   (the region walk's or the face's edge order);
2. the same cross read with its end rule mirrored (`cross`/`place`,
   which read `span.params()` and join roots to ends; the run prints
   reversed, `(4.368…, 0.0)`, in both lanes); or
3. a lane-dependent pick (PR 9322's review, untested):
   `geom/src/curves/on_carrier.rs` `held` picks between ends with
   `smaller(end.gap, best.gap)`, and `settle`'s `curve_foot_nearer` is
   a `choose` that ties on a straddle at `Interval` and decides at
   `f64`, so either could select a different foot or leg per lane.

A sign flip at equal `|dist|` against one plane says the point
evaluated lies on the other side of it, not a rounding.

**Narrowed by PR 9322's review (demonstrated).** At `78165e506`, the
first parent of #9203's merge `7e6ff5b634`, `cut_cylinder`'s row 2 is
4403 verdicts in each lane with none differing: the block arrives with
#9203. Quantizing the one foot's candidate to a `2^-40` grid in both
lanes, and also fixing its reach at `1e-11`, leaves the same four
verdicts: it is not the candidate or the reach (probed). #9203's diff is
the range to bisect within; it touches `topo/src/region.rs`,
`geom/src/curves/on_carrier.rs` (`held`, `settle`),
`topo/src/replace_face.rs` and `topo/src/validate.rs`.

**The obstacle.** The witness's `f64` log for this test also holds the
evaluations `corpus::documents()` memoizes (five repeated groups of the
same readings), which an `eprintln` in the readers cannot tell from the
one the witness vector is read from. The next trace keys the readers'
output to the verdict log's index (a `k_stats` hook in a test build) or
evaluates the one document alone with the memo off.

**Also held here (expected, not run):** `editor-core`
`the_lanes_record_alike_at_the_nominal_interval::cut_cylinder`, which
PICKUP recorded red on main with the one foot's bracket as its first
difference (PR 9309). With F55 the bracket leaves the log, and its next
difference is this block.

## Owed

The cause (1 or 2), and its fix where it lies. Then the parity pin holds
on `["cup"]` again.
