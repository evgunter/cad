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
about a reference, by the renames: `Period::near`, `turn_near`,
`Span::turn_about_middle`, `Azimuth::near`, `above` / `at_or_above`. A parameter read
straight off `atan2` (or an `Azimuth`'s principal value) and compared with
a span's ends, with no rename, matches none of those patterns. Its copy is
then the principal window's, and it can lie a turn from the span's naming.

The review's reading list, each to be classified:
- `crates/geom-brep/src/curve_face/pose.rs` `reaches` (a graze's reach
  against the span);
- `crates/geom-brep/src/half_angle.rs` (the roots reported about the
  middle, and the readers of the window around them, ~lines 879-922);

- `crates/geom-brep/src/curve_face/circle_roots.rs` (the harmonic roots);
- `crates/geom-brep/src/curve_face/conic_quadric.rs` `near_mid`.

**The `at_or_above` hits are matched by PR 9336's sweep**, not this
blind spot. Their dispositions:
- **`curve_face.rs` ~531** (`period.at_or_above(hi, t0) - turn`): the
  window's copies are walked from the first one whose end reaches the
  span, one period on at a time, and "a copy one period short of the
  span is read too". So both namings at the cut are read. Not this class.
- **`pair_section.rs` ~2614**: a periodic spline component's span is
  named on its loop's base turn. The extent is a whole turn,
  `(at, at + turn)`, the same arc on either copy, and the base turn is
  where the clamped view is cut. Not this class.
- **`pair_section.rs` ~4165** (`within_span`): a site is read in the turn
  at or above the span's start, a window cut at an end, the end rule's
  pattern. Its straddle at the start is pinned
  (`section_site_in_span_past_straddle`). Not this class.
- **`chart_singularity.rs` ~714** (`foot`): a foot's parameter is
  brought into `[from, from + τ)` about its own seed, so the tie is at
  the foot itself, and a point a hair behind reads `from` (documented
  there). It names a point, not an extent off a span. Not this class.

## Owed

For each site: either the parameter is named before it meets an end (cite
the rename), or a probe at the middle's antipode and at each end, at
`f64` and at `Interval`, shows that no lane parts.
