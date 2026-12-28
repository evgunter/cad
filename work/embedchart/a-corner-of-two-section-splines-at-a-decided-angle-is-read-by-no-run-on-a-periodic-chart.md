---
id: a-corner-of-two-section-splines-at-a-decided-angle-is-read-by-no-run-on-a-periodic-chart
kind: issue
title: A corner of two section curves, neither held on a chart axis, has no reading whose zero stops at the vertex, so two valid bodies refuse Departure
status: open
opened: 2026-12-23
priority: P0
cost: M
refs: [two-faces-each-read-by-a-run-past-one-shared-edge-at-its-vertex-are-parted-by-no-separator]
---

## Finding

From `embedgate/one-shared-run` (2026-12-23, f64, ε 1e-9, main
`5b766bc820`). `reading_in`'s one-shared curved arm
(`crates/topo/src/injective.rs`) reads a shared curve and its unshared next
as one run on a chart with a periodic axis only where the two meet at a
straight angle (`shared_run`). At a decided angle it keeps the curve's own
reading, and for a section spline that reads nothing: its row has no form
past the vertex (`Through::stops`), so it is never read alone past a curved
next edge. The corner is read in no cell.

**Bodies that reach it**, with the straight angle read:

| body | face, vertex | lean (m) |
|---|---|---|
| `sweep::all tang_circle_cylinder::a_tilted_rod_through_a_rim_builds_at_its_sliced_volume`, ∪ | cylinder 4v3 at 9v1 | 0.418 |
| the same, `∖` | cylinder 1v3 at 16v1 | 0.073 |
| `sweep::all conic_edge_curved_face::a_rim_crossing_builds_in_every_op` | sphere 3v5 at 10v1 | not logged |

These are vertices where three surfaces meet, each pair along its own
section edge, so each of the two faces sharing one edge leaves the vertex
along another of its own.

## Why it was left

The run's region argument (`past_read`, "a curve run on along the next
edge") reads no angle, so it covers this corner. What stops the bodies is
the separator. With the lean dropped in a scratch build both faces are
presented, each by a run on past the one shared edge along a different
edge, and the pair splits to the depth floor:
`two-faces-each-read-by-a-run-past-one-shared-edge-at-its-vertex-are-parted-by-no-separator`.
Nothing measured was freed.

That row's fix reads such a corner a second time over the axis the next edge
is held on. Neither edge here is a coordinate line, so it does not reach this
one; what is left is `a-corner-whose-other-edge-is-on-neither-chart-axis-has-no-second-reading`,
merged below.

## What a fix needs

A second reading of this corner, or a separator, first. Then the lean gate can go: argue the reflex corner (the
run's zero turns there and the face is over a straight angle) and measure
the cost of a corner that is `Local` at every depth where it is `Structural`
today.

## Merged from `a-corner-whose-other-edge-is-on-neither-chart-axis-has-no-second-reading` (2026-12-24)

The second reading that is missing. Where a face turns off a shared section at
an obtuse corner, the curve reading takes the two edges as one run, so its
zero is past the vertex along the next edge. A partner that runs straight on
has its zero past the vertex too, and no separator holds both.
`across_the_line` (`crates/topo/src/injective.rs`) gives a second reading over
the axis that the next edge is held on, where the zero stops at the vertex. It
needs a coordinate line, and a second section or a spiric is none.

With the corner above read as well (a scratch build), the pairs that stop
there are the tilted rod through a rim (∪, cylinders `8v3` and `11v1` at 10v1)
and the rim crossing (sphere `3v5` and cylinder `4v1` at 10v1).

One way: a chart sheared so that the next edge has no width. Whether the
graph's signs survive the shear is not looked at.

## A section spline against a spiric, and a door that asks (2026-12-24)

From the rest ask's hunt, on main `f268050575`, f64, ε 1e-9. The next edge need
not be a spline. The box `x` 16 to 40, `y` −32 to 8, `z` −2 to 10 mm less the
donut `R = 20 mm`, `r = 5 mm` (parted at its equators) has the corner on the
donut's face: the plane `x` = 16 leaves a section spline (shared), the plane `y`
= 8 a spiric, and they meet at about 95 degrees on the face's side. The torus is
`Local` in every cell that reaches it, the plane is presented, and the pair
splits to the depth floor.

**A draft refuses it at `f64`.** With the box's `−y` side drafted by 2 degrees,
which touches the donut nowhere, `topo::draft_faces` answers

    InterferenceUncertified { wall: 11v3, other: 2v3,
      refusal: Uncertified { shared: Edge(29v1), arm: Departure } }

so the row is P0. Asked whole at rest, at 20 mm: the donut ∩ the box with `y`
from −12 (`2v11`, torus `7v1`, Edge 14v5, 4 s), and that box ∖ the donut (torus
`3v3`, `6v1`, Edge 20v3, 4 s).

The angle past a half turn, on the same donut united with the box, is
`a-torus-corner-of-a-section-row-and-a-spiric-wall-at-a-reflex-angle-is-read-by-no-corner`.
That the exit is this row's is read off `graph_read` and the cells, which close
on the corner; the exit itself was not logged.

## Read 2026-12-26 (nothing run)

- The exit, read in `graph_read` (`crates/topo/src/injective.rs`), its arm
  for a curved other edge: the curve is kept alone only where
  `leaves == Leaves::Face && !th.stops`. A section spline has `th.stops`, so
  it falls to `!runs_on`, which on a periodic chart returns `None` unless the
  corner is reflex. `None` there would give the `Local` that the row reports,
  though the `None` answers above it would too.
- The same branch answers `Structural` for `Leaves::Reflex`, which fits the
  spiric corner of the sibling row on 265 to 270 degrees.
- On the sheared chart: `Presented` can already carry one. `Map::Affine` is
  what `quadrant` presents in, and `Map` has the chain rule for the jets.
  But `graph_read` works on a chart axis (`column: Axis`), and `Form::psi`
  and `rate` read chart axes, so a sheared column is new work in the curve
  reading, not in the separator. The shear already in the file (the wall
  test's `ℓ = b − m·a`) reads harmonic charts only.
- Order of arms: `across_the_line` is asked only when the first readings are
  both presented and not parted, so a second reading put there also needs
  the first one opened at the exit above.

## What PR 10438 reads, and what is left (2026-12-24)

A corner under a straight angle is read in columns along its next edge, no curve
read past its end (`injective::along_the_next_edge`), whether that edge is a
spline, a spiric or a line. Where it is reflex it stays unread, and the pair is
parted by the unread face's surface: the other face's side is a shared row, zero
there by tier 3's fact that this face's image of the edge lies on that surface
(`Tier3Facts::on_surface`, `edges_on_its_surface`).

`f64`, ε 1e-9, against main `b077d375014`:
- the two bodies this row was opened for are `Embedded` in every op
  (`sweep::all a_corner_of_two_section_splines_is_embedded`, one op of each);
- the box less the donut, above, is `Embedded` after 323 splits, where main
  refuses after 1,397.

**Left, and why this stays open**: the box with `y` from −12, both `∩` the donut
and less it. The pair at the edge named above is parted. Each body now refuses
`Departure` at a **vertex shared alone**, `22v1`: faces `4v3` and `6v1` after 246
splits, `5v3` and `11v1` after 283. Main refuses both too, at the edges `28v1` and
`29v1`, after 442 and 517. That is another reading's, and which corner is
unread there was not traced. The draft was not asked again.
