---
id: the-aperture-guards-decided-negative-arms-are-vacuous-on-a-typed-cone
kind: issue
title: Two producers of a cone hold refusal arms its mint never reaches
status: open
opened: 2026-12-02
priority: P3
cost: E
---


## What

GERM `[sizes]` stage S4 (PR 8014) typed a cone's opening, which
`Surface::Cone` now holds as a `geom::ConeSlope`, positive and finite by
its one mint. Every point of a held slope has `sin α > 0` and
`cos α > 0`, so a sign decision on either can read `Positive`, `Zero` at the band, or
undecided, and never `Negative`.

The section guards, which the row is named for, have no such arm: they
read the aperture through one home
(`crates/geom-brep/src/aperture.rs`, `decided_open`), as a magnitude.
What is left is the producers' refusals, below.

## The producers' refusal arms no input reaches but `Flat`

A cone holds its slope (`geom::ConeSlope`), and two producers read its
mint's refusals. Only its `Flat` half (a cone as wide as a plane) is
reached, and by one of them; the `Zero`, `Negative`, `NaN` and
`Unbounded` halves are unreached, and are not typed as invariants:

- revolve's `RevolveError::WallSlope`
  (`crates/sweep/src/revolve/axis.rs`, `classify_segment`'s oblique
  line): the slope is `|Δr|/|Δz|` of two deltas that the band read clear
  of its zero, and a profile whose coordinates' squares overflow does
  not validate, so the quotient is a positive number. Its row
  (`a_cone_wall_as_wide_as_a_plane_has_no_slope`) pins `Flat`, at a run
  `4e16` times its rise.
- step-import's `estimate_cone` (`crates/step-import/src/recognize.rs`):
  the slope is turned positive before it is minted, and any refusal
  declines the cone (`None`), like the estimator's other failures. No
  patch is known to reach one
  (`work/germ/the-recognizers-quarter-turn-cone-decline-has-no-reaching-patch.md`).

## Owed

Type the two producers' unreached halves as the invariants they are, or
say at each why it keeps its typed error.
