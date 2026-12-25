---
id: an-obrounds-end-arc-clear-of-a-round-base-refuses-where-the-base-crosses-its-flats
kind: issue
title: A leaned obround's end wall that stands clear of a round face refuses where that face crosses the obround's flat sides
status: open
opened: 2026-12-25
priority: P3
cost: M
---

Found by the review's probe on PR 10976's gate, 2026-12-25 (`review_10976_b
round`, poses 1000044 and 1000151).

An obround of half-length 1.5 and end radius 0.5, leaned, stands under a round
disc of radius 1.05 centred on it. The disc's rim crosses the obround's two flat
sides and stands 0.07 clear of its end arcs, yet the pair of an end wall and the
disc's wall refuses at the operand gate (`CurvedPairUnsupported`). The radius is
inferred: the probe draws 1.05 or 2.05 and does not print which, and at 2.05 the
disc holds the whole obround.

`crates/topo/src/census/elliptic_gap.rs` cuts the two faces into slabs along a
rim, and in a slab reads each by its convex hull. An end arc's hull holds its
chord, and the disc reaches past the chord. So neither goes round the other and
no direction parts the two, at any height. What is missing is a cut round the
axis as well as along it: the pieces of a half turn are each parted.

## Done when

The pose builds, and so does a dense family of part-turn walls that a sampled
oracle holds apart, as `elliptic_gap_fuzz` holds whole ones.
