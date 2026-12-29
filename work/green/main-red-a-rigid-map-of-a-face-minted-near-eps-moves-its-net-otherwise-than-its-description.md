---
id: main-red-a-rigid-map-of-a-face-minted-near-eps-moves-its-net-otherwise-than-its-description
kind: issue
title: Main red (slow set): a_rigid_map_moves_a_face_minted_near_eps, the moved face's base is not bit for bit the net its description maps to
status: open
opened: 2026-12-27
priority: P2
cost: E
---

`crates/topo/tests/rigid_map_near_eps_approx.rs`, `a_rigid_map_moves_a_face_minted_near_eps`
(slow set), panics at `:317` at the default ε:

```
d = 0.05, Vec3 { x: 1.0, y: 1.0, z: 1.0 } by 0.135: the description maps exactly
```

Red on main at `bc19e36a7bc` and on that main with PRs 11757, 11784, 11811 and 11826 merged in
(2026-12-27), at opt-level 1, in 0.5 s. The assertion holds the base net and the distance of the face
that `topo::transform_rigid` moved, bit for bit, against the row's own image of the description. Which
of the two parts, and since which merge, was not looked for.

`work/encl/the-near-eps-rigid-map-rows-are-red-at-1e-12-on-main.md` (closed) is on the same test and
another failure: there no image was re-fitted at 1e-12.

```
cargo nextest run -p topo --test all --ignore-default-filter \
  -E 'test(a_rigid_map_moves_a_face_minted_near_eps)'
```
