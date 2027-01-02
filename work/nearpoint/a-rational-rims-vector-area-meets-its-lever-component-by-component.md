---
id: a-rational-rims-vector-area-meets-its-lever-component-by-component
kind: issue
title: A rational rim's vector area meets a flux's lever component by component, so a turned cap carries a width that is not the flux's
status: open
opened: 2027-01-02
---

Left over from `main-red-the-turned-cuts-pads-pass-their-pins-since-a-plane-reads-its-strip`
(PR 12482), which cured the same thing for a spiric. Read from the code, and
not run.

A flux reads `lever·A⃗`. Where a term's width is one scalar along one direction
`n`, its width in the flux is `|lever·n|` of the scalar's, and a sum over the
components carries `Σₖ |leverₖ·nₖ|` of it. For a flat cap the lever lies in
the cap's own plane, so `lever·n` is zero and all of that width is spurious.
It is small while the cap stands square to the axes, and grows with the way to
the point that the flux is read about once the cap is turned.

A spiric states its plane, so `spiric::SpiricArea` dots the lever with the
plane's normal first. A rational rim does not: `RationalEdgeQ` holds control
points, and its integrand `B × B′/w²` is summed by component. Both readers of
it meet the lever component by component:

- the plane and cone cap, `face_bounds` (`crates/geom-brep/src/props/spiric.rs`),
  the loop over `face.rationals`;
- the torus's chart term, `chart_term_at`
  (`crates/geom-brep/src/props/quad/rotational.rs`), the loop over
  `term.rationals`.

So a lofted or swept wall's flat cap, turned off the axes and far from its
shell's point, should read a wider pad than the same cap left square.

A cure can dot the lever into the integrand, `lever·(B × B′)/w²`, one scalar
quadrature a lever, where the lever is known before the rule runs (the strip
sum is read that way already, `rational_strip`). The area keeps its own, along
the cap's normal. That also covers a rim that is not planar.

## Done when

A rational rim's cap turned off the axes reads the pad that it reads square to
them, and a row pins it, as
`a_lever_in_the_caps_plane_meets_none_of_the_moments_width` does for a spiric.
