---
id: window-along-b-skew-term-has-no-admission-family
kind: issue
title: Window::along_b's skew term, the eleventh site on the ten-site issue, has no admission family row
status: closed
opened: 2026-12-19
closed: 2026-12-24
---


Filed by ONEROUND's admission-floor unit (PR 9580) at its fix pass 1,
on review 1's n4.

The ten-site issue
(`work/oneround/world-difference-chains-exceed-the-admission-floor-at-the-diagonal.md`)
names an eleventh site, `Window::along_b`'s skew term
(`crates/geom-brep/src/curve_pair/pose/window.rs:417`). It keeps its
hand charge: `16 · f64::EPSILON · (sa + |k|·sb)` on the skew and
`2 · f64::EPSILON · |m|` on the reach, marked `bare-rounding: re-pose`.
PR 9580's family rows (`crates/geom-brep/src/admission_family_rows.rs`)
call the other sites' own formulas and leave this one out. The row is
not easy to write: the skew reads the two conics' velocities at a
parameter `m` that may stand turns from zero and a foot found by a
walk, so it has no closed-form input a draw sets directly.

## What would close it

A family row that calls `along_b` (or the skew term, extracted as the
other sites were) at `f64` and `Interval` on two conics a diagonal apart,
and either holds it within the floor, so the charge can go, or prints it
with the reason it stays outside the rule (the parameter `m` is not a
length, and `2ε|m|` is a rounding of an angle, not of a length).

## Closed

`curve_pair::pose::window::rows::a_touching_piece_is_carried_within_the_floor_at_the_diagonal`
holds `Window::carried`, what `along_b` adds to the foot's gap, within the
floor on two touching conics, over pieces whose bend term the on reading
may accept. The skew's charge is gone. The half-width's `2ε·|m|` stays: it
is the rounding of an angle that may stand turns from zero, which the
floor does not cover.
