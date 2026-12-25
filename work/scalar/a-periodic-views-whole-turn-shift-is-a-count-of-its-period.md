---
id: a-periodic-views-whole-turn-shift-is-a-count-of-its-period
kind: issue
title: A periodic view's whole-turn shift is a count of its period, built at T
status: closed
opened: 2026-11-20
priority: P3
cost: E
closed: 2026-12-24
pr: 10797
---


Found by `a-place-is-an-f64-argument-answered-on-the-value-channel`, which the unit file scoped `geom/src/curves/periodic_nurbs.rs` into; it is not a place.

`PeriodicNurbs3::restated` and `PeriodicNurbs3::reduced` take `T::from_computed(shift)`, where `shift` is a whole number of turns times the period computed in `f64` (`Period::at_or_above` on the value channel). That is a closed form of the period the curve holds at `T`: `self.period` times the count, the count an integer. As written, at a dual the shifted knots (`restated`, a curve the view returns) and the data parameter (`reduced`, evaluated at) carry none of the period's tangent. `restated`'s ends `s0`, `s1` (two more calls) are the asked span's ends, stored in the returned curve: a solved-or-asked value, not a place. At `f64` the count form may differ from the computed shift in the last bit, so a fix states what moves.

## Built (2026-12-24, `scalar/the-easy-owed-re-entries`)

`restated` and `reduced` take the count of turns (`periodic_nurbs::whole_turns`)
and form the shift as `Period::times(turns)` of the period held at `T`. The
returned piece's interior knots are the loop's own plus that shift. Its two
ends are the asked span's numbers, entered opaque as before, each with the
motion of the loop's end and of the shift added (zero in value, a tangent at
a dual; the row below is red without either). Where no `i32` holds the
count, `reduced` answers poison, as the view refuses.

At `f64` the shift is the count times the period, once rounded, where it was
a difference of two roundings: equal bits on a period of 1, which every loop
the kernel makes has (`PeriodicNurbs3::interpolate`), and up to an ulp apart
on another. `at_a_dual_a_whole_turns_shift_moves_with_the_period` differences
a loop of period 0.7 that stretches. At `Interval` such a period costs more
(114 views of 400 that build became 100, and the widest evaluation went from
1.1e-13 to 7.5e-13); at period 1 nothing moves.

Nothing is left here. The two asked ends are a caller's `f64`s that can have
been read off a value that moves, which is
`an-edges-parameter-ends-enter-a-carrier-piece-as-constants`, and their one
mark names it.

## Closed by PR 10797 (2026-12-24)

Nothing is left here. (SCALAR orchestrator)
