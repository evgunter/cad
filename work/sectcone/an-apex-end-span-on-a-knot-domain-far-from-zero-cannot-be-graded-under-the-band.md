---
id: an-apex-end-span-on-a-knot-domain-far-from-zero-cannot-be-graded-under-the-band
kind: issue
title: A net image's apex end span on a knot domain far from zero runs out of float resolution before its apex part is graded under the band, so check 4 refuses at the apex part's incidence
status: open
opened: 2026-12-22
priority: P3
cost: M
---


Filed by `sectcone/apex-arc-chart` (PR 9745's fix pass), 2026-12-22, from its review's finding 3. The code is PCERT's (`geom_brep::pcurve_cache`, `projected.rs`).

## What

`projected::apex_cuts` grades a net image's apex end span `[a, b]` at the `f64` cuts `a + (b − a)·2⁻ʲ` (leaving; `b − (b − a)·2⁻ʲ` arriving) until the schedule reads the apex part's reach under `APEX_SHARE` of the band's zero. On a knot domain far from zero the cuts reach the knots' float resolution first (`ulp(10⁶) ≈ 1.2e-10`, `ulp(10⁹) ≈ 1.2e-7`): the next cut would not fall strictly inside the span, the grading stops there with its cuts distinct, and the apex part keeps a reach whose whole bound (`apex_reading`, about `2.4·R`) is past the band. Check 4 then refuses `ResidualExceeded { check: EnvelopeTerm(Incidence), .. }` (the mint reads it as `NoGeneralLane { gap: Envelope }`). Typed and never wrong, but a narrowing: the image of the same carrier on `[0, 1]` certifies. The refusal names no reason of its own: it surfaces as the ordinary incidence refusal, the one any envelope past the band reads, because no arm of the refusal vocabulary says the knots ran out of resolution, and adding one would change PCERT's certifier contract (PR 9745's confirming review, finding 8; left as is there).

Measured by PR 9745's review (its probe branch `sectcone/review-9745-r1`, `zz_probe_b_matrix`): on the domain `[10⁶, 10⁶ + 1]` at ε 1e-12 and scale `0.7`, 54/54 graded and 54/54 three-span configurations refuse so; `[10³, …]` at scale `300`, 54/54; at ε 1e-9 the `10⁶` domain refuses at every scale from `300` up. Pinned at `[10⁹, 10⁹ + 1]`, scale `300`, where it refuses at every ε: `apex_end_rows::an_apex_end_far_from_zero_cuts_distinctly_and_refuses_at_the_apex_parts_incidence`. No producer measured reaches it: the march's nets are on `[0, 1]`-sized domains.

## The likely shape

Read the hull's parts relative to the end span's start (a part's range as an offset from `a`, held at `T`), so the grading's resolution is the span's, not the domain's; or reparametrize the end span onto `[0, 1]` for the hull and the cuts alone.

## Done when

An apex image on a knot domain far from zero certifies wherever the same carrier on `[0, 1]` does, and the pinned row flips to certifying.
