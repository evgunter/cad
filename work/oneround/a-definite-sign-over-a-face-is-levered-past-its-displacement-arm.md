---
id: a-definite-sign-over-a-face-is-levered-past-its-displacement-arm
kind: issue
title: a definite sign over a face is levered at its far distance from a point, which is past the arm of a turn about an axis through that point
status: open
opened: 2026-11-30
priority: P1
cost: H
design: true
---


## The finding

Found by the first review of PR 7931 (`oneround/whole-face-verdicts`), its
M-2; report at `analysis/oneround/whole-face-verdicts/review-report.md` on
branch `oneround/whole-face-verdicts-review`, commit `e876ea0b5`. It is on
main today: the base and the unit's head read alike.

`crates/geom-core/README.md`, "Float rounding", the consumed-extent bullet
(as PR 7634 words it, and before it): a verdict's lever "is the extent's far
distance from that point", and the lever bullet above it reads that lever
from below for a definite sign and from above for a Zero.

For a verdict on the turn between two faces' normals (or a face's and a
plane's), read at a point `o` of the face, the two differ at a point `p` of
the extent by `sin θ · dist(p, A)`, where `A` is the turn's axis through
`o`, not by `sin θ · |p − o|`. Since `dist(p, A) ≤ |p − o|`, the far distance
from `o` bounds the displacement from above: a Zero levered there is sound.
It does not bound it from below: on a face long along `A` the two differ by
the face's aspect ratio, and a definite sign levered at the far distance
says the faces part by more than the band where they are inside it
everywhere.

## Where it is read

- The split's whole-face mint, `splitting::parallel_face::face_alignment`
  on `FaceReach`'s two reaches from the vertex (PR 7931; on main the same
  reading in `splitting::rules`, rule (a)).
- The boolean's one-carrier read, `carrier_pair/verdict.rs`, over a ball
  enclosing both faces, read from above, which mints `PairVerdict::Apart`,
  a definite sign, at that lever.

## Demonstrated

`crates/topo/tests/review_wfv_probes.rs` on the review branch, at ε = 1e-9
and 1e-12, base and head alike:

- **Split** (`probe_hinged_slabs`): a slab top 100 along a side with a
  mid-side vertex, 1 deep; the plane hinged on that side and turned `k·ε`
  per unit of depth, so every point of the face is within `k·ε` of the
  plane. `k = 0` answers. `k = ±0.05` refuses `SliverSector` at margin
  5.0e-9 (0.05ε × 100). `k = ±0.5` refuses `ConsecutiveOnSectors`, rule (a)
  reading Oblique at 25ε to 50ε.
- **Boolean** (`probe_strip_and_tool`): a tool 80 × 0.6 resting on that
  strip, turned `0.5ε` per unit about the strip's side, the two faces within
  0.5ε of each other over both. `k = 0`: the door reads one carrier and the
  operations answer. `k = ±0.5`: the door reads `Apart(margin 2.5e-8)` and
  union and subtract, in both orders, refuse `Coincidence(CornerBound)`.

In each probe the outcome is a refusal of a body that has an answer. Whether
a false definite sign can reach a consumer that builds on it is not known.

## The question

What a definite sign over a two-dimensional extent holds, and what it is
read from, so that it is true of the extent; and what the consumed-extent
bullet then says. PR 7619 (the turn lever) already levers a definite sign
about a known line from that line; whether this is the same rule is part of
the question. Designers weigh it, then Ev (the sentence is Ev's: PR 7634,
"we'll see if the reviewers find any issues").

PR 7931 pins the probes' outcomes as rows that cite this item, so the fix
turns them red.
