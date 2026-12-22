---
id: a-partial-revolve-of-a-spindle-capped-frustum-refuses-its-own-sheet-apex
kind: issue
title: A frustum capped by a spindle sheet, revolved through a part turn, is refused at home: SheetApexReached, the cap loop's walk through the sheet chart unread
status: closed
opened: 2026-12-05
closed: 2026-12-22
priority: P1
cost: M
branch: ovoid/part-turn-spindle-cap
pr: 9764
---


Found by BOXFINISH's spindle-turn lane (branch `boxfinish/spindle-turn`),
measured on main `533ea02208` at ε = 1e-9 and 1e-6.

## Measured

The profile is `[(0, −100), (300, −100), (200, 200) bulge 0.8·tan(π/8),
(0, 320)]`: a frustum whose cap is an arc on a spindle sheet, meeting the
axis at `(0, 320)`. Revolved about the sketch `y` axis
(`sweep::test_support::try_revolved_about_y_at`):

| revolution | result |
|---|---|
| `Full` | finished |
| `Partial(π)` | finished |
| `Partial(1.1)`, `Partial(3.0)` | `NotFinished [SheetApexReached { face: 3v1, point: SheetApexDown }]` |
| `Partial(−2.3)` | `NotFinished [SheetApexReached { face: 5v1, point: SheetApexDown }]` |

So the revolve door refuses its own output, at home, with no motion.

## The smallest reproducing call

```rust
let t8 = (core::f64::consts::PI / 8.0).tan();
let v = |x: f64, y: f64, b: f64| (Point2::new(x, y), b);
sweep::test_support::try_revolved_about_y_at(
    vec![v(0.0, -100.0, 0.0), v(300.0, -100.0, 0.0), v(200.0, 200.0, 0.8 * t8), v(0.0, 320.0, 0.0)],
    Revolution::Partial(1.1),
    Tol::witness(),
)
// Err(NotFinished [SheetApexReached { face: 3v1, point: SheetApexDown }])
```

## Band

P1. Revolve is an everyday verb, but a cap arc whose circle crosses
the axis (a spindle sheet), revolved through a part turn, is beyond
the everyday shapes: verb breadth. It is not a wrong answer, because
the door refuses typed rather than building a wrong body.

## The reading

The finding is raised by the chart-singularity arm of tier 3's check 6
(`topo::validate`, the flattened-face loop, `SheetApexReached` raised
where `holds` errs). The lower apex is not on the cap. The cap reaches
the axis only at the upper apex, a vertex. Neither boundary placement
nor the point door places the lower apex, so its side falls to
`geom_brep::chart_singularity::holds`. That returns
`Unread::Loop { loop: 0 }`: `walk_loop` gives no walk of the cap's
outer loop through the sheet's chart (`left_holds`). It says why only
as one of three things: a sample with no chart point away from every
singular point, a step not certified under an eighth of a turn, or more
than one winding. Which of the three it is here is unmeasured. The loop
runs through the upper apex at a vertex.

## History

At main `a3d5ce89c1` (2026-11-22) these partial revolves finish. At
`1abeb839d6` (2026-11-26, the parent of PR 7414's merge) they refuse as
above. The 577 first-parent commits between them were not bisected
(about ten builds of ten minutes each).

## What closes it

The lower apex of a part-turn cap is shown outside the face. Either
`walk_loop` walks a loop through the other apex, or the reading is
refused with a typed `ChartSingularityUndecided` that names why. Then
the partial revolves of this profile finish or refuse truthfully. A row
pins them (`a_finished_revolved_body_moved_rigidly_stays_finished`
reads them today as having no subject).

## Closed (2026-12-22): the walk certifies every step its area refinement leaves

**Which of the three it was.** A step not certified under a sixteenth
of a turn, made by the walk's own area refinement. Measured on main
`7c7f7b83b7` at ε 1e-9, every part turn alike: the first
certification passes at 16 samples an edge. The walk reads winding 0
and an area that does not clear its bound (1.1 rad: area 30 980
against 61 114). Most of the bound is the two detour steps beside the
upper apex, 15 805 each. The area loop bisects them. The half away
from the apex is then no detour, and its turn bound `2r/ρ_min` is past
π/8. `sum_walk` reads that step's bound as `None`, and its `?` turns
the whole walk into `None` (`Unread::Loop`).

**What landed.** In `walk_loop` (`crates/geom-brep/src/chart_singularity.rs`)
the certification loop is a closure, `certify`, which also says whether
it bisected. The area loop runs it after each bisection, so every step
is certified again before the walk is summed. A walk that never needed
that reads exactly as before: `certify` bisects only an uncertified
step, and a walk that summed before had none. A walk that did need it
is read only if its area then clears its bound at winding 0. Where
instead the budget or the depth is spent, `certify` cannot finish, the
re-sum does not read, or it reads a winding, the walk is `None`
(`Unread::Loop`), as before. So the one change is that a walk certified
again whose area clears now reads; the rest read as before, and such a
walk now refines up to its budget (32 768 samples) before reading
`None`, where before it read `None` at once.
The frustum's part turns through 1.1, 3.0 and −2.3 rad now finish at
home at ε 1e-9 and 1e-6. At 1e-12 the revolve door refuses every turn
of this profile at the cone rim (`KernelLimit`), the full turn and each
part turn alike, as before.

**The rows that pin it.**
`crates/sweep/tests/a_part_turn_of_a_spindle_capped_frustum_finishes_at_home.rs`:
each part turn finishes at home, with its volume within the pinned
width of `|θ|/2π` of the full turn's. At 1e-12 it asserts that each
part turn is refused at the kernel limit as the full turn is, then
stands down. It is in the slow set, at 1.36 s (5.0 s at 1e-12).
`chart_singularity_sweep::small_arc_fuzz::a_sliver_through_a_pole_refined_to_its_budget_is_refused_as_its_loop`
(geom-brep): a sliver of three sampled small-circle arcs with the north
pole on one of them, from the sampled small-arc fuzz (seed `0xD2`, case
293). Its walk is certified again and spends its budget before the area
clears, and the south pole reads `Unread::Loop`, as on main; returning
the last walk there would read `Side { Straddle }`, which tier 3
refuses where it exempts `Loop` at a pole. It is in the slow set, at
1.01 s. The sampled fuzz itself tallies the same on main and here (32
`Loop`, 264 straddles), its run 136 s on main and 166 s here. For the
same cost `chart_singularity_sweep::sampled_and_fuzzed::sampled_edge_masks_a_decidable_inside_edge`
goes in the slow set (0.96 s alone, 0.00 s on main).
With the subjects these turns now give it,
`a_finished_revolved_body_moved_rigidly_stays_finished` reads 27
placements at 1e-9 and 1e-6, not 21, and all of them finish. Its red at
1e-12 on some seeds is the lemon's pcurve envelope,
`work/green/main-red-a-lemon-moved-rigidly-escalates-a-pcurve-envelope-at-1e-12-on-a-seed.md`,
not this row.

**Sweep.** The shape: a refinement that inserts samples into a set an
earlier pass certified, followed by a re-read that fails the whole
reading when an inserted sample breaks a premise. Pattern 1, sample
insertion (`samples.insert(`, `.insert(i + 1`):
- `geom_brep::chart_singularity::bisect`, called from `walk_loop`'s
  area loop: fixed.
- `geom_brep::ssi::refine` (`states.insert`): not this shape. Each
  round reads the gaps again as one ladder, with no earlier
  certification to break.
- `geom_brep::pair_section::ruling::split_piece`: not this shape. A
  piece split is read again by the caller's own loop.
- `topo::boolean` (`keys.insert`): not a refinement.

Pattern 1 cannot match a refinement that builds a new list rather than
inserting into one. Pattern 2, aimed at that gap: `fn bisect` across
the crates, and a re-assignment through `?` inside a loop
(`x = f(..)?;`):
- `geom_brep::offset_fit::bisect` / `refine_schedule`: not this shape.
  Each round fits and checks every cell again.
- `topo::offset_derive::bisect`: a root bisection.
- The five `x = f(..)?;` hits in geom-brep and topo (`pair_section::cones`,
  `surface_boundary`, `carve`, `link::second_order`): none is a
  refinement loop.

What neither pattern can match is a refinement whose failed re-read is
spelled as a `match` or `ok_or`, not `?`. That needs each reader read
by hand, and was not done beyond the hits above.

The regression window (`a3d5ce89c1`..`1abeb839d6`) was not bisected. The
mechanism above is read directly from the walk.
