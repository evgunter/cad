---
id: the-aperture-guards-decided-negative-arms-are-vacuous-on-a-typed-cone
kind: issue
title: The aperture guards' decided-negative arms are unreachable once a cone holds a HalfAngle
status: open
opened: 2026-12-02
priority: P3
cost: E
---


## What

GERM `[sizes]` stage S4 (PR 8014) made `Surface::Cone`'s `half_angle` a
`geom::HalfAngle`, strictly inside `(0, π/2)` by its one mint. Every
point of a held half-angle has `sin α > 0` and `cos α > 0`, so a sign
decision on either can read `Positive`, `Zero` at the band, or
undecided, and never `Negative`.

The section guards' share is spent: they read the aperture through one
home (`crates/geom-brep/src/aperture.rs`, `decided_open`), which has no
negative arm and no words for one, and `SectionError::DegenerateOperand`
no longer speaks for a cone. What is left is the producers' half, below.

## The producers' refusal arms no input reaches but `Flat`

A cone holds its slope (`geom::ConeSlope`), and two producers map the
whole of `ConeSlope::new`'s refusal into one typed error. Only its
`Flat` half (a cone as wide as a plane) is reached by either; the
`Zero`, `Negative`, `NaN` and `Unbounded` halves are listed here with
the guards' negative arms rather than typed as invariants:

- revolve's `RevolveError::WallSlope`
  (`crates/sweep/src/revolve/axis.rs`, `classify_segment`'s oblique
  line): the slope is `|Δr|/|Δz|` of two deltas that the band read clear
  of its zero, and a profile whose coordinates' squares overflow does
  not validate, so the quotient is a positive number. Its row
  (`a_cone_wall_as_wide_as_a_plane_has_no_slope`) pins `Flat`, at a run
  of `1e154` m.
- step-import's `estimate_cone` (`crates/step-import/src/recognize.rs`):
  `cone_pose` has already refused a slope that is not finite and
  positive, so the mint can refuse `Flat` alone, and that one is
  reached by no patch either
  (`work/germ/the-recognizers-quarter-turn-cone-decline-has-no-reaching-patch.md`).

## Owed

Whoever answers the lever question, or S7's sweep of second places,
types the producers' unreached halves as the invariants they are, or
says why one keeps its typed error.
