---
id: the-two-piece-corners-plane-ladder-and-cusp-are-unpinned-by-reading
kind: issue
title: three readings over a two-piece corner are held by no row: both faces in two pieces under the plane ladder, two creases with the pieces along different ones, and cusp over pieces
status: open
opened: 2026-12-01
priority: P3
cost: E
---


## What is so

`injective::departure` reads a face presented in two pieces
(`Presentation::Pair`) piece by piece. The carrier arm's composition is
pinned (PR 7666: `the_carrier_arm_reads_each_piece_of_a_two_piece_corner`
and its two neighbours in `presentation_rows`). Both reviewers of that
composition named, by reading, three cases no row reaches:

- **both faces in two pieces under the planes and the graph**: the
  `2 × 2` of `every_piece_pair(&qxs, &qys, parted)`, each piece pair
  under a separator of its own. The rows that reach that arm have one
  face in one piece;
- **two creases near, the pieces along different ones**: the carrier
  arm holds each piece to the turn of the crease it lies along; every
  fixture has one classed edge, or a second the cells do not lie along;
- **`cusp` over pieces**: the `find_map` over piece pairs, under the
  gate that tier 3 read no class.

Not measured: no mutant was run for any of the three.

## What it needs

One fixture each, in `presentation_rows`, with the mutant that shows it
red: one piece pair asked for all; the turn checked against the first
crease only on a piece along the second; `cusp` asked of the first
piece pair only.

Filed by the last pass of PR 7666 from its two re-reads; it moves to
the plane-corner track at the landing.
