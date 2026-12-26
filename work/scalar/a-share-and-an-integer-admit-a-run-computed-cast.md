---
id: a-share-and-an-integer-admit-a-run-computed-cast
kind: issue
title: Share::of and Real::integer take an integer cast from a computed f64 and give a literal at Sym
status: open
opened: 2026-12-04
priority: P2
cost: M
---


P2, design. Found by both reviews of PR 8169.

`geom_core::Share::of` and `Real::integer` (`crates/geom-core/src/constant.rs`)
take any integer type. An integer cast from a computed float is still an
integer, so a run can launder an `f64` through them: `Share::of((x · 2^52)
as u64, 1_u64 << 52)` enters `x` to about four ulps, as a point at an
enclosure scalar and a literal at `Sym`, where the same `x` through
`Real::from_computed` is an opaque unknown. Both reviewers wrote that
probe and it compiles; `scripts/gates/from-f64-allowlist.sh` does not see
it, and its header and `constant.rs`'s module docs say so ("An integer
cast from a computed float is still an integer: the type does not see
that, and no gate does").

The question: whether a share should be mintable only by the `f64`
structure that holds it (a knot vector, a break table, a schedule
handing out its own shares), so that no caller holds two free integers
to divide. `Real::integer` has the same shape and many more callers (a
count, an index, a degree), where the cast would have to be found some
other way (a gate over `as u*`/`as i*` casts of floats that reach a
door).

Cost: M for the share (its minters are `sub_arc_joint`,
`schedule_fraction`, `StationShares`, `uniform_averaged_knots`,
`spline_incidence`); L for the integer door.
