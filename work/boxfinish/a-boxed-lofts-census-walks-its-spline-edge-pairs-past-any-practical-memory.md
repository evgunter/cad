---
id: a-boxed-lofts-census-walks-its-spline-edge-pairs-past-any-practical-memory
kind: issue
title: The census between two copies of a boxed loft walks its spline-edge pairs at Sym<Interval> past any practical time and memory
status: closed
opened: 2026-12-22
priority: P1
cost: H
branch: boxfinish/boxed-loft-census-walk
pr: 9750
closed: 2026-12-22
---

Found by the switch's deletion (`delete-the-box-scalar-sweep-leaf-switch`, measured on
`boxfinish/delete-sweep-leaf-switch`), which waits on it. The defect is
main's today: the switch hid it.

**The document.** `eval10_section_reads_the_nominal::square_loft_doc(0.5)`,
its section's variable boxed `± 0.01` m, and two placements of the loft in
one place (`fixture::place` twice), whose world copies a `⊔` gathers.
Evaluated at `Sym<Interval>` (`fixture::in_session`).

**What happens.** The `⊔`'s census walks pairs of the copies' curved
edges and memory climbs until the process is killed.

| tree | what runs the census | seen |
|---|---|---|
| deletion | evaluating the document (the `⊔`'s own door) | 7.1 GB at 45 s, still climbing, killed |
| main `325afd1c27` | evaluating it returns; `product_recorded` then reads the census | 4.3 GB at 30 s, still climbing, killed |

The stack, the same on both from the census down: `wire_assemble` →
`finish_assembled` → `census::record_at_rest` → `census_with` →
`sweep_curved_edge_edge` → `pair_curved_edge_edge` →
`curved::meetings_of` → `geom_brep::curve_pair::walk::meet`. (On main a
box scalar's `⊔` runs that gate where its first reader asks,
`topo::Replay::gate`.) It is not the loft's own finish: every sampled
stack is in the `⊔`'s census.

**The rows that hang with the deletion**, each under 1 s on main by
`.config/nextest.toml`'s notes, because neither reads the census there:
- `onehome_switch_parity_interval::a_boxed_lofts_placements_finish_at_the_walks_take`
- `onehome_switch_parity_interval::a_union_of_a_block_and_a_boxed_loft_evaluates`
  (a block 3 m off beside one copy of the loft)

(on the branch, `a_sweeps_finish_is_logged_alike_by_a_drives_two_lanes_interval`'s
`a_boxed_loft_finishes_at_its_door_and_its_placements_are_counted` and
the same union row).

**It has a wall, far off.** One pair's walk is bounded by
`geom_core::bisect::PIECE_BUDGET` (4,096 pieces). Neither run was left to
reach the end, so whether it would finish given memory is not known.

**What done is.** Both rows pass in the time a row may take, and the
census of a boxed loft's copies is read on main.

## 2026-12-22: measured and traced

The census is bounded: 68 walks, 64 of a rail against a line edge and 4 of
a rail against its copy. The first 14 took about 85 s and 7 GB; the whole,
extrapolated, about 10 minutes and 40 to 50 GB. The memory was the
session's per-node tables, filled by foot searches that prove nothing over
the box and by the coincident rails' walks, which spend `PIECE_BUDGET` at
`f64` too. With both fixed the document's `product_recorded` takes 25 s
and 0.8 GB. What is left of the class is
`a-foot-inside-a-boxed-spline-is-proved-no-nearer-than-the-boxs-width` and
`coincident-spline-copies-on-two-nets-walk-to-the-piece-budget`.

## Closed

PR 9750 at 7259fae716. The census walks a spline-edge pair as one question:
a shared run is one curve over both spans, and a crossing within the
escalation width of a run's end counts as the run's. Over a box, pieces
join only where nothing was cleared between them, and a foot not on the
point escalates. Both deletion rows pass on a merge into 6919d0f687, at
13.5 s and 7.6 s. Read by two reviewers over three passes. The census of a
boxed loft's copies is read on main.

Refusals left open, each filed:
- the walk halves its two pieces in turn, whichever reach holds the slack (CPAIR, P2);
- a bent rail's abutting spans over a box leave the walk's window undecided (CPAIR, P3);
- the foot-width row and the coincident-copies row named above.
