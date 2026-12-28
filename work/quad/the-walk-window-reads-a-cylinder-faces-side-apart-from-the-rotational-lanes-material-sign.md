---
id: the-walk-window-reads-a-cylinder-faces-side-apart-from-the-rotational-lanes-material-sign
kind: issue
title: The embedding walk's window reads a cylinder face's side off its loop's chart area, a second reading beside the rotational lane's material sign that tier 3 holds the sense bit to
status: open
opened: 2026-12-20
priority: P1
cost: H
---


## Finding (2026-12-20)

From EMBED's share-nothing unit (PR 9629, `embed/share-nothing-parts`),
its second review's style finding, checked here.

**The two readings of one quantity.** Which side of its loops a cylinder
face lies on, against its sense:

- **Tier 3's** (check 6, `validate.rs`, the `CurvedSenseInverted` arm):
  - `geom_brep::props::boundary_material_sign_holding`'s closed form
    (`cylinder_material_sign`, `props/curved.rs`, the chart Green form's
    area metered as a mean width against the band);
  - where that refuses (a cylinder face with an ellipse rim:
    `NotIsoRectangle`, "route through `topo::mass_properties`"), the
    rotational quadrature lane (`quad::rotational_material_sign`,
    `props/quad/rotational.rs`, through `topo::props::quad_lane::material_sign`).
- **The walk's window** (`bounded_side_loops`, `crates/topo/src/cover.rs`):
  the shoelace of the loop's stored chart images, taken about the loop's
  first corner (`cover`'s `stretches::area_sense`). A curved image is cut
  into stretches, each adding a bound on its area from its chord off its
  rate, and the sign is decided band-free against the sense. The face cover's torus
  arm and `chart_boundary` read it too.

**What keeps them apart today.**

1. **The lane needs the at-rest policy.** It is reached through
   `AtRestPolicy::quad_lane()`. The window's door, `clearance::window_of`,
   is bound on `Certifies + CertifiedBounds` only, and
   `cover::bounded_chart_window` and `chart_boundary` on `Decide`.
   Reading the lane there carries that bound through the window's every
   caller: `Side::windows`, `min_separation`, the measure lane, and
   `boolean`'s first exit.
2. **The closed form does not read a curved rim on a cylinder.** So the
   lane is the only reading of exactly the faces the window needed one
   for.
3. **The decisions differ.**
   - Tier 3: a mean width against the band, a refusal being an exemption.
   - The window: a band-free sign, where undecided keeps the whole turn.
   Either is sound for its use. One door would have to serve both
   postures.
4. **The torus.** The lane refuses it (`QuadratureUnsupported`), and the
   window reads torus, sheet and sphere loops with straight images. No
   curved harmonic image is minted on those charts today.

**What one home would be.** One door for "the side a face's loops
encode", in `props`, read by check 6 and by the window: a closed form
where there is one, and the lane where the trims are curved. The window
would take it at the walk's certifying scalars, and keep the whole turn
where it refuses. This row is the decision on whether that is worth the
bound and the cost of a quadrature in the walk's window. EMBED's window
keeps its own reading until then.

## Decided (Ev, PR 11504, 2026-12-26)

**One reading on the lift says which side of its loops a face lies on, and
every reader asks it** (DESIGN `[topology.operators]`, `[one-way.places]`).
The one home sketched above, in `props`, is not taken: it makes a quick
search run an integration, by another rule than PR 10034's, and it cannot
answer for a torus. The designers' reports are on
`analysis/design-fork/a-loops-place-and-side`. To build:

1. **First, PR 11362** (SCALAR): a face with one edge on both sides. In the
   designers' probe `spline_trim::chart_side` refused 208 sphere faces that
   the older rules read, 202 of them `BothPoles`, which that PR is about, and
   6 `Unlifted`. After it, the same count again. It has to be zero before an
   older rule goes.
2. **The one reading**: `chart_side`, with the torus. The window,
   `chart_boundary` and `poles_held` ask it on a surface that is closed (a
   sphere, a torus, a spindle's sheet). On one with an open end they need
   only that every loop is read to close.
3. **Check 6 and `seam_refusals` ask it alone**, and the older readings go.

Two things that the designers found, each easy to get wrong:

- **All of a face's loops count**, and not its `outer` one, since a hole may
  sit in that slot. A winding that cannot be read gives the looser window,
  and is never taken for zero.
- **The reading costs more than the area rule**: 0.80 ms against 0.32 in the
  median over sphere faces, 205 ms at worst. So a face is read once and the
  answer kept, or the area is a first stage where it proves the same rule.

What the quadrature is handed is
`props-and-tier-3-each-derive-a-loops-chart-position-again`.

## A cone face too (2026-12-28, PR 12015)

A cone face's walk window reads its side by the same rule since PR 12015
(`cover::bounded_chart_window`), so whatever replaces the rule changes the cone's
window with the cylinder's. Two things are the cone's own:

- **A spline rim** leaves the side undecided, so the face takes its whole turn, as a
  cylinder's does. `cone_window_rows::a_cone_face_with_a_spline_rim_takes_the_whole_turn`
  pins that, and is to change with the reading.
- **The apex.** A loop that touches it or runs round it gives the cone no window
  whatever its side, by the slant of its images and not by this reading.
