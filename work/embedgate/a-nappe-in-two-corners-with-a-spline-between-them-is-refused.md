---
id: a-nappe-in-two-corners-with-a-spline-between-them-is-refused
kind: issue
title: A cone's nappe that two faces share, with a spline seam between them, is refused at its apex, where main read it
status: open
opened: 2026-12-28
priority: P2
cost: M
refs: [a-cones-apex-is-read-on-the-half-its-seams-slope-points-at]
---

## Finding

Found by a review of PR 12063. Where two faces of one cone share its apex, tier
3′ makes them one whole nappe only if their two seams are apart
(`whole_nappes` in `crates/topo/src/link/rest/apex.rs`). That is read off the way
the two seams leave the apex. Since PR 12063 only an edge on a line is asked that,
as nothing certifies the way a spline leaves. So two faces with a spline between
them make no nappe, and the apex refuses.

**A valid body that main passes is refused.** The conical pit of
`census::apex_seam_rows` with two spline seams, each 6° off its ruling: main passes
it, and it now refuses, `NoTangentPlane`. The same body's spire, which crosses
itself, goes from named as crossing to undecided. With the seams 14° off, main
could read either wrongly.

No body in the tree has one: of the corners counted at an apex for PR 12063, none
was one of two. By reading, no door of ours leaves a spline at an apex.

## A way to read it

Each face's turn about the axis, from its own extent in the chart, says whether the
two make one full turn, and asks no slope.

## Done when

The two-seam pit passes and its spire is named as crossing, seams at 6° and 14°.
