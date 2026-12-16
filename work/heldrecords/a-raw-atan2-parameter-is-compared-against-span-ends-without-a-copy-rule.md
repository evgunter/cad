---
id: a-raw-atan2-parameter-is-compared-against-span-ends-without-a-copy-rule
kind: issue
title: Sites that compare an atan2 parameter with a span's ends, with no rename, were not searched by PR 9336's copy sweep
status: open
opened: 2026-12-16
priority: P3
cost: E
---


Filed by `heldrecords/mirrored-cross` (PR 9336, fix pass 1). It is the
blind spot that PR's copy sweep disclosed, which its review asked to be
filed.

## What

PR 9336 swept for readers that form an extent off a parameter's copy named
about a reference, by the renames: `Period::near`, `branch_near`,
`Span::branch`, `Azimuth::near`, `above` / `at_or_above`. A parameter read
straight off `atan2` (or an `Azimuth`'s principal value) and compared with
a span's ends, with no rename, matches none of those patterns. Its copy is
then the principal window's, and it can lie a turn from the span's naming.

The review's reading list, each to be classified:
- `crates/geom-brep/src/curve_face/pose.rs` `reaches` (a graze's reach
  against the span);
- `crates/geom-brep/src/half_angle.rs` (the roots reported about the
  middle, and the readers of the window around them, ~lines 879-922);
- `crates/geom-brep/src/curve_face.rs` (`period.at_or_above(hi, t0) -
  turn`, ~line 531);
- `crates/geom-brep/src/curve_face/circle_roots.rs` (the harmonic roots);
- `crates/geom-brep/src/curve_face/conic_quadric.rs` `near_mid`.

## Owed

For each site: either the parameter is named before it meets an end (cite
the rename), or a probe at the middle's antipode and at each end, at
`f64` and at `Interval`, shows that no lane parts.
