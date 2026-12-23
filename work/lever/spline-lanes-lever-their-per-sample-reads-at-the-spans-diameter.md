---
id: spline-lanes-lever-their-per-sample-reads-at-the-spans-diameter
kind: issue
title: the spline lanes lever each sample's transversality at the span's diameter from below, not at its reach from that sample
status: closed
opened: 2026-11-23
priority: P1
cost: H
closed: 2026-12-22
---


Part two of `work/oneround/diameter-levers-of-a-datum-read-at-a-point.md`, cut from it by `oneround/reach-from-the-read-point` (PR 7661), which converted the sites whose read point is in hand. In each site below, one lever is handed into a lane, and the lane makes its own read points (samples, roots) from it. So the honest arm, the span's reach from each read point, can only be read inside the lane. Lines are on `main` at `fce2fbd91`.

**The sites.**

- **`crates/geom-brep/src/certify.rs` (about :5654).** `let extent = crate::edge_extent_inf(&spec.carrier, t0, t1)` is handed to the residual × NURBS lane.
  - **Per-sample transversality.** Each sample's transversality is read at the sample, levered at `extent`, and a definite sign is acted on. It is owed the span's reach from the sample, from below.
  - **The tube.** `extent` also sizes the lane's uniqueness tube, which is a whole-span datum and stays a diameter.
- **`crates/geom-brep/src/edge_nurbs.rs` (about :2152).** The tube's `edge_extent_inf(&carrier, p0, p1)` is handed to `ssi::certify::certify_branch` (`Limbs::Tube`). Read which of that lane's readings are per sample and which are of the whole span.
- **`geom_brep::boundary_section`.** It is reached from `topo::offset_derive::plane_spline_root` (the spline arm of the corner root, through `replace_face::corner_arm` and `root_along`) and from `level_row`.
  - It isolates the plane's roots along a spline over the whole carrier, and levers each root's graze at the one `extent` handed in.
  - The graze is read at the root, and its consumers act on both signs (the analytic arm's reading, PR 7661).
- **`crates/topo/src/boolean/contact_verify.rs` (about :339).** `edge_extent_sup` caps the tangent schedule's angular margins at each sample. It is from above: sound, but loose by up to the ratio of the diameter to the reach.

**What each lane would have to take.** The carrier and its span (or its cover over the span) in place of one lever. Each read point then reads `geom_brep::span_reach_bounds(carrier, span, point)` (or `topo::cover::piece_reach_bounds`) and takes the bound its verdict is owed: from below where a definite transversality is acted on, from above where a Zero is, and both where both are. The tubes keep the whole span's extent.

**Which bodies' admission it decides.**
- **`certify.rs` and `edge_nurbs.rs`:** the spline certificate, so which NURBS intersection edges certify. A shorter arm refuses more, so a body the base admitted can be refused. Each such body is owed a report: the old lever, the new one, and whether the old admission was right.
- **`boundary_section`:** an offset door's corners on spline edges, i.e. whether a face move succeeds.
- **`contact_verify`:** whether a declared tangent contact verifies. From above, it only tightens toward admitting.

**What a row needs.** A sample (or root) at a span's middle whose reading sits between the thresholds the reach and the diameter give, as PR 7661's rows do for the analytic arm.

**Read against PR 7948 before dispatch (orchestrator, 2026-12-01).** "Owed the span's reach from the sample, from below" is what PR 7661's rule gave. Under PR 7948's text (decision approved by Ev on 2026-12-01, wording still with Ev) a tilt times a length is a point's own stand-off only where the point stands at that length from the line and moves squarely across the other carrier, which a sample of a spline span does not; elsewhere a tilt times the cover's far distance is a width about what the datum reads at the site, and proves claims about every point. So for each site above the spec first says which claim the lane's definite transversality is acted on as (every point of the span past the band, or apart at a known point) and reads the lever that claim is owed. This is the same question as the parked row `a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray` asks of a corner's curved edge, and the unit is specified with it, after PR 7948's wording is settled.

**Recast by the design fork on the scoping's §5 Q2 (orchestrator, 2026-12-19; `[ev]` PR 9594).** Three designers agree that the row is not dispatched as written.
- **A sample's read is a licence.** Its definite sine licenses the residual-to-distance conversion at that sample, held at a budget read from below. It proves nothing about the span. So the "which claim" question above is answered "none", and no read point needs the span's reach for soundness.
- **Whole-span transversality is the tube's.** The Intersection class's whole-span transversality, against `TangentIntersection`, is an every-point claim, and only a bound over the cover, the lane's uniqueness tube, proves it. Seven samples prove it at seven points.

What the row lands:
- A check, per lane above, that the class's whole-span transversality rests on the tube (`tube_separated`, the residual × NURBS tube, `certify_branch`'s `Limbs::Tube`) and not on the samples. Neither the fork nor this row has checked which analytic lanes run no tube. A lane found resting on samples alone is a defect of its own, named and filed.

What the row does not land:
- **The per-sample budget's length:** `a-spline-samples-budget-is-a-length-across-the-edge`, beside README Open item 1. Nothing here waits on it.
- **`boundary_section`'s root graze:** under PR 9594 it is either a licence (its refusal then names no pose) or a claim proved at the swing. It goes with `the-offset-doors-pose-words-claim-more-than-their-arms-prove`.
- **`contact_verify`:** sound from above, so it stays as it is.

Ev approved PR 9594 on 2026-12-19. The unit is `oneround/spline-tube-check`, off PR 7948's branch: an audit of what each lane's whole-span transversality rests on, then the pins.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).

**Closed by `oneround/spline-tube-check` (2026-12-22).** The audit read each lane's whole-span reading with that reading disabled.
- **Two analytic surfaces with a NURBS carrier** rest on `tube_bounds`, else `certify_branch`'s `Limbs::Tube`; a row already pinned both.
- **Residual × NURBS** (the chart tube) and **NURBS × NURBS** (the two-chart tube) rest on their tubes. `an_intersections_crossing_between_samples_is_read_over_its_span` pins both with an edge whose samples all read transversal (slow set: each refusal walks limb 3's rungs).
- **A shared row** rests on its row reading; nine rows pin it.
- **Two analytic surfaces with a closed-form carrier** rest on `edge_contact`'s whole-edge reading where it decides, and the same file pins its `ContactTurns` arm at the certificate. Where the reading is in band or unread, the edge rests on its samples alone. That is the ratified refusal `work/embedsmooth/an-unread-edge-is-left-unmarked-not-refused-at-rest.md` waits on (PR 9374, question 2), not a new row; the audit's witness, a plane and a nearly upright cylinder, was handed to it.
