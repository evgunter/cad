---
id: main-red-a-rigid-map-of-a-face-minted-near-eps-moves-its-base-net-off-the-image
kind: issue
title: Main red (topo slow set): a_rigid_map_moves_a_face_minted_near_eps, a moved offset face's base net is not the net's image bit for bit
status: open
opened: 2026-12-27
priority: P2
cost: E
---

`topo::all rigid_map_near_eps_approx::a_rigid_map_moves_a_face_minted_near_eps`
fails at `crates/topo/tests/rigid_map_near_eps_approx.rs:317`, at ε 1e-9:

```
d = 0.05, Vec3 { x: 1.0, y: 1.0, z: 1.0 } by 0.135: the description maps exactly
```

A rigid motion moves an offset face, and the row holds the moved description's
base net and distance to the image that the test computes, bit for bit.

- **On main** at `c1b0de8e9ad`, 2026-12-27, run alone. A lane of ONEROUND found
  it in a full topo run on PR 11815's branch, which touches nothing that it reads.
- **The cause is not known**, and nor is the commit that broke it. The last row
  on this test (`encl/the-near-eps-rigid-map-rows-are-red-at-1e-12-on-main`) was
  at another ε and is closed.
- To see: whether the moved net is wrong or is rounded another way than the
  test's own image, which a change to how a rotation is applied would do.
