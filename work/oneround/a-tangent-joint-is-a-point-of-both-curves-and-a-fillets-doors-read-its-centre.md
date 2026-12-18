---
id: a-tangent-joint-is-a-point-of-both-curves-and-a-fillets-doors-read-its-centre
kind: unit
title: a tangent joint is a point of both curves and a fillet's doors read its centre
status: dispatched
opened: 2026-12-11
priority: P1
cost: H
design: true
branch: oneround/fillet-centre
refs: [9013]
---


Question 3 of the re-posing census (`site-rounding-charges-owed-a-re-posing`, unit U10's design question): a fillet against a circular leg whose offset circle shrinks to a point. Three designers agreed after four rounds (the rounds are in `log.md`, 2026-12-11); the one sentence it adds to DESIGN `[placement.frame]` is with Ev on the `[ev]` PR this row's `refs` names. The unit builds on the recommendation and merges only after Ev's answer.

## The state to build

Terms: a circular leg of radius R about O; a fillet of radius r about P; ρ the leg's signed offset radius (R ∓ r), so |OP| = |ρ|; the joint is the stored tangent point, O pushed out along P − O to the leg.

- The fillet's centre is placed by geom-core's `Circles` (the product of the clearances the gates already decided), not by differences of squares.
- `LEVER_ULPS`, the least-lever law, its tripwire test and `FilletOffsetLeverTooShort` go. Nothing estimates rounding in their place.
- ρ is classified once on every circular leg (both legs; arc × arc and line × arc). Zero, or within the band, refuses; a decidedly nonzero ρ builds, with no band at the rounding reach.
- Reach is the sign of P's side of the line through O and the corner.
- Fit asks how far the fillet's arc would move if the fillet ended exactly at the leg's end. Under a quarter turn its margin is the clearance of the fillet tangent at the leg's end from the other leg's offset curve, which reads no crossing; from a quarter turn up it is the distance between that fillet's centre and P. A Zero fit emits the fillet tangent at the anchor, its other joint at its foot on the other carrier. In band refuses and drops nothing.
- No verdict reads a joint's place along its leg, or the centre's place along the offset curves at a small sweep.
- Refusal payloads report the margin that was decided.
- Under Ev's yes on PR 9013 (one separable commit): a crossing near a half turn refuses `NearHalfTurn` where `2·arm/|u₁ + u₂|` passes the run's rounding reach (`fillet_half_turn`, `least_turn`'s conditioning, arm the session box), on both doors, naming the largest radius that fits.
- `crates/profile/README.md`, "Enclosing tangency" (a Zero ρ refuses; the lever refusal goes; the joint's promise; the pointwise fit and its windows; what newly refuses) and geom-core's DL5.2 list of sine-free questions. These sentences describe the code and land with it.

## What is measured (one designer, on the crate at `4b3825279a`, unit scene, ε 1e-9, two frames 0.4 m apart, centre by `Circles`)

- The loop agrees between frames to 1.6e-15.
- The joint differs by 1.2e-13 at ρ = 1e-2, 7.7e-12 at 1e-4, 1.7e-9 at 1e-6, 1.2e-8 (12ε) at 1e-7: about 1.4e-15·scale·R/|ρ|.
- A one-ulp change of r flips a fit verdict read about the stored joint at 11 to 62 of 241 positions once R/|ρ| passes about 3.5e6, which is why fit reads the centre.
- Today's placement: the outgoing joint differs 2.7e-8 at ρ = 1e-4, and 143 of 150 refuse at ρ = 1e-5.

## Not measured

- `build_seg`'s flattening read for |ρ| within a decade of its band at ε 1e-12.
- The `Interval` lane.
- A loft wall through a slid joint: modelled off the crate at up to about sin(φ)/4 of the slide, φ the angle between the paired segments' tangents.

## Rows it touches

- `work/profile/offset-circles-centres-are-placed-by-differences-of-squares.md` and `work/profile/offset-circles-representation-floor-claim-is-false-at-the-box-edge.md` close with it (the unit claims them by `git mv`).
- The second lever, two offset circles crossing near tangency, is not this unit's: file it beside `work/profile/a-line-arc-near-tangent-crossing-resolves-coarser-than-eps.md`.

## If Ev rules the other way

PR 9013's "no": a fillet near a half turn is admitted as a circle of the asked radius tangent to both legs within the band. The half-turn commit comes out (its gate, reason, rows and README text); the centre by `Circles`, the deleted law, the one classification of ρ and the pointwise fit stay.

Review tier: single FULL review on Fable 5.2 (H: geometry whose verdicts move; believing it takes more than reading it).
