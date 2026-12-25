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

So the merge holds such a cap back (`Body::held_cap` in
`crates/topo/src/merge_faces.rs`): it keeps the edge between the tube's two
bands, which a second cut then starts from, and loses the ring's seam. That
is by the cap's shape, so it is two faces wherever the ring's seam stood and
in every order of tools, and a second cut builds at every angle. Before
2026-12-25 it built only with the seam within 30 degrees of the cap's middle.

It is against `docs/DESIGN.md` `[topology.conventions]` (one maximal complex)
all the same, since the cap does not wind. `crates/topo/README.md`,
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
- The hold-back is taken out: `Body::held_cap`, `Cap` and the cap's arm of
  `Body::held_cuts` in `crates/topo/src/merge_faces.rs`, with
  `MergeCoplanarError::CapWithNoVertex` and the unit test
  `a_torus_cap_is_held_back_and_a_torus_corner_is_not`; the *Not yet* on a
  torus's cap in `crates/topo/README.md`; and the three faces that
  `a_ring_cut_flat_has_one_cap_wherever_its_seam_stood_and_is_cut_again`
  expects, which become two.
