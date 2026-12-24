---
id: a-mate-charts-aligned-test-at-a-dual-reads-every-slot-and-selects-by-tangent
kind: issue
title: A mate chart's aligned test at a dual reads the tangent, so which construction a seeded build takes depends on the derivative and on what a parameter is chunked with
status: closed
opened: 2026-12-13
closed: 2026-12-24
priority: P1
cost: M
branch: msolve/aligned-by-value
pr: 10857
---

Found by the dual review of PR 8532 (BOXFINISH, `a-duals-tangent-holds-a-compiled-count-of-slots`), filed by its implementer. Not changed there.

## The site

`SolveScalar::zero_everywhere` for a dual (`crates/editor-core/src/eval/mod.rs`, `impl SolveScalar for geom_core::Dual<T, D>`) is the value AND every slot of the tangent zero everywhere. Its readers DECIDE with it:

- `mate::turn::zero` → `mate::turn::aligned` (`crates/editor-core/src/mate/turn.rs`), which feeds `seated`, `spans`, `across`, `slide_direction` and `settle`'s frames-lane translation;
- `mate::turn::across` (same file);
- the identity shortcut in `Chart::charted` (`crates/editor-core/src/mate/value.rs`, the `.all(SolveScalar::zero_everywhere)` over `f - t`).

So which construction a dual build takes depends on the tangent: a normal on an axis in value takes the aligned branch only where no seeded parameter moves it.

## The probe (the review's)

At four slots, `n = (0 moving in slot 1 only, 1, 0)`: `aligned` is `None` and `across` is `(1, 0, 0)`. The one-slot build seeded on slot 0's parameter (slot 0 still) gives `Some(1)` and `(0, 0, 1)`. So slot `i` of a K-slot build is not the one-slot build seeded on parameter `i` through this site, by construction, and which branch a parameter's derivative runs through depends on which parameters it is built with. Pinned as present behaviour by `editor-core` `dual_slots::a_solves_zero_test_and_angle_read_every_slot` and `dual_slots_counts::a_normal_moving_in_any_one_slot_is_not_aligned`; fixing this row changes both.

## Against the design

- geom-core README, DL5.3: "**A selection** (a side, a sign, a count, which of two constructions is built). This is a decision, and a dual takes it on its value alone (DL1)."
- DUAL-DESIGN DL1: "a `Dual<T>` is the tangent bundle of the `T` build — its value channel IS the plain-`T` run bit-identically".

## It predates slots

At one slot the impl read its one tangent (`self.value.zero_everywhere() && self.deriv.zero_everywhere()`), which already makes a SEEDED build select differently from the plain build. `git log -S` cannot reach it (the checkout is shallow); GitHub's history gives PR 7434 (DOCTAIL, 2026-11-22, "the least turn reads no exactness off the nominal; mate::turn::zero is lane-honest"): `turn::zero` had read the value channel alone at a dual, so a normal on an axis in value with a live derivative read as `aligned` and the exact branches dropped the tangent (ONEHOME's `exact-zero-shortcuts-that-can-drop-a-dual-derivative`, its "One more site, fixed" paragraph). The fix chose to keep the derivative by reading it in the selection, which DL5.3 forbids; the alternative DL5.3 implies is a selection on the value whose chosen branch carries the tangent (the aligned branch computed so its tangent flows), which no row decided.

## Where it first shows

The copy-out falsifier (BOXFINISH's switch unit: a dual build's copied-out base is the plain build, node for node) is where this is first visible as a refusal or a body difference: a mated document whose chart normal sits on an axis at the nominal, seeded on a parameter that tilts it.

## Closed

The selection reads the value (`SolveScalar::zero_everywhere` at a dual
is the value channel's), and each branch it takes carries the tangent.
At a normal on an axis the placement has a derivative, since the general
construction runs smoothly through that pose and the aligned one is its
value there, so nothing is forfeited. By reader:

- **`mate::turn::across`** has one spelling, `e − n(n·e)`, and the
  selection picks `e` alone. In value that is the axis; it leans as `n`
  does.
- **`Chart::slide_direction` and the settle's frames-lane translation**
  read `Chart::mated_axis`, the carried axis with its part along `d`
  taken off (`S·e_a − d·n_a`, and `d` in `n`'s sense for the axis
  itself). In value that is the carried axis, `n_a` being zero. The
  carried axis alone is right where the mate holds no translation
  (`Seat::Free`), and is kept there.
- **`Chart::seated`** is unchanged: it dots the carried axis with a
  vector across `d`, so the two axes read the same to first order.
- **`Chart::span`** (this row's `spans`) and `slides_left_along` answer a
  selection and build nothing.
- **`Chart::charted`'s identity shortcut** is gone from main.

Two siblings by `SolveScalar::exactly_zero`, live at `Dual<Interval>`
over a point box, where a coordinate is `[0, 0]` and moves:
`mate::solve::on_its_axis` replaced a direction by the constant axis, and
`mate::value::turn_to` dropped how a measured spin of zero moves. Both now
keep the tangent (`SolveScalar::read_exactly`).

Rows: `mate::value` `an_aligned_charts_tangent_is_the_placements_derivative_in_every_slot`
(central differences of `f64` placements, over kinds, axes, senses,
slides and spins), and in `dual_slots_counts`
`a_mated_face_a_parameter_tilts_off_its_axis_builds_as_the_plain_build_does`
and `a_normal_moving_in_any_slot_is_aligned_and_carries_it`.
