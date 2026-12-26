---
id: main-red-pr-9015-moves-the-wide-barred-walls-mesh-goldens
kind: issue
title: main red: PR 9015 moved wide_barred_wall's two d9 mesh digests and did not re-pin them
status: closed
opened: 2026-12-20
priority: P1
cost: E
refs: [9015]
branch: oneround/main-reds
closed: 2026-12-22
---

## Finding

Found by EMBED (lane collapsed-side, measuring the waiting tests of PR 9654).

Both rows of `crates/mesh/tests/d9_mesh_goldens.rs` are red on main. They are in the slow set
(`.config/nextest.toml`'s `ci` filter), so only the nightly runs them:
- `every_corpus_body_meshes_to_its_committed_digest`;
- `the_corpus_digests_the_same_bytes_at_one_and_four_threads`.

Each names one body, `wide_barred_wall`, the pipe with a bar of half-width 0.6 through it
(`common::rowless::walls`), at both of its δ:

```
the mesh moved for 2 of 46 body/δ pairs at eps=0.000000001:
  wide_barred_wall at delta=0.1: 1db3e932f2c5847b, committed e64a491b7fc78d4b
  wide_barred_wall at delta=0.01: e7b09df8c2108a33, committed 152e959438226fad
```

## Measured

- **Hosted.** The nightly of 2026-12-20 (run 50585610945, main `3cee88e99a`) has both rows
  red with these digests at ε default (job 156118813362), 1e-6 (156118813372) and 1e-12
  (156118813380). So does the nightly of 2026-12-19 (run 50448586029, `819bd42a26`).
- The nightly of 2026-12-16 (run 49857756573, `2370d1df84`) has the rows red on other bodies
  (`work/tesslane/main-red-the-plane-chart-frame-moves-three-slow-digest-pins.md`), with no
  `wide_barred_wall` line. The 12-17 and 12-18 nightlies' job logs could not be fetched.
- **Locally, at main `984fda1259`.** The same two digests at the dev profile (opt 0) and
  in the base of PR 9654. So the move is no opt-level artefact.
- **Which merge.** `git bisect --first-parent 819bd42a26 2370d1df84` on the first row, a
  commit counted bad only where `wide_barred_wall` is named. The first bad commit is
  **PR 9015** (`oneround/line-foot`, merge `01aaf811fc`), whose parent `ae3e141ad4` is
  clean. PR 9015 re-reads a line against a quadric and a ray's crossings from the line's
  datum (`crates/geom-brep/src/curve_face/line_quadric.rs`, `curve_face/pose.rs`,
  `curve_pair/pose.rs`, `crates/topo/src/solid_contain.rs`). The barred wall's bar is
  plane-faced across a cylinder, the one corpus body of that shape.

## Not measured

Whether the mesh moved by a rounding ≪ ε, so a re-pin is the fix, or by more. The
header of `d9_mesh_goldens.rs` notes that at δ 0.1 this body's cylinder faces take ten
points, so a point a few ulps away moves the digest. Compare the two meshes'
positions at `ae3e141ad4` and `01aaf811fc` before re-pinning, and say in the re-pin
what moved, as the header does for its other bodies.

## Reproduce

`cargo nextest run -p mesh --test all --run-ignored all -E 'test(/d9_mesh_goldens::/)'`

