---
id: a-needle-funnel-cut-at-its-apex-runs-out-of-pairs-between-a-cone-stuck-at-an-edge-and-a-plane-local-beside-the-apex
kind: issue
title: A needle funnel cut at its apex runs out of cell pairs: its cone stuck at an edge against the cut plane read Local within 2e-7 of the apex
status: closed
opened: 2026-12-08
priority: P1
cost: M
closed: 2026-12-15
---


## Finding

From `embedcone/apex-remeasure` (2026-12-08), re-measuring
`a-cone-cell-near-two-shared-rulings-at-a-tiny-end-reads-local-at-zero-ofs-last-arm`
on main `40a4c3e886` with the verdict door asked of every finished body
and printed (`origin/embedcone/apex-remeasure-measure`,
`measure/embedcone-apex/a2.sum`, hosted `probe.yml` run `48229118607`).

`mesh::all reach_probes::a_needle_funnel_cut_at_its_apex_meshes_at_every_delta`
(that row's fifth sighting, then `…_refuses_typed`) no longer reaches
`zero_of`. Of its 20 asks, 16 are `Embedded` and 4 (one per δ, the same
body) refuse `Budget { stop: Pairs { max_cell_pairs: 65536 }, a: 1v3, b: 5v1 }`
at 39,908 discharged / 1 refused / 65,531 splits, 44 s each, f64:

- the last pair, depth 29, across edge `6v3`, apex vertex `4v3` in reach;
- cone `1v3`, cell `u ∈ (5.396928, 5.397311)`, `v ∈ (9.94e-6, 4.05e-5)`,
  presented `Structural(Edge(2))` (`present`'s stuck reading of its edge
  2, not `zero_of`);
- plane `5v1`, cell `u ∈ (−2.1e-7, 2.1e-7)`, `v ∈ (−2.0e-7, 2.0e-7)`,
  presented `Local`, and not at `zero_of` (the ask's `zero_of` `Local`
  count is 0).

The plane's cell is within `2e-7` of the apex in its chart and still
`Local`; the cone's is `1e-5` from it and stuck at an edge. Neither the
cone/cone pair nor the exit the old row traced.

**Unchecked:** which of `present_plane`'s `Local` exits the plane takes;
which edge `Edge(2)` is (a ruling or the cut's section edge); whether a
smaller cell would change either (the walk ran out of pairs at depth 29,
not out of depth). The test passes on main: the gate is not asked there.

## Count

1 test, 1 body at 4 δ, f64. Cost to run: about 190 s at CI's build.

## Measured on main (2026-12-09, the budget re-measure)

This is evidence from `embedwalk/budget-refusals-on-valid-bodies-at-the-merged-gate`'s `## Measured (2026-12-09)`. The harness is main `47fbdfc848` with a log-and-pass gate ask: each finished solid that holds no record asks `clearance::embedded` at depth 40 and 65,536 pairs. It lives on `embedwalk/budget-remeasure-instrument`, which is not for merge. Each test below has at least one body refusing on the budget. Each is routed here by its family and by the refusing pair's shape (shared edges, shared vertices, nearest vertex distance); none is traced pair by pair.

These are this row's two funnel bodies. They still refuse `Budget(Pairs)` Cone/Plane in `mesh`.

- `mesh` `reach_probes::a_needle_funnel_cut_at_its_apex_meshes_at_every_delta`: Pairs Cone/Plane
- `mesh` `reach_probes::the_unit_funnel_cut_near_its_apex_meshes_at_every_delta`: Pairs Cone/Plane

## Not moved by a split's named axis (2026-12-10, PR 8901)

On the apex lane's measure tree with the named axis (run 48529624042), the
body's four asks still refuse `Budget(Pairs)` at 274,352 splits in all, the
same as before (48529327363). None of its splits took a named axis: its
`Local` is not `zero_of`'s.


## Not moved by a rate-named axis (2026-12-10, embedcone/rate-axis, a candidate not merged)

On main's tree with the gate harness (before 48558087217, after
48565835657 and 48569035844), the needle funnel's four asks still refuse
`Budget(Pairs)` Cone/Plane at 273,760 splits in all, identical before
and after, and the unit funnel's six at 502,074; no split of either took
a named axis (`named=0`). Traced (run 48566189666, every
`Unpresented::Local(None)` counted by line): of each refusing ask's
131,293 `Local` exits, 131,182 are `graph` in `present_curved_as` —
`graph_read` reads the curve as a graph over neither column axis in the
cone's cell — and 81 and 30 two others. The cone is never presented, so
no departure is read and no rate straddles.

## Traced on main with the per-cell floor (2026-12-11, embedcone/apex-funnel)

Main `80588231f1`, the gate-log harness, hosted `probe.yml`, slow set, f64
(runs: default 48746968381, 48753489983; 1e-6 48747253611, 48753510303;
1e-12 48747543428, 48753531241). Refused asks / asks:

| body | default | 1e-6 | 1e-12 |
|---|---|---|---|
| needle funnel | 4/20, `Pairs` cone `1v3` / plane `5v1` | 8/12: those 4 and 4 on `3v1`/`4v3` | 4/20 |
| unit funnel | 6/84, `Pairs` `1v3`/`5v1` | 12/78: those 6 and 6 on `3v1`/`4v3` | 6/84 |
| sweep `a_needle_cone_cut_off_its_apex_lands_its_closed_forms` | 2/18: `Pairs` `2v1`/`4v3`, `Sliver` `1v3`/`5v1` | 1/18 `Sliver` | 14/17 `Pairs` |

**The exit is the plane's, not the cone's.** Trace trees
`embedcone/apex-funnel-t2-*` (runs 48752567602, 48752591876) count each
`Local` exit by line and each `None` of `graph_read`; `-t3-*` (runs
48828731325, 48828737430) count each split by its arm, shared cell,
refining side and the two cells' size ratio, and each `runs` failure by
its cause. In each refusing funnel ask:

- `present_curved_as` fails on both column axes about 65,600 times, each time
  at `graph_read`'s first step: `runs` returns none because the edge is a
  **closed curve wholly within the cell's columns** (`runs-closed-flat`
  131,080 of 131,080 on the needle funnel's ask; the same on the unit
  funnel's). The face is the plane `5v1`, the section's ellipse disc, whose
  whole boundary lies in its cell. At `h = 10⁻⁵` on the needle funnel the
  disc is about `4·10⁻⁷` across, its root window.
- Every certify split is `Departure` across the shared edge, refining the
  **plane's side** (`Second`). In it, the cone's cell is 10 to 10⁵ times the
  plane's in diameter (log₁₀ ratio 1 to 5; 43,709 of 65,531 at 100×).
- `split_by` leans to the refining side only within `LEAN = 2` of the larger
  cell (`clearance.rs`, `leaned`), so every split halves the cone. The
  plane's cell is never halved, and its reading cannot change. The walk
  halves the cone until the pair budget runs out.

So the brief's reading (the cone never presented) was the count of the
plane's exits. The cut needle cone's `2v1`/`4v3` `Pairs` legs are the same
shape (`runs-closed-flat` 91,076, refining `Second`).

**Where the fix lies.** The choice of which cell to halve is the walk's
(`crates/topo/src/clearance.rs`, EMBEDWALK's ground). A side whose reading
fails because its cell holds its face's whole closed boundary needs no
partner halved, so the lean bound starves the only side that can help.
Filed as `work/embedwalk/a-cell-holding-its-faces-whole-closed-boundary-is-never-halved-past-the-lean-bound.md`.
No arm in `injective.rs` reads this cell: a cell with a closed boundary on
both sides of the shared edge has no graph presentation at any reading,
so the fix is in the walk, not in the certificate.

- 2026-12-11 — (lane `embedcone/apex-funnel`) **Traced:** the refusing
  pair's `Local` is the plane's ellipse disc held whole in its cell; the
  lean bound sends every split to the cone. **Left:** the walk's lean
  (EMBEDWALK row above).

## Parked (2026-12-11, EMBEDCONE orchestrator)

Parked on EMBEDWALK's `a-cell-holding-its-faces-whole-closed-boundary-is-never-halved-past-the-lean-bound` (P1): the funnels refuse because the walk never halves the plane's disc cell past `LEAN`, which is the walk's choice (`clearance.rs`), not the certificate's. Re-measure both funnels when that row lands.

## Closed (2026-12-15, EMBEDWALK lane `embedwalk/funnel-rest`)

The trigger fired. EMBEDWALK's lean row closed after PR 9027 (`Refine::disc`)
and `embedwalk/funnel-rest`. Both funnels were re-measured with the
gate-log harness on `embedwalk/funnel-rest`'s head (main `2bc8597ba0`
plus that PR's split-axis change):

| ε | refused asks | run |
|---|---|---|
| default | 0 of 168 (needle 30, unit 138) | 49719157099 |
| `1e-12` | 0 of 168 | 49719168240 |
| `1e-6` | unit funnel 0 of 127; needle funnel 13 of 14 before the 3,000 s cap | 49704862461 |

The `1e-6` needle refusals are a cut where the funnel is a few bands
across. No split choice moves them. They are traced on
`a-pair-no-halving-can-sign-is-typed-stuck-before-the-pair-budget`,
dated section of 2026-12-15.
