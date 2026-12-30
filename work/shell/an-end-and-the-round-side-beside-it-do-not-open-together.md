---
id: an-end-and-the-round-side-beside-it-do-not-open-together
kind: issue
title: A bar's end and its round side do not open together, nor a tube's end and its bore
status: open
opened: 2026-12-30
priority: P2
cost: M
---

## What

A round bar opened at one end and its side leaves a disc, one wall thick, at the
other end. A tube opened at one end and its bore leaves its outer wall and the
other end, a dish with a hole. Both refuse with "it shares an edge that goes all
the way round with another open face" (`OpenFaceRimNotExpressible`), and so do a
cone, a stepped cone and a dome at an end and the wall beside it.

O4 has one answer for each: the edge bounds no wall and is gone, as between two
faces of a box.

## Why

Two things are missing, and each body has both.

- `crates/topo/src/shell/beside.rs` ends a stretch of the edge at a corner or
  inside it. A closed edge has neither end: the whole of it is the stretch, and
  its one vertex is both of the operand's corners.
- The round side wraps its chart's period, so its rim is a seamed band
  (`seamed_band`, `band_between_boundaries` in `crates/topo/src/shell.rs`) and
  not a difference of two regions (`crates/topo/src/shell/outline.rs`). Neither
  surgery knows a boundary with no wall along it, where there is no band to cut.

`a-flanged-tube-does-not-open-at-its-narrow-wall` needs the band's surgery read
per boundary too, so the two are best taken together.

## The row

`an_end_and_the_round_side_of_a_bar_refuse`
(`crates/sweep/tests/shell_openings_that_meet.rs`) holds the bar to the refusal,
and is to be turned.
