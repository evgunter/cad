---
id: two-composite-end-arms-decide-on-by-a-length-along-the-crossing
kind: issue
title: Two of the composite walk's end arms decide the end's meeting by a length along the carrier, which the crossing's sine enters (DL5.2)
status: open
opened: 2026-12-22
priority: P2
cost: M
---


Found by the review of PR 9771 (its MINOR 4). That PR gave both arms' answers a sound arc (below) and left what they decide by.

DL5.2 (`crates/geom-core/README.md`) asks where a crossing's root stands against an end of the model, in a form the crossing's sine does not enter: whether the end's point lies within the band of the surface. PR 9771 re-posed `past_the_end` and the zero arm of `near_end` that way. Two arms of `near_end` (`crates/geom-brep/src/curve_face/composite/walk.rs`) still decide by a length along the carrier, under `spline_composite_end_stretch`:

- **The opposite-sign arm.** A located crossing is the end's meeting where the end's point reads ON and `reach_to_end * speed` (the bracket's far end from the span's end, along the carrier) is decided within the band's zero. At a shallow sine an end within ε of the surface can stand many bands along from its crossing, which is then proposed as a crossing beside the end.
- **The unproved-sign arm** (an `Interval` straddle). The end's meeting is decided by the chord over the end's stretch, and the end's own point is not asked. The fixture of `a-recorded-ends-shallow-meeting-refuses-since-its-window-became-a-run` (a 1 km cylinder met at the sine `10⁻⁴`, `ε = 10⁻⁹`) still refuses here at `Interval`, where `f64` answers the end's meeting.

**Their arcs.** The unproved-sign arm, and the opposite-sign arm where the residual closes no bracket, took the band's escalation over the carrier's least speed (`past_the_end_reach`) as their outward arc. The second review of PR 9771 showed that short: at `Interval`, a cubic flattening onto a 1 km cylinder (`ε = 10⁻⁹`, its stop `0.003` of a band off) answered an arc of `1.0·10⁻⁸` m with the root `2.19·10⁻²` m away. PR 9771 deletes that function. Both arms now take `walk::outward`'s bound and refuse `Tangency` where it has none.

**What would close it.** Each arm asks the end's own distance (`spline_composite_root_on`) and answers the end's meeting with an arc that holds the crossing, or refuses typed. An end the band reads in its gap stays with `[ev]` PR 9733. Rows: the fixture above at `Interval`, and an end read ON whose located crossing stands past the band along the carrier.
