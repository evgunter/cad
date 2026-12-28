---
id: a-departures-stretch-ends-at-the-next-crossings-candidate-alone
kind: issue
title: A carrier's departure stretch ends at the next searched crossing's candidate alone
status: open
opened: 2026-12-13
priority: P2
cost: M
---


Found by the sweep of the SCALAR unit that reads a leg's section side at every candidate, 2026-12-13. BY-INSPECTION: no fixture was built, and no answer was seen to flip.

`crates/geom-brep/src/curve_face/carrier_distance.rs`, `departure`: each meeting of `cross()` is held as the stretch of parameters it holds, and an inside meeting as `(m.place.value(), m.place.value())`, its candidate alone. The stretch the departure reads runs from the end's own meeting to the next one, so where the next meeting is a searched crossing (a ring composite's, a line's crossing of a spline chart), the stretch ends at the candidate, not at the far end of the bracket every candidate lies in (`Proposal::bracket`, `Place::decide_each`). DL5.2 (`crates/geom-core/README.md`, as ruled on PR 8145) has a reader decide for every candidate the door could store, or refuse.

At `f64` the bracket is one or two adjacent scalars, so the stretch's end moves by an ulp of the parameter; whether any departure answer turns on it is unmeasured. What it needs: the stretch read to the bracket's near end (every candidate's stretch holds it), or a row showing why the candidate's end is every candidate's.

*2026-12-14, re-assessed on PR 9147's F1 head `ad27299cd` (merged into PR 9176), raised to P2:* PR 9176's review argued that on an adjacent `f64` bracket the departure cannot read past the true root: a sample past it must be a scalar inside the bracket, which is only the candidate, and the candidate reads in band on the surface. F1 removes that premise for shallow crossings. A crossing it judges ill-posed is held in the band's bracket at `f64`, measured `2.0·10⁻⁵` m along a straight spline edge crossing a plane at a sine of `10⁻³` (against `1.7·10⁻¹⁶` m at sines of `10⁻²` and up). So `departure`'s stretch ends at a candidate with up to half that length of the edge on either side of it where the true root may stand. Not measured: whether any departure answer turns on it. Still BY-INSPECTION for the departure itself, with no fixture.
