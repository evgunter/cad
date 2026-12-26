---
id: an-edges-side-of-a-carrier-is-refused-where-the-edge-is-off-the-face
kind: issue
title: a corner's reading of an edge against a wall's carrier refuses for a dip where the edge is not over that wall
status: open
opened: 2026-12-25
priority: P1
cost: M
refs: [9905, 10741, 7948]
---


## The finding

`departed` (`crates/geom-brep/src/curve_face/carrier_distance.rs`) reads a
curved edge out of a corner against the other corner's carrier, and its
one-sided check refuses an edge that crosses to the carrier's other side by
an amount in the band (`SectorPairRead::FaceDepartureOneSided`). It walks the
edge wherever the edge runs, and the carrier is read there whether or not the
face it carries is. Where the edge leaves over the face's own end, it refuses
for a distance that is not to that face.

Decision 3 of PR 9905 is that a curved face counts only for what is true of
its own points. The check came with `a1fc77f4b2c`, on
`oneround/ev-definite-sign`; main has no such refusal.

## The smallest body

A hollow pipe, radii 1 and 0.6, united with its elbow of the same section, bend radius 3,
the elbow's seam standing `δ` off the bend's neutral point
(`crates/editor-core/tests/a_pipe_unions_with_its_elbow.rs`, `neutral_off_the_seam`).
The elbow's outer seam arc leaves the pipe's rim over the pipe's open end,
where the pipe's wall is not. Read against the wall's whole cylinder it dips
inside by `0.5·δ²·r`: `4.5ε` at `δ = 3√ε`, over a window of 0.01508 rad. The
walk stops at `4.454ε`, a true point of the arc, so the number is right and
the question is not.

Two rows of that file, green on main, are red for it:
`an_edge_ending_near_a_neutral_point_stops_where_its_distance_says` and
`a_short_elbow_near_a_neutral_point_refuses_near_its_far_rim`.

At ε = 1e-9, on `35ae273702b` and on main's `06416d11d66`, 33 poses
(`δ` = 0, ε, 10ε, 30ε and 0.1√ε to 10,000√ε):

| `δ` | main | the branch |
| --- | --- | --- |
| ε, 10ε | refuses (`JunctionEndOrder`) | the same |
| 1.5√ε to 5√ε, every one tried | builds at the closed form | refuses, `FaceDepartureOneSided` |
| the others, 1.4√ε and 6√ε among them | builds at the closed form | the same |

The dip is in the band for `δ` from 1.41√ε to 4.47√ε at the outer wall, and
from 1.83√ε to 5.77√ε at the inner.

- With the one-sided check switched off, all 33 read as main's.
- Main answers the side off the arc's far end, outside, and so steps over
  the window, a stretch that nobody read.
- From 6√ε the branch reads the arc inside, the side of the dip, and the
  union still builds at the closed form to 1e-15 with tier 3 sound: the
  opposite side read changes nothing here.
- `resolve_edge_edge` (`crates/topo/src/boolean/recl.rs`) asks, by its
  `membership`: whether the bound is inside the other solid about the common
  line.

## What it wants

The edge's side over the stretch where it runs over the other corner's face,
with what bounds that stretch decided and not sampled, and what each reader
does where the edge does not run over that face at all. An arc that dips
`4.5ε` over the face itself still refuses. Not a wider allowance for the dip,
and not main's answer off the far end.

It follows PR 10741, which changes the same readers.

## Where it stands

On `lever/side-over-the-face` a face whose carrier the bound dips under in the
band steps back where the bound is shown to stay outside the face's corner over
the stretch that the number was read on, and is outside the face's half-plane
about the line. It is crossed all the same; the other faces decide, and where
all step back the refusal stands. On that branch merged with
`lever/corner-side-2-fix` @ `664a38318a0` the elbow above builds at the closed
form for every `δ` tried from 1.5√ε to 5.77√ε at 1e-9 and at the least ε. At
1e-6 it builds up to 3.8√ε; from 4√ε to 7√ε it refuses `JunctionEndUnread`,
which was not compared with main there.
