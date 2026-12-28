---
id: a-cylinder-or-cone-reflex-line-corner-is-read-by-no-run
kind: issue
title: A reflex line corner on a cylinder or a cone (the shared line, the curve leaving onto its other side) is read by no run, where a plane's and a torus's are
status: open
opened: 2026-12-02
priority: P2
cost: E
---


## Finding

Found by `embedchart/torus-wall-corner`'s §5 sweep. `present_corner`
reads a corner from its shared line. Where the curve is not decided
onto the line's face side, it falls back to the two edges read as one
run by the curve (`run_from_line`, `Corner::run`). That fallback runs
on a plane (`Reading::PlaneLine`) and on a torus (`Reading::Line` with
a wall image). On a cylinder (`Reading::Line` with a harmonic image)
and on a cone (a focal image, which `Form::of` reads as no curve) it
does not: `present_corner`'s `Reading::Line` arm returns the line
reading's `Structural` for a reflex corner.

The run argument (`present_corner`, "one run through the vertex") is
written for any chart and any curve `present_curved` reads, so a
cylinder's harmonic curve is covered by it. The cylinder was not
opened in that unit because nothing measured needed it, and it would
move certificates on EMBEDCORNER's and EMBED's cylinder witnesses.
The unit row pinning the cylinder's reflex line corner as read by none
(`presentation_rows::…ruling_corner` reflex, "the reflex corner is
read by none") is the row to re-pin when it is opened.

The cone needs a focal image read as a curve first
(`work/embedcone/a-cones-section-arc-is-presented-as-a-curve-by-no-reading.md`).

## 2026-12-06 (EMBED): measured on a cylinder's straight-angle corner, for whoever takes this row

From EMBED's corner measurement (`embed/corner-run-probe` @
`8544713ca0`, `probes/corner-run/README.md`; switch `CR_RUN`: the
Cylinder arm of `reading_in` gives `Reflex::OneRun` where the other
edge is not straight and its row is harmonic or projected).

- **A limit.** With the switch on, the run still did not present the
  corner measured (cylinder `12v1`, vertex `14v1`, of "the box corner
  leaning square"). `run_from_line` runs, `reads_curve` holds, and
  `present_curved(.., OnShared::Run)` refuses `Local` at every cell:
  the shared arc is 5.2e-8 m long, and the run arm's clearing admits
  no far end of the shared edge (`13v1`) nor the wall beside it
  (`25v1`) in its rectangle. So a corner on a shared edge shorter
  than a cell at the depth floor is not presented by the run at any
  depth.
- **Two pins move.** Over 588 topo tests (filter
  `corner|reflex|presentation|run_`), the switch adds two failures,
  both pins that assert no reading presents the corner, both now
  presented by the run:
  `presentation_rows::a_curve_tangent_to_a_rim_at_the_corner_is_not_read_by_the_line`
  and
  `presentation_rows::a_curve_that_rises_back_across_the_rim_is_not_read_by_the_line`.
  Their docs say "Red if `leaves_line` admits …", so they guard the
  line reading by asserting that nothing reads the corner. Three
  designers read both fixtures by hand and judge the run's region to
  be the face's in each (likely; not measured). The unit that wires
  the run re-words them as pins of which reading took the corner,
  each still red under its line-admission mutant, and adds a row
  checking the run's region there.
- **Not checked:** the run's handling of copies a whole turn on, on a
  periodic axis.
- **Sequencing.** EMBED's unit
  `work/embed/a-straight-angle-corner-of-one-face-is-read-one-order-up`
  reads a straight-angle corner one order up first and leaves this
  row's wiring alone. It moves three plane pins from the run to the
  line reading and keeps a bend-away twin of each on the run.

## Re-measured 2026-12-17 on `bf4bee2c0d` (`embedchart/p2-triage`)

STILL. On main the pin
`injective::presentation_rows::a_rulings_corner_is_read_by_the_line_only_where_the_curve_leaves_into_the_face`
still asserts that the cylinder's reflex ruling corner is read by none,
and it passes. So do the two pins EMBED named,
`a_curve_tangent_to_a_rim_at_the_corner_is_not_read_by_the_line` and
`a_curve_that_rises_back_across_the_rim_is_not_read_by_the_line`.

## Read 2026-12-26 (nothing run)

- "The cone needs a focal image read as a curve first" is out of date. That
  row (`a-cones-section-arc-is-presented-as-a-curve-by-no-reading`) is closed
  by PR 8806, and `Form::of` in `crates/topo/src/injective.rs` now reads a
  focal image on a cone by its enclosures (`ChartCurve::enclosed_on`).
- So cylinder and cone are now blocked at the same place only: the `reflex`
  match at the end of `reading_in`, where a cylinder's harmonic or projected
  curve and a cone's focal or projected one give `Reflex::Unread`.
- In the same match a sphere, and a torus beside a projected row, are
  `Unread` too. `Reflex::OneRun` is given only to a torus's parallel beside
  a wall image, so the title's "a torus's are" holds for that case alone.
