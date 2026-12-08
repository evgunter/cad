7i follow-ups, part 1. The known bodies, dovetail and ci totals are in my 7i report (7db8b7fda).

Method:
- The read: validate::folded itself (a tie at the bound reads folded), on (chord start, chord end, point), with the chord in its own loop direction on that face (face on its left).
- No-normal corners: a corner whose outward normal is not finite (a cone apex) is passed as no_normal.
- WHERE "nearest" and "the face's side" were taken: IN 3-SPACE, not the unrolling.
  - nearest = the closest point of the 3-D curve (sampled, then refined);
  - face side = sign of (P − F) · (outward(F) × tangent(F)), all in space.
  - So on cones/cylinders my T2 is the 3-space version, not the designers' unrolled one. I will add the unrolled version where it can differ (frustum heights 0.0225, 0.0231, 0.0240).

Dovetail (measured): T1 fires 8 times (4 per flat face, straight sides). T2 cannot fire there (no curved edges, 0 curved pairs). It meshes clean at δ 1e9 and 0.1. So yes, it separates T1 from T2.

Running now: crowned dovetail; pinch-tangent hole; T2 tie-vs-strict dots on walked faces; the torus control; frustum heights; N = 5 over the known bodies, cylinder, plates and the ci set; hand-split disc and ring. Part 2 when in.
