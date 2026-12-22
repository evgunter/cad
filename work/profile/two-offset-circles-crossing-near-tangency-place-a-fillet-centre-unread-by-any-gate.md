---
id: two-offset-circles-crossing-near-tangency-place-a-fillet-centre-unread-by-any-gate
kind: issue
title: Two offset circles crossing near tangency place a fillet centre that slides with the frame, and no gate reads the slide
status: open
opened: 2026-12-11
priority: P1
cost: H
design: true
---

`crates/profile/src/sugar.rs` `ArcCarrier::offset_circles` places an arc × arc fillet's centre at the two offset circles' crossing (`Circles::crossings`: the radical foot, and the half-chord `h` along the normal to the line of centres). Where the offset circles cross near tangency — both clearances decided positive, but `h` small against the offset radii — the crossing is ill-conditioned: a rounding in the foot or in the clearances moves the crossing along the circles by about `u·s·√(ρ/g)` (`s` the scene's magnitude, ρ the offset radius, `g` the decided clearance), and no gate reads it. The fit reads the centre, so where the centre's slide reaches a fit's band the verdict follows the frame.

This is the arc × arc twin of `a-line-arc-near-tangent-crossing-resolves-coarser-than-eps.md` (the same root there, `√(ρ² − h²)`). It is also a lever the `oneround/fillet-centre` unit removed: on main `FilletOffsetLeverTooShort` refused these bodies at every frame, which kept their verdicts uniform. A body exists (below), and main's gate covered it.

The offset curves cross at an angle θ with sin θ = sin(sweep), so the crossing is nearly tangent on two sides, and only one of them moves the loop:

- **near a half turn** the two joints sit at opposite ends of the arc, and the centre's slide runs along the arc's own normal at its middle, so the arc moves with the centre. The body below is this side (the largest circle inscribed in a lens). No re-posing reaches a point of the body;
- **at a small sweep** the slide runs along both legs at once and the arc along itself. The loop's points agree between frames (0.03ε modelled), and only a verdict that reads the centre's place along the offset curves follows the frame.

## The body (the PR 9017 review, `briefs/fillet-centre-probes/batT.py` on `oneround/briefs`)

The largest circle inscribed in a lens, less a little: both legs nested, ρ₁ = ρ₂ = ρ = 30, r = 30, the offset circles' external clearance g decided positive from 3Kε to 300Kε, ε = 1e-12, incoming run 3 m. Six frames (origin; moved 0.39 m; moved 500 m; rotated 0.7; rotated 2.3 and moved to (900, −900); rotated −1.1 and moved 3 m):

| g | outgoing run | frames A…F | built centre off the exact centre | main |
|---|---|---|---|---|
| 3Kε | 1e3·ε | OK OK refused OK OK refused | 590 to 32 000 ε | lever refusal ×6 |
| 3Kε | 1e4·ε | OK OK refused OK refused OK | 350 to 3 500 ε | lever refusal ×6 |
| 3Kε | 1e5·ε | OK OK OK OK refused OK | 1 450 to 17 000 ε | lever refusal ×6 |
| 30Kε | 300·ε | OK OK refused refused OK OK | 1 700 to 28 000 ε | lever refusal ×6 |
| 300Kε | 1e3·ε | OK OK refused ×4 | 13 to 75 ε | lever refusal ×6 |

("refused" is `AnchorOutsideTrimmedExtent`.) The built circle stays on both offset circles to rounding, so the loop's shape is right; the centre slides along the lens, the joints with it. At r = ρ = 1 (g = 30Kε, run 1e3·ε) main and the unit's head disagree across frames alike (frames C and E refuse on both), so the lever predates the unit; the r = ρ = 30 class is newly built by it. At ε = 1e-9 no verdict differed on the r = ρ = 30 rows.

## Fix

The designers who weighed the fillet's joint (`analysis/design-fork/a-fillets-tangent-point-where-its-offset-circle-shrinks-to-a-point`, rounds 5 to 8) split the two sides, and PR 9013 asked Ev the half-turn side; Ev answered yes (2026-12-19). The `oneround/fillet-centre` unit builds both:

- the small-sweep side: the fit asks how far the fillet's arc would move if it ended at the leg's end, read off the fillet tangent there, which reads no crossing (`sugar::Leg::fit`). The six frames agree (`tests/fillet_centre.rs`'s `a_fillet_that_turns_a_little_reads_one_verdict_in_every_frame`);
- the half-turn side: a crossing whose `2·arm/|u₁ + u₂|` passes the run's rounding reach refuses `NearHalfTurn` (`fillet_half_turn`, `least_turn`'s conditioning), naming a radius that builds when followed (`HalfTurnRadius`: the largest that fits, or one that turns it clear of the half turn). The review's lens refuses typed (`a_fillet_that_turns_nearly_a_half_turn_refuses_on_both_doors`).
