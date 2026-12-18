---
id: the-bar-mirrored-on-the-donuts-meridian-plane-refuses-its-departure-at-every-eps
kind: issue
title: Regression from plane × torus on the section value — the bar on the donut's meridian plane, mirrored, refuses its departure across the shared meridian at Interval at the default ε and 1e-6, where main embeds it
status: dispatched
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
