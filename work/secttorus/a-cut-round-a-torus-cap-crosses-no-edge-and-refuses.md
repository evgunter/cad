---
id: a-cut-round-a-torus-cap-crosses-no-edge-and-refuses
kind: issue
title: A cut or a union round the cap of a ring already cut flat refuses, since the section crosses no edge of the cap
status: open
priority: P1
cost: H
opened: 2026-12-24
---

## Finding

A ring (`tube(1, 0.3)`) less x < 0.8 leaves a cap: a disc on the torus
bounded by one closed curve. A plane at x = 0.95 meets it in a closed curve
that touches no edge, and the Boolean refuses: "a curved face meets a face
of the other solid in a closed loop interior to both".

Where the ring's seam stands decides which body comes out. Angles are in
degrees from the middle of the cap.

| Seam at | On main `a49f608ca5` | Second cut |
|---|---|---|
| 0, 15, 30 | the cap in four pieces, two of the three names tied | builds |
| 60, 90, 180, 270 | refused: its one closed edge had no naming rule | refuses |

PR 10527 gives the second line its names: the cap is one face with one
edge there. The first line stays as it is on main. The seam meets the bands'
edges round two vertices inside the cap, and a merge that took those in
would leave the same one face and lose the second cuts that build today, so
the merge holds that run back (`Body::held_cap` in
`crates/topo/src/merge_faces.rs`). The second cut at 60 to 270 was measured
at 90 (a union, a subtract and an intersect with x < 1).

So the result depends on where the seam stands, against `docs/DESIGN.md`
`[topology.conventions]` (one maximal complex). `crates/topo/README.md`
says so beside its rule on mergeable faces.

## It is no matter of the cap's outline (2026-12-26, PR 11252)

A plane near the tangent plane at a point of a torus's outer half cuts a small
oval, so nearly any face there can hold a section that crosses no edge. A cap
with a notch in its tip refuses in the same way once it is one face. The cap
x > 0.8 of a ring whose bands meet at the tube's top and bottom, cut again at
x = 1.2, builds on main where the ring's seam stands at 0 or 10 degrees, since
the section crosses the seam, and refuses at 30, 90 and 180.

Where a wall on a torus keeps a seam turns on the order of the members until
this is built: every rule that does not has to take away an edge that some
second cut starts from, or keep edges that main glues
(`work/borders/a-post-across-a-ring-caps-seam-gives-other-faces-by-tool-order.md`).

## Poses

`review-probes/ring-through-a-wall/` on the branch
`borders/ring-through-a-wall-review`: `n7 cap_again` (seams 0, 15, 90),
`n8 trim`, `endcap` and `slice` (0, 15, 30), `n2 Dflat_uover`. The door
tests are `a_ring_cut_flat_across_its_seam_is_cut_again` and
`a_ring_cut_flat_off_its_seam_is_one_face_and_a_cap`
(`crates/editor-core/tests/a_ring_through_a_wall_unites_and_names.rs`).

`work/germ/interior-loop-cut-in.md` is the same gap for other pairs of
faces, and records how the sphere's was closed: the operand is cut along
its own chart through the loop, and the pieces are glued in the output.

## Done when

- A second cut, union and intersect round the cap build with the seam at 0,
  15, 30, 60, 90, 180 and 270, and give one volume.
- The hold-back is removed: `Body::held_cap` and its unit test, the *Not
  yet* in `crates/topo/README.md`, and the four pieces that the door test
  expects. The first cut then gives one face and a cap at every seam.

## Read 2026-12-26 (nothing run)

What the sphere's cut-in would need to serve a torus, in
`topo/src/boolean/ops.rs`: the item is `SphereCutIn` (a centre and a radius),
and `apply_cut_ins` refuses a face not on a sphere ("cut-in: the face is not
on a sphere"). The crossings path tries it only for a loop the guard proves
on a sphere face, and otherwise raises `guard_refusal`. So a torus face has no
cut-in today. What follows the cut (`reenter_cut_in`, one re-entry under
`Pass::CutIn`) names no surface kind in the part I read, so the likely new
part is a chart cut for the torus. Not read: `interior_cuts`, which chooses
the cuts.
