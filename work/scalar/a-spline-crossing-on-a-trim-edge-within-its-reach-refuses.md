---
id: a-spline-crossing-on-a-trim-edge-within-its-reach-refuses
kind: issue
title: A spline edge's crossing whose reach holds a trim edge refuses, where an edge-edge meeting over the reach would place it
status: open
opened: 2026-11-24
priority: P1
---


Found by the crossing-parameter unit (`a-crossing-parameters-check-bounds-across-the-face-and-its-readers-decide-along-the-edge`), 2026-11-25; restated 2026-12-02 on main's rebuilt readers. The row `contain::reach_rows::a_shallow_crossings_containment_answers_one_way_or_refuses` pins the refusal.

`topo::contain::placed_within_reach` reads a searched crossing against a face's trim for every parameter its check admits: an interior or exterior answer holds where the point is off every boundary cell by the band's escalation plus the reach, and a boundary answer (`OnEdge`, `OnVertex`) holds only where the reach is inside the band's zero and the point reads zero with the zero moved in by it. Its callers are `boolean::face_reading::face_crossings` (every crossing the curve × face table finds strictly inside a span, on a plane and on a curved face) and `boolean::reduce`'s `spline_interior`.

A ring composite's reach is the stretch on which a point reads ON, the band's zero over the crossing's sine or more (`geom_brep::curve_face::composite::walk`'s `reach`), so it is never inside the zero: **every spline edge's crossing that lands on a trim edge or a trim vertex of an analytic face refuses** (`Unsettled::Reach`), and one within about `(1 + 1/sin)` escalations of the trim escalates. Before the reach was carried these read `OnEdge` or `OnVertex` at whichever parameter the search stopped on. The same holds for a crossing an end's run joins to its edge's end where the face's boundary cuts the run (`face_reading::joined_on_face`, SPLICE's reading): the run from an ON end to the root is inside the root's reach, so an edge that cuts the run is within it, and which side of the edge the root stands on is not the same at every candidate. `joined_on_face` refuses a searched root with a reach there (`Unsettled::Reach`), whichever side the proposed candidate reads: the end vertex's answer (the root past the run, in the end's stretch, or in a piece off the face) has no containment after it, so it is refused where it would be given and not downstream. SPLICE's rows `boolean::reduce::end_rule_rows::the_spline_count_reads_a_joined_end_through_the_trim` and `a_joined_ends_searched_root_reads_at_a_dual_as_its_base_build` read a pierce `2K·ε` inside the edge there, and `a_joined_ends_searched_root_off_the_face_is_the_ends_through_the_door` (now `a_joined_ends_searched_root_across_the_trim_refuses_from_either_side`) read the end's vertex `2K·ε` outside it; all three state the refusal now. The design of that reading (a joined end the trim cuts is read at the root's own place) and DL5.2 pull apart on every fixture of that shape; which gives is SPLICE's and Ev's to say, and the re-posing below is the way both hold.

**How wide the class is** (PR 7746's second review, F5). With a lever stated a reach is at least the band's zero: on a plane it is `zero / sin(angle)`, measured at 1.0000 of the true stretch. `Reach::bands` gives a boundary band only where the reach is under the zero, and `Along::decide_every` answers "within" only where chord and reach together are. So the refusal does not need a shallow crossing: **every searched crossing that lands on a trim edge or a trim vertex of the face refuses, at any angle**. Aligned models make these: a spline-bounded body and a box resting on one plane, where the spline edge meets the box's side face on that face's bottom edge. The row `boolean::planar_lane_carrier_rows::an_arc_crossing_a_face_on_its_trim_edge_refuses_within_its_reach` states it on two such bodies (the Bézier arc sheet and a brick resting on the sheet's plane; the arc crosses the brick's face steeply, at `t = 5/6`), and `boolean::face_reading_rows::a_spline_crossing_within_its_reach_of_the_trim_refuses` states it at the face reading, with the window it records. The suites that build whole bodies (python, demos) had not run on the PR's head when this was written, so how many bodies of the corpus this refuses is not measured.

That is the allowance reading of DL5.2. The other reading the rule offers builds these bodies: ask the model whether the TRIM EDGE lies within the band of the carrier over the crossing's stretch (an edge against edge meeting, `geom_brep::curve_pair`), and if it does, store THAT meeting's parameter, a place the model determines up to its own band, in place of the crossing's. What it costs: the face reading calls the curve-pair meeting on the stretch and re-poses the split point, and that meeting's own readers (the split's interiority on both edges) take its reach.

## The walk's bracket, measured (PR 8161's reviews, 2026-12-04)

Could the composite state its walk's adjacent-scalar bracket as its reach, as the conic's door now does? Measured, no. A reviewer scanned the exact residual on point intervals around the walk's bracket:

| fixture | sine | the `f64` residual's root, in zero bands from the walk's bracket | the exact root proved within |
|---|---|---|---|
| torus 100 × 0.1 | `1e-3` | −12.097 | [−12.20, −12.02] |
| torus 100 × 0.01 (thin) | `1e-3` | +3.298 | [3.28, 3.32] |

So the walk's bracket is an enclosure of the CERTIFIED FORM's root, and of neither the residual's root nor the model's: they stand bands away from it. The second review's reading of the cause: the rounded Bernstein form's evaluation noise (its coefficients are of order `R⁴`) amplified by `1 / sine`.

Stating that bracket as the composite's reach would be unsound. The unit that narrows the composite's reach must first bound the form's evaluation rounding, or mint its bracket on the metred residual.

## Re-measured on main `3220734c95`, and built (2026-12-13)

PR 8520 (SPLICE, merged 2026-12-06, after the table above) poses the torus form about the tube's core, so the dozen-band gap is gone. The walk's bracket still is not an enclosure of the model's root. Exact rational arithmetic on the model's `f64` data (`composite::enclosure_rows`), eleven fixtures (planes at sines `10⁻²`, `10⁻³`, `0.7`; tori 100 × 0.1, 100 × 0.01, 10 × 0.01, 2 × 0.5, sines `10⁻³` to `0.7`; a 1 km cylinder at `10⁻²` and `10⁻³`):

| bracket | `f64`: encloses the exact root | `f64`: worst miss | `Interval` (point data): encloses | `Interval`: width |
|---|---|---|---|---|
| the walk's, on the form | planes only | 0.016 bands (1 km cylinder, `10⁻³`) | every fixture with a root | up to 12 219 bands (torus 100 × 0.1, `10⁻³`); the thin torus refuses |
| closed on the metred residual | planes at `10⁻²`, `10⁻³` | 0.057 bands (the same cylinder) | every fixture | 3·10⁻⁵ to 1.2 bands |

At `f64` neither adjacent-scalar bracket holds the exact root: the misses are the `f64` rounding of the form and of the residual, which DESIGN `[simple.conditioned]` does not charge at `f64`. So the brief's first option (bound the form's rounding and widen) is excluded at `f64` by that clause. The second is what the clause asks for ("a formula ... that loses digits is re-posed"), and it is what PR 9147 (`scalar/the-composite-states-its-enclosure`) builds: the bracket is minted on the residual's proved sign change, the door reads it again at its ends, and the reach is the bracket's length.
