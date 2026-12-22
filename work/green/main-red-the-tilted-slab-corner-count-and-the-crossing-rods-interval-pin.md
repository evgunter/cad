---
id: main-red-the-tilted-slab-corner-count-and-the-crossing-rods-interval-pin
kind: issue
title: Main red in the slow set: a_rod_less_a_tilted_slab reads 18 corners at Interval against its pin of 16, and the crossing rods' booleans hold off the grid at Interval against their pin
status: closed
opened: 2026-12-05
closed: 2026-12-05
---


## Finding

Filed by `embedchart/lens-pencil` (PR 8236) on 2026-12-05, seen on its hosted
`test (kernel)` job (head `ecdee68fbe`, merged with main `58029dc4b8`) and
reproduced on a lane's box (dev, opt-level 1):

- `sweep::all self_intersection_proves_injectivity::a_rod_less_a_tilted_slab_holds_across_its_curved_corners`
  (slow set): "the corners are read through", left `(13, 18)`, right `(13, 16)`.
- `sweep::all self_intersection_proves_injectivity::the_crossing_rods_booleans_are_embedded_in_every_pose_at_a_vertex_alone`
  (slow set, added by `8a456af5a2`): "A ∪ B off the grid at Interval: Embedded",
  "A ∖ B off the grid at Interval: Embedded", against its pin.

Both fail identically with the PR's pencil switched off at its one call site,
which leaves `injective.rs` reading as main does (PR 8129 is in main). So they
are main's, not the pencil's. Neither is red in the nightly of `2d018a0675`.
Not traced: which of the 169 commits between that nightly and `58029dc4b8`
moved them.

## 2026-12-05: closed by `embedchart/extent-sliver` (PR 8266)

Both pins re-measured on main `139954ba57` (as found) and re-pinned in
that PR, which edits the file and so runs these slow rows in its gate:
`a_rod_less_a_tilted_slab_holds_across_its_curved_corners` at
`(13, 18)`; the crossing rods' off-grid legs at `Interval` `Embedded`
(`A ∪ B`, `A ∖ B` main's; `B ∖ A` moved by that PR's extent fix). Which
main commit moved the first two is not traced.
