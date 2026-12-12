---
id: the-figure-eight-fixture-mints-two-point-keys-and-no-record-at-its-pinch
kind: issue
title: The figure-eight plate fixture's lobes meet along a line with two point keys and no record, so the gate refuses it before any op runs
status: open
opened: 2026-12-06
priority: P1
cost: E
refs: [the-gate-reads-a-confirmed-contact-record-as-a-tie, a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate]
---


Found by the point-key-ties lane (PR 8618), measuring the rows HELDRECORDS
named.

## Finding

`a_figure_eight_hole_cut_through_its_pinch` refuses `BoundaryMeetsItself`
at `figure_eight_plate`'s own finish, before any op runs. The witness is
at (0,0,0): V17v1 on P17v1 in face 8v1, and V21v1 on P21v1 in face 11v1.
These are two vertices of one solid on different point keys.

The door is the raw fixture `test_support::drill_hole`
(`crates/topo/src/test_support_fixtures.rs`). Each drop is its own
`mev_line` with its own point, so the lobe loop's two passes through
(0,0) get two keys. The two lobes' walls also meet along x = y = 0, from
z = 0 to 1, as two coincident drop edges. So this is a slit, not a
pinch.

## What done looks like

Under PR 8574's ties rule the op that makes a meeting says so. The
fixture must:

- give the two passes one point key at each end;
- record the two coincident drop edges edge–edge, as PR 5967 decision 2
  asks of any door.

The row then waits on `the-gate-reads-a-confirmed-contact-record-as-a-tie`
like every other recorded slit. A fixture that cannot state its own
contact should not be what a test reads as a valid body.
