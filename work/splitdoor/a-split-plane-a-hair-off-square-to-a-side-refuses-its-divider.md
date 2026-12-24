---
id: a-split-plane-a-hair-off-square-to-a-side-refuses-its-divider
kind: issue
title: A split plane a hair off square to a straight side refuses SliverSector on a divider that lies in it by construction
status: open
opened: 2026-12-24
priority: P2
cost: M
refs: [a-near-square-rod-minus-a-box-refuses-its-departure-in-band-since-8579]
---

A split writes a vertex where the plane crosses a straight side of a face.
There the face's sector is a straight angle, and the star's walk cuts it at
a divider, square to the side (`crates/topo/src/star.rs`). Where the plane
is a hair off square to the side, that divider leaves the plane by a hair,
and its side (`geom_brep::EntersRead::Enters`, read by
`splitting::neighborhood::bound_reading`) is in the band:
`Reduce(SliverSector { .. })`. Nothing about the cut is undecided. The side
crosses the plane at a right angle, and the divider is no edge of the body.

## Measured (main at 2026-12-24, ε = 1e-9, `probe.yml`)

A unit cube split through `(0.5, 0.5, 0.4)` by the plane of normal
`(t, 0, 1)`, and by `(t, t, 1)` alike:

| t | outcome | margin |
|---|---|---|
| 1e-9 | builds | |
| 3e-9 | refuses | 1.2e-9 |
| 5e-9 | refuses | 2e-9 |
| 1e-8 | refuses | 4e-9 |
| 1.5e-8 | refuses | 6e-9 |
| 3e-8, 1e-7, 1e-6 | builds | |

The margin is `0.4·t`, the divider's reach over the side's longer half. It
is met by ordinary input: 66 of 408 extrudes of a line and an arc whose
corners are typed to 4 to 9 decimals, turned by 0 or 0.7 rad and split by
planes square to the unrounded line, refused this way.

The Boolean's half of the same reading is
`work/splice/a-near-square-rod-minus-a-box-refuses-its-departure-in-band-since-8579.md`.
