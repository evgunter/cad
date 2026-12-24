---
id: main-red-review-curveds-union-now-embeds-where-its-departure-pin-refuses
kind: issue
title: "Main red (slow set): review_curved's union now reads Embedded at the shared edge where its row pins a departure refusal"
status: closed
opened: 2026-12-14
closed: 2026-12-24
branch: boxfinish/review-curveds-union-embeds
priority: P2
cost: E
refs: [a-curved-cell-parted-at-the-depth-floor-leaves-its-union-refusing-departure-at-the-shared-section-edge]
---

Found by a SCALAR reviewer of PR 9245. The row fails on a clean worktree at main's `60b1bd35595`, at the default ε, and in the same way at the PR's head, so it is main's.

`sweep::all review_arm_vs_reach_probes::review_curved_unions_refuse_departure_at_the_shared_edge_past_the_depth_floor` (`crates/sweep/tests/review_arm_vs_reach_probes.rs:329`) is a slow-set row, so it needs `--ignore-default-filter`:

```
panicked at crates/sweep/tests/review_arm_vs_reach_probes.rs:336:13:
lb=0.04: A ∪ B: the solid SolidKey(1v1) refuses at the departure arm at a shared edge past the depth floor; it now reads Embedded, so re-pin it (embedded, if that is what it reads)
```

Command: `cargo nextest run --profile ci --ignore-default-filter -p sweep -E 'test(review_curved_unions_refuse_departure)'`. Not run at ε 1e-6 or 1e-12; the row skips 1e-6.

The row pins EMBED's open `a-curved-cell-parted-at-the-depth-floor-leaves-its-union-refusing-departure-at-the-shared-section-edge`. A merge on main now certifies the union `Embedded`, which may be what that row asks for. Bisect to the merge, read whether `Embedded` is the right answer, and either re-pin the row, as its message asks, and close or narrow EMBED's row, or fix the regression.

## 2026-12-15 — re-read on main `c220d095d1` (PICKUP), not taken

Hosted probes, slow set: run 49573033072 at the default ε, 49573049683 at 1e-12, 49573069458 at 1e-6.
- **`review_curved_unions_refuse_departure_at_the_shared_edge_past_the_depth_floor`** still reads `lb=0.04: A ∪ B … now reads Embedded`, at the default ε and at 1e-12.
- **The strut sibling `a_split_through_a_wrap_edges_vertex::the_strut_unions_refuse_departure_at_the_shared_edge_past_the_depth_floor`** passes at the default ε and at 1e-12. At 1e-6 it now reads `tilt -0.4, offset 9e-7: A ∪ B … Refused(Budget { stop: Depth { max_cell_depth: 40 }, a: 2v1, b: 5v3 })`: back at the depth floor, where EMBED's row has it parted.

So the two pins moved in opposite directions, and EMBED's `a-curved-cell-parted-at-the-depth-floor-leaves-its-union-refusing-departure-at-the-shared-section-edge` needs both read together. PICKUP did not take this: it needs a bisect and a judgment of the support search's reach, which is EMBED's and EMBEDWALK's.

## 2026-12-16 — re-read with the gate's ask logged (EMBEDWALK `curved-remeasure`)

On main `3ca3f2c139` (hosted probe runs 49874311384 at the default
ε, 49874426253 at 1e-9, 49874476301 at 1e-12, 49874379425 at 1e-6),
the review pin's 5 asks all read `Embedded` at the default ε, 1e-9
and 1e-12, and the pin fails as above. At 1e-6 it asks nothing. The
strut pin passes at all four ε, 1e-6 included: 18 `Embedded` and 6
`Departure` at Cylinder `2v1` / Plane `5v3`. Its 1e-6 `Budget(Depth)`
of 2026-12-15 did not recur. Nothing in `review_curved` itself refuses
at the old floor pair. The witness's own budget refusals are now
elsewhere, on EMBEDWALK's
`curved-witnesses-refuse-budget-with-their-curved-cell-whole-or-unpresented`.

## Closed

`Embedded` is the right answer, checked on main `1efd3f66b6`: both boss lengths,
`A ∪ B` and `B ∪ A`, are one solid each, at the closed-form volume, and embedded,
at ε 1e-9 and 1e-12. The boss's bottom edge dips `2.5e-8` into the disc beside
the shared corner and crosses out of it `1e-4` along; past that the two faces
part at `1e-3` rad and go on parting.

The pin is now
`review_curved_unions_are_one_embedded_solid_past_the_shared_corner`, which
holds the solid's count, its volume and the verdict. `each_solid_refuses_departure`
had no other caller and is gone. **Not bisected:** which merge moved it is not
known. EMBED's PR 9703 closed the row that the old pin was for, and found its own
measure not to be the cause.
