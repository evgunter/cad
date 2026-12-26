---
id: the-planar-face-reading-is-two-formulas-at-two-scalars
kind: issue
title: a plane face is read by the fan at f64 and by plane distance plus a tilt slack at Interval: two formulas for one flux
status: closed
opened: 2026-11-11
priority: P2
closed: 2026-12-25
pr: 11180
---


Filed by the onedoor fix-3 lane on PR 6505 (rv3 review n5, S10).

## What

`[geom-brep.face-anchored.plane]` reads one flux at two scalars, but by
two formulas. `geom_brep::props::planar_face` (f64) takes the fan
`at·A⃗` about the face's anchor (`props::face_anchor`).
`topo`'s `props::quad_lane::planar_face_about` (Interval) takes the
plane-distance form `plane_flux` — the anchor's distance from the
centre along the stored normal times `A⃗·n̂` — plus `tilt_slack`, a
symmetric bound on the part across the normal. The interval encloses
the fan, so the clause holds as an enclosure, but the two lanes do not
evaluate one expression.

## Evidence

- The fix-2 lane tried the f64 lane on the plane-distance form, as its
  brief asked. R1's slotted plate (`crates/topo/tests/a_verdict_moves_only_the_faces_it_read.rs`,
  A∪P) then reads its volume 33ε off the exact value: a face moved onto
  a record in band of its own stands off that record, and the stored
  normal's distance reads the record, not the face's own boundary.
- `quad_lane::planar_face_about`'s doc rejects the fan at Interval for
  conditioning: `(anchor − centre)·A⃗` rounds every component of `A⃗`
  at the lever `|anchor − centre|`, which swamps a thin body's volume
  (`work/tally/the-corner-fan-volume-of-an-oblique-needle-cancels-the-bodys-extent-cubed.md`).

## What one formula would need

A form both scalars can take that (a) reads the face's own boundary,
never the record's normal or origin, so a face standing off its record
reads its own fan (what the f64 lane needs), and (b) keeps the width of
a long thin face's term at the face's own flux, not its lever times its
area (what the interval lane needs). One candidate: the fan's normal
part read along the loops' own unit normal `A⃗/|A⃗|` in place of the
stored one, with `tilt_slack` levered by the in-plane offset only; it
needs a certified normalisation at Interval and a check that its f64
value keeps the exact rows (`crates/topo/tests/review_m3_pr55.rs`).

## A possible instance (GREEN, 2026-11-14)

A needle channel's `f64` shell volume rounds by up to 8.6% of `w²` at
ε 1e-9 since PR 6505, the PR that moved the `f64` plane term to the fan
about the face's anchor. Whether that term is what carries the error
was not measured; the reads, the bisect and the pin are on their own
row,
`work/onedoor/a-needle-channels-f64-shell-volume-rounds-by-up-to-8-6-percent-at-eps-1e-9-since-pr-6505.md`.

## Closed (PR 11180, 2026-12-25)

One generic function, `geom_brep::props::planar_face_about`, reads a plane face
at every scalar, and the polygon and curved-rim readings of `topo` sum the same
terms (`props::planar::PlaneRecord`). `plane_flux` and `tilt_slack` are gone.

- **(a)** is not how it was met. A face standing off its record now reads the
  record and the strip between the two (`[geom-brep.face-anchored.strip]`),
  so its volume is the solid its stored surfaces bound.
- **(b)** holds in most poses and not in all. The flux is
  `(l − c)·A⃗` less the record's terms, `l` the face's least corner, so it
  still rounds `A⃗` at the lever `l − c`. A needle box turned off the axes and
  read about its far vertex has an interval about 1.5 times as wide as the
  plane-distance form gave, by the measurement of PR 11180's review; in other
  poses it is far tighter.
