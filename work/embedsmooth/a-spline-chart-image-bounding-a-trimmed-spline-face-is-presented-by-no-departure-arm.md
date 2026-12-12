---
id: a-spline-chart-image-bounding-a-trimmed-spline-face-is-presented-by-no-departure-arm
kind: issue
title: The departure arm presents no trimmed spline face along a spline chart image, so a fitted cap cut by a plane refuses Uncertified at their section
status: closed
opened: 2026-11-25
priority: P0
cost: H
refs: [a-trimmed-free-form-face-has-no-window-in-the-injectivity-engine]
branch: embedsmooth/spline-image
pr: 8822
closed: 2026-12-09
---


## Finding

Found by lane `embedwalk-trimmed` (branch
`embedwalk/trimmed-freeform-window`), measuring.

With a trimmed spline face given a window (the knot domain, read as
`Region::Trimmed`), the at-rest gate's ask on
`encl_curved_loft_shell::a_moved_plane_meets_a_fitted_cap_along_their_certified_section`
(sweep, the moved box: an approximated cap read as its fit, a NURBS
face, and the moved `x = 2 − T` side) gets past the window and refuses

`Uncertified { a: FaceKey(1v1), b: FaceKey(4v1), shared: Edge(EdgeKey(10v1)), arm: Departure }`

at the first cell pair across their section edge, a plane × fit trace
whose image on the cap's chart is a spline (`Pcurve::Fitted` or
`General`), no iso. `departure` (`crates/topo/src/injective.rs`) reads
`present` of both pieces `Err(Unpresented::Structural)`, so `stuck`
holds on both and the pair refuses at depth 1 (receipt: 1 split, 1
refused, 12 abandoned).

The cap's piece is `whole == false`; `present_chart`'s curved
presentation (`curved_walls`) reads a harmonic or spiric wall image
only, and a coordinate-line use is read through its `iso`, so a spline
image on a spline chart has no presentation. The plane's piece
refuses `Structural` too: its curved presentation reads no spline
section either.

Three step-import rows move the same way, from `Unsupported` ("a
free-form face with a boundary edge that is not an iso of its chart")
to `Uncertified { arm: Departure }` at an edge their trimmed spline
face shares (measured on `embed/gate-measure` with the window patched
in):

- `a_foreign_carrier_splits_at_each_c0_knot::a_knot_vertex_nothing_else_meets_survives_the_closing_join`
  (faces 5 and 6, edge 8);
- `a_foreign_carrier_splits_at_each_c0_knot::a_trim_crossing_the_knot_line_four_times_imports_in_three_pieces`
  (faces 1 and 4, edge 22);
- `an_off_iso_line_on_a_spline_wall_imports_its_general_row::the_tetrahedron_imports_and_its_diagonal_takes_a_general_row`
  (faces 1 and 2, edge 2).

## What is needed

A presentation of a face's part of a cell along a spline chart image:
the image as a graph over one chart axis across the cell (its
monotone run), with a separator vanishing on the section (the other
face's carrier where it is a plane, as `implicit_of` reads a quadric).
Until then every boolean, split or offset door that cuts a spline face
along a non-iso section mints a body the gate refuses here.

## Re-measured and traced (lane `embedsmooth/spline-image`, 2026-12-09)

Measured on `origin/main` merged into `origin/embedsmooth/orchestrator`
(`790eef130d` + main), at `f64`, by asking `topo::clearance::embedded`
of each witness's at-rest body (`topo::finish`, then
`Finished::geometric`), band `Band::linear(Tol::witness())`, depth
`DEFAULT_MAX_CELL_DEPTH`, 65 536 cell pairs, with a probe printing
`present` of both pieces and the outcome in `departure`
(`crates/topo/src/injective.rs`, `departure`, `first_order`).

| witness | before | refusal born |
|---|---|---|
| sweep `a_moved_plane_meets_a_fitted_cap_along_their_certified_section` | `Uncertified{1v1, 4v1, Edge(10v1), Departure}` | cap 1 `Structural(Vertices[6v1, 7v1])`, side 4 a `Row` |
| `a_knot_vertex_nothing_else_meets_survives_the_closing_join` | `Uncertified{5v1, 6v1, Vertex(9v1), Departure}` | both `Structural(Vertices[9v1])` |
| `a_trim_crossing_the_knot_line_four_times_imports_in_three_pieces` | `Uncertified{8v1, 11v1, Edge(17v1), Departure}` | spline 11 `Structural(Vertices[11v1])`, plane 8 a `Row` |
| `the_tetrahedron_imports_and_its_diagonal_takes_a_general_row` | `Uncertified{1v1, 2v1, Edge(2v1), Departure}` | wall 2 `Structural(Vertices[1v1])`, plane 1 a `Row` |

Every spline row in these bodies is `Pcurve::General`; none is
`Fitted`. The plane's side is no longer unpresented, as the finding
had it: since the chart curve became the stored row (`Form::Row`,
`Form::of`) a plane presents a spline section by its projected row
(`plane_curve`, `present_curved`).

**Where the refusal is born**, in two places, both on the spline face:

1. **Along the section.** `Form::of` gave a `General` or `Fitted` row
   no form (`ChartCurve::is_enclosed_only` named the projected and
   spiric cap rows only), so `present_curved` typed the side unread
   (`unread`, `Structural(Edge)`), and every corner reading that asks
   `reads_curve` of it (`reading_in`'s curved arm, `beside_curve` via
   `unread_corners`) typed the corner unread: `Structural(Vertices)` at
   the section's ends. The partner's row was then unsigned there too
   (`unsigned_by_row`), the two stuck together (`stuck_together`), and
   `first_order` refused at once, naming the shared cell.
   `Pcurve::rate_box` also refused a `Fitted` row
   (`NoSpeedBound::Fitted`, "no derivative bound is wired"), though it
   is the same net a `General` row is boxed by (`net2_rate_box`).
2. **At an iso line's corner with the section.** With (1) read, the
   sweep witness moved to `Uncertified{1v1, 3v1, Edge(9v1)}`: at vertex
   6 the cap's shared iso row 9 meets the unshared `General` row 10,
   and `reading_in`'s line arm (`Reading::Line`) admitted the cylinder,
   cone, sphere and torus only (`_ => return None`), so the corner had
   no reading on a spline chart (`beside_curve`, `Structural(Vertices)`)
   at any depth. The tetrahedron's wall and the C-prism's spline face
   refuse at the same corner shape.

## What was built (PR on `embedsmooth/spline-image`)

- `ChartCurve::is_enclosed_only` admits `General` and `Fitted`: a
  spline row is a `Form::Row`, read by its net's enclosures and rate
  boxes, zero under the graph separator by membership
  (`Along::under_graph` over its parameters), never by a value along it.
- `Pcurve::rate_box` reads a `Fitted` net as it reads a `General` one.
- `reading_in`'s line arm reads a spline chart: an iso line shared,
  the other edge a line or a row read by its enclosures, the corner
  reflex left unread (`Reflex::Unread`).
- `on_vertex` levers the two gaps by their sum, not the root of their
  squares: the root bounds the metres only on a chart whose axes are
  square, which a spline chart's (and an affine frame's) are not.

After: the sweep witness and the tetrahedron read `Embedded`. Two
witnesses stay refused, each at a corner of two spline rows, filed:
`two-shared-spline-arcs-at-a-smooth-knot-vertex-have-no-lean-so-no-corner-reading`
and
`a-corner-of-two-spline-rows-at-a-trim-crossing-is-read-but-presented-at-no-depth`.
