---
id: the-spline-census-lofted-cylinder-and-brick-union-builds-but-reads-a-bracket-wider-than-its-band
kind: issue
title: spline_subtract_intersect_census: with the plane lane on the climb, the lofted cylinder's union with a brick across its wall builds, and its volume bracket (7.59e-6) is wider than the census band (6.35e-6) at RESOLUTION 1e-6
status: open
opened: 2026-12-10
priority: P1
cost: M
---

Filed by SSIEDGE's `ssiedge/plane-lane-climb`, whose change moves this
row: the plane × NURBS lane now images the wall as the pcurve mint's
climb (`edge_nurbs::general_chart_image`), so the brick's planes' chords
across the lofted cylinder's wall certify at rest where the degree-1
image refused them.

## Measured

Hosted `probe.yml` on the branch's first head (`a2b0bbe99b`), sweep slow
set, default ε, 1049 s:

`spline_subtract_intersect_census::every_op_of_a_spline_operand_refuses_typed_or_builds_right`
panics in `common::op_census::measure`:
`lofted cylinder × a brick across the wall / B∪O: the result: V = 6.348314746748191 ± 7.587874746602571e-6, a bracket wider than its band 6.348314746748191e-6`.

The census stops at its first panic, so the other five ops of that cell,
and every later cell, are unread on the branch.

## The question

The body builds; what fails is the census's measure: its bracket at
`op_census::RESOLUTION` (1e-6, documented as the width at which every
reading lies within `band`) is 1.2 times the band on this new body.
Either the resolution's claim is re-derived for the bodies the census
now builds (a finer `RESOLUTION`, at a cost to every census row), or the
trimmed faces this union mints (degree-5 `General` rows of up to 257
feet on the wall) read wider than they should, which is the quadrature
lane's. Nobody has measured which.

The branch does not merge with this red (PR body).
