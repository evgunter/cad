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

It is no matter of the cap's outline. A plane near the tangent plane at a
point of a torus's outer half cuts a small oval, so nearly any face there can
hold a section that crosses no edge. A cap with a notch in its tip refuses in
the same way once it is one face (found by the review of PR 11252).

So the merge leaves the cuts that authors wrote on a wall on a torus
(`Body::held_cuts` in `crates/topo/src/merge_faces.rs`), the edge between a
tube's two bands for one, and a second cut starts from them. The ring's opened
seam goes. It is against `docs/DESIGN.md` `[topology.conventions]` (one maximal
complex), since such a wall may not wind. `crates/topo/README.md`,
`[topo.seams]`, says so as a *Not yet*.

## Poses

`review-probes/ring-through-a-wall/` on the branch
`borders/ring-through-a-wall-review`: `n7 cap_again` (seams 0, 15, 90),
`n8 trim`, `endcap` and `slice` (0, 15, 30), `n2 Dflat_uover`. The door
test is
`a_ring_cut_flat_has_one_cap_wherever_its_seam_stood_and_is_cut_again`
(`crates/editor-core/tests/a_ring_through_a_wall_unites_and_names.rs`).

`work/germ/interior-loop-cut-in.md` is the same gap for other pairs of
faces, and records how the sphere's was closed: the operand is cut along
its own chart through the loop, and the pieces are glued in the output.

## Done when

- A cut, union and intersect round a cap that is **one face with one edge**
  build with the ring's seam at 0, 15, 30, 60, 90, 180 and 270, and give one
  volume.
- The hold-back is taken out: the torus's arm of `Body::held_cuts` in
  `crates/topo/src/merge_faces.rs`, with `MergeCoplanarError::CutOnATorus` and
  the unit test
  `a_wall_on_a_torus_keeps_its_authors_cuts_and_one_on_a_cylinder_does_not`;
  the *Not yet* on a torus in `crates/topo/README.md`; and the three faces that
  `a_ring_cut_flat_has_one_cap_wherever_its_seam_stood_and_is_cut_again`
  expects, which become two.
