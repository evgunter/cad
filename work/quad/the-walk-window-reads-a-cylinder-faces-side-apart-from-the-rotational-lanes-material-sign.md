---
id: the-walk-window-reads-a-cylinder-faces-side-apart-from-the-rotational-lanes-material-sign
kind: issue
title: The embedding walk's window reads a cylinder face's side off its loop's chart area, a second reading beside the rotational lane's material sign that tier 3 holds the sense bit to
status: open
opened: 2026-12-20
priority: P1
cost: H
design: true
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
