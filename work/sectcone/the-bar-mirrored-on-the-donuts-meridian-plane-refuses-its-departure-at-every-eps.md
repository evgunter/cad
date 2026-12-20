---
id: the-bar-mirrored-on-the-donuts-meridian-plane-refuses-its-departure-at-every-eps
kind: issue
title: Regression from plane × torus on the section value — the bar on the donut's meridian plane, mirrored, refuses its departure across the shared meridian at Interval at the default ε and 1e-6, where main embeds it
status: closed
pr: 9577
closed: 2026-12-18
opened: 2026-12-17
priority: P1
cost: M
refs: [the-torus-carriers-value-on-a-planes-shared-curve-is-enclosed-past-the-band-at-1e-12, the-plane-torus-conic-pairs-on-the-section-value]
branch: sectcone/mirrored-bar
---



Found by the U2 lane (`sectcone/plane-torus-on-the-value`, PR 9507).
That lane builds the closed plane × torus poses on the section value
and seats their germs on the carried lane by foot parameter.

**The row.** `sweep::all a_reflex_corner_on_a_cells_side::the_bar_on_the_meridian_plane_at_interval`.
The ring torus `(2, ½)` about `y` and the bar `[−3, 3] × [0.2, 1.2] × [0, 3]`,
built at `Interval`. Two ops refuse when mirrored across the generic
plane:

- `T ∪ P` refuses as `Uncertified { a: 4v1 (torus), b: 10v1 (plane z = 0), shared: Edge(17v1), arm: Departure }`;
- `T − P` refuses the same way, on `4v1` against `6v5`.

Both refuse at the default ε and at 1e-6. Every other op and pose is
embedded. At 1e-12 the same two were already pinned
(`the-torus-carriers-value-on-a-planes-shared-curve-is-enclosed-past-the-band-at-1e-12`).
At base `7a535d6ba` they are embedded at the default ε and at 1e-6.

**What differs.** The results were dumped at `Interval`, `T ∪ P`, as
built and mirrored, at the default ε. The helper branches were
`sectcone/plane-torus-on-the-value-diag` and `-diag-base` (runs
50005660173 and 50005663439). The two bodies have the same faces,
edges and curve kinds, and the same vertex points. Only four curves
differ: the two meridian arcs on `z = 0` and the two concentric arcs
on `y = 0.2`. On each, the selector's witness point moves by
ulp-level amounts, and the circle's enclosure is tighter on the head.
For the mirrored meridian `27v5`, the edge `17v1`'s curve:

| | base | head |
|---|---|---|
| `param_start` | `[−9.8e-15, 7.5e-15]` | `[−5.3e-15, 2.7e-15]` |
| `param_end` width | `5.6e-14` | `1.6e-14` |
| `max_residual` | `2.7e-14` | `1.06e-14` |

So the body is the same body, enclosed tighter, and the embedding
door no longer certifies the departure across the meridian.

**A regression of PR 9507 at the default ε and at 1e-6.** Main
certifies both bodies `Embedded` at those ε (reviewer's run
50044699772 at the merge base; re-taken on main `65325dabb`, below).
This is a capability the PR loses, not a pin of main's stop.

**Traced (fix pass, 2026-12-17, default ε, `T ∪ P` mirrored).** The
embedding walk (`topo::clearance`, the departure arm,
`injective::first_order`) was instrumented on main `65325dabb` and on
the PR's head `9fc6647d8`, with the same patch, and the torus cells
holding the vertex `7v1` (the meridian `17v1` meeting the torus's top
seam `v = π/2`) were followed against the plane `10v1`:

- **Main** certifies the pair at split depth 10. The torus cell
  `u ∈ [8.6394, 9.424777960769378]`, `v ∈ [π/4, 1.5707963267950389]`
  is presented with its side `u = hi` on the meridian
  (`Zero::Side(XHi, Along { edges: [17v1], whole: true, stops: [7v1] })`),
  the plane is the unpresented side, and the plane's carrier signs the
  torus piece (`At(Positive, [0.49, 1.66])`).
- **The head** never presents that torus cell. From depth 30 to the
  floor (78) every torus cell at `7v1` reads `Err(Local(None))`; the
  plane is presented with its curve read on past the vertex
  (`Zero::Curve` with `past: Some(_)`), which the carrier arm never
  reads (`sign_on`, `past_read` with no partner). The pair splits on
  `Departure` to the depth floor and refuses.
- The torus face's chart window differs at that corner. Main's window
  ends at `u = 9.424777960769378` (`3π − 2e-15`) and
  `v = 1.5707963267950389` (`π/2 + 1.4e-13`); the head's at
  `u = 9.424777960769386` (`3π + 6e-15`) and `v = 1.5707963267960838`
  (`π/2 + 1.2e-12`). So on the head the window's side at the vertex
  lies past the meridian, and the cell beside it holds more boundary
  than the presentation reads at every depth.

**Not traced (the hour ran out):** which of the face's boundary
enclosures sets the wider window corner on the head. The meridian's
own 3D enclosure is tighter (the table above), so the candidates are
its chart curve (now a `Harmonic` row over the circle the section
value mints, `MeridianCircles`, whose frame and parameter origin are
the closed form's, not the frame lane's) or the vertex `7v1`'s
enclosure as that curve's end. A fix on this PR's side would mint the
meridian circles so the torus chart reads them as tightly as the frame
lane's did; a fix on EMBED's side would present a cell whose side lies
within the band past a shared edge's chart line. Neither was tried.

**Held:** the row pins the mirrored `T ∪ P` and `T − P` refusing on a
plane and a torus at every ε (`mirrored_pose`), not only at 1e-12. The
pin at the default ε and at 1e-6 holds a regression, and comes out
with its fix.

**The question** is which side owes the fix: the meridian circles'
chart reading (SECTCONE, this item) or the presentation of a cell whose
window side lies just past a shared edge (EMBED).

## Traced and fixed (2026-12-18, lane `sectcone/mirrored-bar`)

**The trace's question had a different answer.** The wider corner is
not the face's window. Instrumented on the head (`757137dc6e`) and on
PR 9507's merge base (`b80710906e`, probe branch
`sectcone/mirrored-bar-probe1`, runs 50247543493, 50249214842 and
50252907434), the band `4v1`'s chart window is the same on both:
`u ∈ (3π/2, 7π/2)`, its `v` end `π/2 + 1.2e-12` on the head and
`π/2 + 1.27e-12` on the base. That `v` end is the window's chord slack
(its allowance is the band's widest row envelope, the concentric row
`10v5`'s: `1.87e-13` on the head, `1.84e-13` on the base). The cell corner the fix pass read
as the window (`u = 9.424777960769386`) is a cut.

**What moved is the walk's first cut.** The meridian `17v1`'s chart
line `u = 3π` is enclosed in `[9.424777960769372, 9.424777960769386]`
on the head (width `1.4e-14`), against `[9.42477796076937,
9.424777960769388]` on the base. At the band's whole window the walk
cuts at the reflex corner `11v1` (`topo::injective`'s `corner_cut`):
on the head the tighter line passes `line_on_side`'s touch
(`few_ulps(3π) = 1.67e-14`), and the cut lands on its far bound
`9.424777960769386`; on the base the corner is not read, and the cut
is the midpoint `9.424777960769383`, inside the line's enclosure.

**Why the head's off-face half refuses at every depth.** The half on
the meridian's non-face side reaches the convex vertex `7v1`, where the
meridian meets the band's parallel `v = π/2`. Its cells beside `7v1`
read the meridian as `outside` (within the touch) and the parallel as
`beside`, cutting the cell (the window's `v` end lies `1.2e-12` past it).
The parallel's edge leaves `7v1` onto the meridian's face side, but its
stored `u` range starts at its own reading of `7v1`, inside the
meridian's enclosure and so inside the cell's span past `meets`'s
inward concession: the parallel reads as reaching the cell, clips it at
`v = π/2`, its edges do not cover the cell's side, and the cell is
`Local` at every depth. On the base the midpoint cut leaves the cell's
side short of the parallel's start, and the cell is presented whole.
With `corner_cut` switched off on the head, both ops embed.

**So SECTCONE's side could not close it.** The head's meridian is the
tighter and the better-centred enclosure; widening it again would only
move the cut off the corner. The fix is in the presentation, EMBEDCHART's
ground in `topo/src/injective.rs`.

**The fix.** `present_chart_in`'s near lines read their reach through
`reaching_ranges`: an edge's range is stopped where it leaves a vertex,
by key, of a line the cell lies outside of, onto that line's face side,
at that line's bound on its face side, where the edge's stored end
there meets the line's enclosure. That is the joint concession
`run_on` already makes the other way (two readings of one vertex, by
key). An edge leaving a reflex corner into the cell keeps its whole
range, and so do one whose vertex is not the outside line's and one
whose stored end lies off the line. The
off-face cells beside `7v1` now read `Vacuous` through `vacuous`'s
run-on.

**Rows.** `the_bar_on_the_meridian_plane_at_interval` pins the mirrored
`T ∪ P` and `T − P` at 1e-12 alone again (`mirrored_and_tight`): both
embed at the default ε and at 1e-6. At 1e-12 they still refuse as the
1e-12 item says. The same reading frees the notched half donut's four
unmirrored poses at every ε (its pin narrowed in the same file; note on
EMBEDSMOOTH's joint row). The coaxial seam's `B − A` as built and on
non-dyadic coordinates embeds at 1e-12, but not for this fix: main had
already re-pinned it at PR 9507's reading (`d8e78194d50`; main's nightly
50448586029 was red at the old pin with `Embedded`), and the PR's review
counted no seam cell at 1e-12 where the stop changes a reach verdict.
New unit rows in `topo` `injective::presentation_rows`:
`a_cell_beside_a_convex_corner_its_other_edge_is_stored_into_is_vacuous`
(both corners of the bottom edge, both sheets, an edge stored off its
line), `an_edge_stopped_at_a_corner_reaches_a_cell_a_turn_round` and
`an_edge_leaving_a_reflex_corner_into_a_cell_keeps_its_range`.
