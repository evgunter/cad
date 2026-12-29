---
id: the-torus-carriers-value-on-a-planes-shared-curve-is-enclosed-past-the-band-at-1e-12
kind: issue
title: At ε = 1e-12 the torus carrier's value on a plane's shared curve is enclosed one to ten bands wide, so the carrier arm does not read the curve on the torus and a cell beside the torus's reflex corner is parted by no separator
status: open
opened: 2026-12-14
priority: P2
cost: M
---


## Finding

Measured by EMBEDCHART's lane `embedchart/after-torus-carrier`
(2026-12-14, main `98ddaa2650`). The probes are on the measurement
branch `embedchart/after-torus-carrier-measure` @ `50d3ee6595` (`TMP_B`,
the floor refusal traced with the carrier arm's reading), dev opt-level 1.
This is the residue at ε = 1e-12 of
`work/embedchart/a-chart-line-enclosed-wider-than-the-touch-at-interval-cuts-the-cell-at-a-reflex-corner.md`,
which closes on this measure.

**Witnesses**, all at `Interval` and `CAD_TOLERANCE_EPS=1e-12`. All are
pinned refusing in `crates/sweep/tests/a_reflex_corner_on_a_cells_side.rs`,
and all embed at the default ε and at 1e-6:

- the coaxial seam swept `π/4`, `0.7` and `0.9` (`seam_at_interval`,
  :403): `B − A` in all five poses and `A ∪ B` turned, a hundred out
  and mirrored, 24 bodies. Each refuses `Uncertified { Departure }` on a
  torus and a plane across the seam edge, `4v3`/`5v1` across `14v1` or
  `3v1`/`8v5` across `13v1`;
- the vertex on the box face, mirrored `T ∪ P` and `T − P`
  (`the_vertex_on_the_box_face_at_interval`, :485), on torus `5v3`;
- the notched half donut's `T − P` mirrored
  (`the_notched_half_donut_is_embedded_at_f64`, :535), on torus `4v1`
  against plane `7v5` across `18v1`.

**Traced.** Each refusing pair is split to the depth floor
(`Depth { max_cell_depth: 40 }`) at a torus cell beside the reflex
corner whose side lies inside the corner line's enclosure. Two
examples: the seam's `u ∈ (0.7853974143833924, 0.785398163397449)`
against the meridian `[0.7853981633974446, 0.7853981633974518]`, and
the vertex on the face's `u ∈ (4.7123859843284635, 4.71238898038469)`
against `[4.712388980384681, 4.7123889803846986]`. That cell is
unpresented, `Local(None)` at `sides_are_the_faces`
(`crates/topo/src/injective.rs:5761`), by the reading the closed
EMBEDCHART row names. Its design ruling (2026-12-06) left it as it is:
the torus carrier is that cell's reading. The plane partner is
presented, `Curve(XLo or XHi)` along the shared edge, not past it and
not run on (`past: None`, `run: None`). Its departure off the torus
carrier is decided at sine `0.80` to `1.0`.

The carrier arm (`:17704`) fails at `sign_on`'s `Zero::Curve` arm with
no `on` (`:17311`). The curve's value under the torus carrier,
`c.psi(psi)`, is enclosed symmetrically about zero, wider than the
band, so `is_zero` (`:2372`, `SELF_INTERSECTION_ON_SHARED`) does not
read it zero and the arm signs nothing:

| witness | `ψ` on the curve | band zero |
|---|---|---|
| the coaxial seam, all 24 | ±1.22e-12 to ±7.56e-12 | 1e-12 |
| notched, mirrored | ±3.58e-12 | 1e-12 |
| vertex on the face, mirrored | ±8.45e-12, ±9.75e-12 | 1e-12 |

At the default ε (band zero `1e-9`) the same enclosures read zero, and
the arm parts these pairs (PR 8652).

**Not the cause:**
- `corner_cut`'s enclosure gate (`:3595`, 38502a0886) keeps the torus
  cell's side inside the line's enclosure at every depth. That is why
  the torus is unpresented, and it does not depend on ε.
- The walk's depth floor is per cell on area, not on ε.

The ε enters only through the band that `is_zero` reads `ψ` against.

**The question for EMBED.** The enclosure of the torus implicit over a
cell's span of the curve's trig image is a few bands wide at the
tightest ε, and it varies across the seam's poses by a factor of six
at one floor cell size, so it is the curve's image's rounding, not the
cell's width, that sets it. Either `ψ`
on the curve is read tighter there (a form that cancels along the
curve, or one read per sub-span), or the pair's refusal is named for
what it is, a carrier read on a curve whose enclosure is wider than the
band. Whether the band, or a margin levered at the cell, is the right
yardstick for the curve's zero is EMBED's call (item 1 of
`work/embed/program.md`, the levers and margins of the readings).

**Reproducer:**
`CAD_TOLERANCE_EPS=1e-12 TMP_B=1 TMP_SEAM=1 <sweep all> --exact a_reflex_corner_on_a_cells_side::tmp_probe_interval_verdicts --nocapture`
on the measurement branch (about 3 min, dev opt-level 1).

## Evidence (2026-12-15, EMBEDCHART lane `embedchart/band-extent`)

**The bar on the donut's meridian plane joins the witnesses**, mirrored
`T ∪ P` and `T − P` at `Interval` and 1e-12
(`the_bar_on_the_meridian_plane_at_interval`, re-pinned to this row). A
closing torus band's `v` hull now bounds its face (`face_extent`), so the
bar's convex-vertex cell that refused it at every ε reads `Vacuous`, and
its ten `T ∪ P` / `T − P` bodies are embedded at the default ε and at
1e-6. At 1e-12 the mirrored pair refuses
`Uncertified { Departure }` across `15v1` at the shape above:
- the torus `4v1`'s cell `u ∈ (6.283183809151474, 6.283185307179587)`,
  `v ∈ (0.4115143148004417, 0.4115262990253471)`, its high `u` side an
  ulp past the meridian `u = 2π` (`15v1`) by the notch's reflex corner
  `13v1`, is `Local(None)` at `sides_are_the_faces`;
- the plane (`10v1` in `T ∪ P`, `2v9` in `T − P`) is presented,
  `Curve(YHi)` along `15v1`, not past it and not run on;
- the torus carrier's `ψ` on that curve is `±6.23e-12` against the band
  zero `1e-12`, so it is not read zero; the departure is decided at sine
  `0.9165`.

Reproducer: `CAD_TOLERANCE_EPS=1e-12 TMP_B=1 TMP_SITE=1 TMP_BAR=1 <sweep all> --exact a_reflex_corner_on_a_cells_side::tmp_probe_interval_verdicts --nocapture`
on `embedchart/band-extent-measure` (about 2 min, dev opt-level 1).

**2026-12-18, SECTCONE (PR 9577), corrected 2026-12-20 in its fix
pass: no witness leaves this row for that PR.**
`topo::injective`'s `reaching_ranges` reads a near line's edge that
leaves a vertex, by key, of a line the cell lies outside of, onto that
line's face side, its stored end meeting that line, from that line's
face-side bound. The first note here said six coaxial-seam witnesses
left for it. They did not: the coaxial seam's `B − A` as built and on
non-dyadic coordinates (in the three sweeps `π/4`, `0.7`, `0.9`) was
already embedded at 1e-12 on main without PR 9577, which re-pinned it
in `d8e78194d50` at PR 9507's reading; main's nightly 50448586029 on
`819bd42a26` is red at the old pin with `Embedded`. The PR's review
counted no cell at 1e-12 where the stop changes a reach verdict on the
seam. `seam_at_interval` pins the turned, moved-out and mirrored poses
of both ops, 18 bodies, which still refuse `Uncertified { Departure }`
(`4v3`/`5v1` across `14v1`, `3v1`/`8v5` across `13v1`). The other witnesses (the mirrored bar, the mirrored vertex on the box
face and the mirrored notched half donut) still refuse at 1e-12. The
notched half donut's other four poses, which refused at every ε at
`Interval`, are now embedded at every ε.

## Merged from `the-torus-wall-corner-body-rows-refuse-at-an-untraced-exit-since-the-plane-reads-its-spiric` (2026-12-24)

One more torus and plane body refuses `Departure` only at `Interval` and
ε 1e-12: the pierced ring turned about the generic axis, `3v1` × `6v5`
across `5v7`, pinned by `waits_on_the_plane` in
`crates/sweep/tests/a_torus_wall_corner_against_its_cutting_plane.rs`. Not
traced: that the cause is this row's (the torus carrier's value on the plane's
curve enclosed wider than the band) is a guess from its shape, and the first
thing to read. If it is another cause, file it as its own row.

**2026-12-29 (EMBEDGATE, PR 12144): the pierced ring is off the list.** Turned about
the generic axis at `Interval` and 1.37e-12 it reads `Embedded` on main
`aae50539f22`, as its other poses do, and its row pins no refusal. The other
witnesses were not run again.
