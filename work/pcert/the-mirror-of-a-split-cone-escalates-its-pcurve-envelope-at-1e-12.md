---
id: the-mirror-of-a-split-cone-escalates-its-pcurve-envelope-at-1e-12
kind: issue
title: The mirror of a split cone escalates its pcurve envelope at ε = 1e-12 at Interval: an enclosure of 1.08e-12 against a band of 1e-12, on a cone cut through its wall alone
status: closed
opened: 2026-11-23
closed: 2026-12-23
priority: P1
cost: M
branch: pcert/mirrored-images
pr: 10002
---


## Finding

From `embed/conic-symmetry` (2026-11-23), on main `1cf86c9e96`.

A frustum revolved a full turn about `y` and split by a tilted plane
through its wall alone, the side the normal points to, then mirrored
across the plane through `(0.2, 0.1, −0.3)` with normal
`(3/7, −6/7, 2/7)` by `topo::mirror_body`: at `CAD_TOLERANCE_EPS=1e-12`
the mirror door refuses

`Pcurve { source: Certify { half_edge: HalfEdgeKey(21v1), error: Escalated { check: Envelope, sample: 0, cause: Indeterminate { margin: MarginDiag(Enclosure { lo: 0.0, hi: 1.0753598283836185e-12, … }), band: Band { zero: 1e-12, escalate: 1e-11 }, predicate: Some("pcurve_envelope") } } } }`

for both cuts tried: radii 1 and 0.5 over a height of 1 cut at
`(0, 0.5, 0)` tilted 0.25 toward `+x`, and radii 0.7 and 0.31 over 0.9
cut at `(0, 0.43, 0)` tilted 0.3 toward the azimuth 0.7. The payload
above is the first's; the second refuses on the same half-edge with an
enclosure of `1.2774216889551278e-12` (the review of PR 7640 read both;
this row first said the two were the same to the digits printed, which
was wrong). The cut out
through the top cap mirrors. At the default ε and at 1e-6 all three
mirror at both scalars.

It is the `Interval` build that refuses; the `f64` mirror builds at
1e-12 and is asked. Which
edge `21v1` lies on was not read.

## Pin

`self_intersection_proves_injectivity::a_split_cone_holds_through_its_wall_and_out_through_its_cap`
skips the `Interval` twin of these two placements at ε below 1e-11,
matching the refusal by variant and printing `SKIPPED` with it, asks
the `f64` body all the same, and fails on any other refusal or on this
one anywhere else.

## 2026-12-09 — both mirrored wall cuts build at 1e-12 (PR 8806)

On hosted probe 48481518877 (PR 8806 merged with main `d4915d8739`)
both wall cuts' `Interval` twins, mirrored, are placed at 1e-12 and
read `Embedded`. PR 8806 removes the skip named under Pin: the row
builds every leg at every ε row and fails if one does not. Not
bisected.

## 2026-12-15: the cap cut's mirror escalates at 1e-12 (nightly 49471364971)

The nightly at main `659e1a5898` reds
`a_split_cone_holds_through_its_wall_and_out_through_its_cap` and
`a_cone_cut_out_through_its_cap_settles_its_census_in_every_placement`
at 1e-12 (shards 3 and 4 of 5). In both, the `Interval` twin of the cap
cut (`CAP_CUT`, `((0.7, 0.31, 0.9), (0.86, 0.3, 0.7), false)`) is
mirrored and refused in the same way as this row's wall cuts were:
`Rows([Pcurve { finding: Certify { half_edge: HalfEdgeKey(25v1), error: Escalated { check: Envelope, sample: 0, cause: Indeterminate { margin: MarginDiag(Enclosure { lo: 1.98e-15, hi: 1.19e-12 }) … } } } }])`
(`14v3`, `hi 1.57e-12`, in the first row). The nightly at `df8b29aa7b`
the day before did not red either row, so the cause merged in
`df8b29aa7b..659e1a5898`. This was not bisected. Reproduced locally on
`4de806883a`. Every other leg of the cap cut and of the cap cut toward a
ruling builds at 1e-12 and reads `Embedded` (23 of 24), and all 24 do at
the default ε and at 1e-6.

Re-banded P2 → P1 (EMBEDCONE orchestrator, 2026-12-15): the escalation reds two nightly rows at 1e-12 on main, unpinned, and nothing else holds them.

## 2026-12-23: still red; spec

The nightly at `3787c9bca9` (run 50980679397, ε 1e-12 shard 3 of 5) reds
`a_split_cone_holds_through_its_wall_and_out_through_its_cap` with the
`14v3` refusal, `hi 1.5719654974232432e-12`, the same digits as
2026-12-15.

One lane, `pcert/mirrored-images`, takes this row and
`tier-3-refuses-a-filleted-plates-mirror-image-with-its-rows-completed`:
both are a mirrored body's re-derived rows refused at check 4's envelope,
one at `Interval` at ε 1e-12 and one at `f64` at the default ε. Whether
they share a cause is not known and is the lane's first question.

- Trace each to the envelope term that carries the miss, and to where
  that term's value starts: a real miss of the stored image, a carrier
  or frame the mirror door leaves inexact, or excess in the bound.
- Fix it there. Never widen the band, and never pass the pose over.
- The pins that hold the plates' refusals
  (`one_uneven_plate_is_embedded_in_every_rigid_pose_and_its_axis_mirror`,
  `a_hole_a_millimetre_from_a_fillet_strip_is_embedded_in_every_pose`)
  become asks of the embedding question.
- If the causes are unrelated, land the first and go on to the second in
  a PR of its own.

**Letter M; review tier SINGLE, FULL**: a certificate's reading moves.

## 2026-12-23: cause and fix (`pcert/mirrored-images`)

**The envelope term.** Check 4's `Envelope` of the focal-section lane,
one 3-D number. Its enclosure starts at about 0 in every refusal: the
image does not miss, and the whole reading is width. `14v3` (hi
1.572e-12) is the wall cut off the grid
(`((0.7, 0.31, 0.9), (0.43, 0.3, 0.7), false)`), not the cap cut as the
2026-12-15 section reads it; the cap cut's is `25v1` (1.190e-12).

**Where the width starts.** In the cone's section image and its
envelope, not in the mirror: a rigid move carries its rows and a mirror
derives them again, on a frame that is an enclosure in a skew pose. Each
of these entered a datum's width more than once:

- `orthonormal_chart` squared the enclosure frame a second time, though
  an enclosure frame already encloses its rotation;
- the section's radial parts were taken in space (`v − axis·(v·axis)`)
  and then read on the chart's own axes;
- the eccentricity was read off the vertex's position alone, the widest
  datum at a shallow section, with the semi-axis entering twice;
- the envelope read `A·(cos E − e)` and `A·(1 − e·cos E)` in two parts,
  each with its own `A` and `e`.

Each is read once now, and the row is an ask at every ε as it was: the
band and the poses are untouched. The filleted plates' refusal
(`tier-3-refuses-a-filleted-plates-mirror-image-with-its-rows-completed`)
is unrelated: a whole period, not a width, at `f64` and the default ε.
It goes in a PR of its own.
