---
id: a-box-scalar-subtract-of-a-needle-loft-out-of-a-brick-runs-past-ten-gigabytes
kind: issue
title: brick ∖ a needle loft at Sym<Interval> runs past 10 GB, where the same cut of a 0.6-wide prism builds in a minute
status: open
opened: 2026-12-20
priority: P2
cost: M
refs: [a-shell-whose-rays-read-nothing-takes-its-role-off-its-own-volume-so-a-wrong-sense-cavity-can-pass-check-10]
---


Found by the wrong-sense fixture probe (`boxfinish/wrong-sense-fixture`,
2026-12-20, on main `69edb32daf`, ε 1e-9, dev build).

## What happened

The needle is the loft prism's sections scaled to `h` (the 2h square,
the trapezoid flared to ±1.375h), lofted over `z ∈ [0, 2]` at v-degree
2 (`spline_subtract_intersect_census`'s `needle`, here built generic
over the scalar through `sweep::loft_body::<T>` and `topo::take`). The
brick is `[−1, 1]² × [−1, 3]` (`topo::test_support::brick_with_fresh_keys`,
then `topo::finish`). Inside one `geom_core::sym::with_session` of
budget `{ max_terms: 64, max_degree: 8 }`, `h` a
`Sym::param_over` of the box `[h, h]`:

- `h = 100ε` (the needle 2·10⁻⁷ across): the needle and the brick
  finish; `topo::subtract(&brick, &needle)` then exceeds a 10 GB
  address-space cap (`memory allocation of 138412048 bytes failed`).
  An uncapped run of the same cell, first of three boxes, was killed by
  the kernel for memory inside that cell; the wider
  boxes (`[100ε, 101ε]`, `[100ε, 150ε]`) were never reached and are
  unmeasured.
- `h = 0.3` (the same body 0.6 across), the same session: the subtract
  builds the cavity, and the whole run (both finishes included) takes 58 s.
- At `f64` and at a point `Interval` the needle's subtract builds in
  seconds.

So the box scalar's cut of a needle the plain build makes in seconds runs
out of memory rather than refusing typed. Where the memory goes is not
measured: no profile was taken.

## What a unit owes

A peak-memory reading of the needle's `Sym` subtract (VmHWM, as probe 6
read the tour's), the stage it grows in, and either a bound that makes
it build or a typed refusal. The needle is a body the f64 gate reads only
off its volume (every aimed ray set aside), which is also where the
wrong-sense cavity row (`refs`) lives, so that row cannot be read over a
box until this one moves.
