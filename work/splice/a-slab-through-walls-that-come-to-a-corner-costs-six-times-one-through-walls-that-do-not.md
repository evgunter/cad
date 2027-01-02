---
id: a-slab-through-walls-that-come-to-a-corner-costs-six-times-one-through-walls-that-do-not
kind: issue
title: Taking a slab out of a loft whose walls each come to a corner costs 31 s in release, against 5 s where no wall does, all of it in placing one piece in the other
status: open
opened: 2026-12-30
priority: P2
cost: M
---

Found by RESTFRONT's `restfront/collapsed-side`, which looked for what the slab
in `a-spline-wall-cut-clear-of-its-collapsed-side-refuses-at-rest` spends its
time on: ten minutes in an unoptimised build.

## Measured

Release, f64, ε 1e-9, on a box that other jobs shared. The slab
`x, y ∈ (−20, 20)`, `z ∈ (2, 3)`, and two lofts six high:

| the loft | less the slab | in common with it |
|---|---|---|
| a 20 × 10 rectangle to a circle of radius 4 (`sweep::test_support::rectangle_to_circle`): eight walls, each to a corner | 31 to 36 s | 3.5 to 4.0 s |
| a circle of radius 8 to one of radius 4: four walls, none to a corner | 5.1 to 7.1 s | 2.6 to 3.3 s |

Tier 3 on the first loft less the slab takes 0.3 s of that, and its volume 0.3
to 0.4 s, so neither is the cause.

Fourteen stacks sampled over the first cut, one every second or more, all stood
in one place: the result's two pieces being sorted (`topo::pieces`,
`sort_into_pieces`, `topo::stands::insides_at`), a point of one held against
the walls of the other (`topo::solid_contain::holds_on_boundary`), and there

`spline_region::read` → `Trim::read_window` → `Trim::arms_over`
(`crates/topo/src/spline_trim.rs`) → `geom_brep::pcurve_cache::chart_stretch_inf`

which bounds the least stretch of the chart over a window afresh each time.

## Not known

Whether the collapsed side is why. The two lofts differ in how many walls they
have too. The stretch goes to zero at a collapsed side, so a window near one is
never shown clear of the trim, and the walk would cut it to its floor. That is
read off the code and was not traced: count the windows by wall first.

`Trim` keeps one stretch for a screw's wall, which bounds every window of it
(`screw_stretch`). A net has none kept.
