---
id: two-patches-of-a-spline-surface-that-crosses-itself-are-glued-as-one-carrier
kind: issue
title: Two patches on different sheets of a spline surface that crosses itself are glued as a continuation, though they cross
status: open
opened: 2026-12-25
priority: P2
cost: M
refs: [carrier-coincidence-is-decided-by-seven-readings]
---

The face-pair door reads two patches cut from one net as one carrier. "One carrier" is then taken to mean that the two faces share a sheet where they meet. A spline surface can cross itself, and there it does not. The pierce made the same mistake and now asks the kind first (`one_sheeted`, `crates/topo/src/boolean/vtxfac.rs`).

## Shown: the glue

`glue::decided_glue` (`crates/topo/src/boolean/glue.rs`), run once on two bodies, each one patch of the looped surface of `vtxfac_held_carrier_rows.rs` (`looped_chart`, which crosses itself on `x = 1`, `y = 0`):

| A's patch, `u` and `v` | B's patch | `stand` | Glued as |
|---|---|---|---|
| 0.1 to 0.9, 0.1 to 0.9 | 4.1 to 4.9, 0.2 to 0.8 (crosses A at a right angle) | Unread | a continuation |
| the same | 4.1 to 4.9, 0 to 1 (crosses it from end to end) | Unread | a continuation |
| the same | 0.2 to 0.8, 0.2 to 0.8 (lies in it) | Meet | a continuation, rightly |

The first two are crossings and are glued as aligned material on one surface. The glue leaves a pair that `stand` does not read to "the stage that places one face's cells on the other's", which should refuse it. **Whether it does was not run**: no boolean was driven, and no wrong body was seen.

The argument by which `stand` parts two faces (`crates/topo/src/census/one_carrier.rs`, module docs) also needs one sheet. It says that a common part has a boundary point on the carrier, which lies on one face's boundary and inside the other, and that no loop does this if each has a vertex outside and no two edges meet. Two sheets that cross share a line whose ends are on one face's boundary and inside the other, with no edge pair meeting and vertices outside. The two poses above are that shape. They read Unread and not Parted, and why was not followed, so nothing here shows that a crossing pair cannot be parted.

## By reading only

- `merge_faces::pair_continues` (`crates/topo/src/merge_faces.rs`): two faces that meet along an edge on the crossing line, each on its own sheet, are one carrier, and so a continuation across that edge.
- `census::in_overlap_closure`: for a confirmed pair on one carrier (`pair_contact` gives `Area`), a point inside either face and in the other's closure is taken to lie in the closure of their overlap. Where the pair overlaps in one place and crosses in another, the crossing is excused.

## Looked at and sound

- `census::confirm_patch` and `sweep_conformal_patches`: they read the overlap in the chart, where two sheets are two places.
- `census::curved_same_side_pairs` reads cylinders and spheres only, and `flush_pairs` planes besides. `ee_cross_backed` and `in_plane` read planes only.
- `reduce::parents_distinct_from` acts on two carriers only. `holdings::on_carrier` asks for the carrier alone.
- `wall_along_face` (census) reads a line along which the two faces are already tangent, so they do not cross there.
- The two carrier readings inside the glue's circle guard are about a tangency or a junction, whose faces are analytic.
- A cone's two nappes share the apex alone, so `stand`'s argument holds there.

## Owed

The glue, the merge and the census ask whether the kind has one sheet at a point, as the pierce does, or the door says which sheet, in the chart. `one_sheeted` is the pierce's own today, and a second reader should share it.

## Read 2026-12-26 (nothing run)

Still so on this checkout: `one_sheeted` has one caller, in `vtxfac.rs`, and `merge_faces::pair_continues` takes `held_pair_decided`'s verdict with no question about the kind.

Why the crossing poses can read Unread and not Parted, from `one_carrier::stand`: `Probe::Boundaries` parts the pair only where every edge pair was decided not to meet and every loop of either face had a vertex decided `Out` (`parted_by_boundaries`). So Unread means that at least one edge pair stopped undecided, or that some loop had no vertex decided `Out`. Which of the two happened in these poses needs a run.

It also means that nothing in `stand` guards against a wrong Parted. It never asks the kind, so a crossing pair whose edge pairs all decide and whose vertices are all outside is answered `Parted` by `Probe::Boundaries`. That is the argument the module docs give, which needs one sheet. The fix therefore has to reach `stand` as well as its readers.
