---
id: limb-2s-torus-lever-is-an-area-decided-against-a-length
kind: issue
title: Limb 2's torus metre lever (ρ + R)² − r² is an area decided against the band in metres, so a torus under ~16 µm at ε 1e-9 has no limb-2 bound
status: closed
closed: 2026-11-29
opened: 2026-11-29
priority: P2
cost: C
---


Found by TANG's `tang/tangent-witness-limb2` lane, whose tangent
witness now reads limb 2 and so reaches this on fillet tori.

## What

`crates/geom-brep/src/pcurve_cache/projected.rs`, `Meters::over_at`,
torus arm: the divisor is `(ρ + R)² − r²` (m²), handed to
`require_positive_as("pcurve_projected_lever", …, band)` by
`closed_form_meters` and the rounds' part reader. The band is in
metres, so a positive lever below ε (an area) reads `Zero` and the part
refuses `SectorRefused { channel: Lever }`
("its metre lever is not positive: … a spindle torus's inner sheet"),
which ends as `AnalyticRung3Refusal::NoOffsetBound { operand: Torus }`.
The cone arm's `ρ·cos α + σz·sin α` is a length and is not affected.

## Measured (2026-11-29, ε = 1e-9, `f64`)

A torus `R = 9s`, `r = s` about z and its top latitude circle
(radius `9s` at height `s`, exactly on it), read by
`geom_brep::analytic_edge_limbs` against the torus and the top plane,
and by `NurbsLane::tangent_witness` against the torus:

| s | limb 2 against the torus |
|---|---|
| 1, 1e-3, 1e-5 | passes (bound 1.6e-12, 2.2e-12, 2.2e-14 m) |
| 1e-6, 1e-7 | `NoOffsetBound { Torus }`, lever "not positive" |

At `s = 1e-6` the lever is `(18e-6)² − (1e-6)² ≈ 3.2e-10 m²`, under ε.
The threshold is `2R ≈ √ε`: about 16 µm at ε 1e-9, about 0.5 mm at
ε 1e-6. Reached in the suite by
`crates/sweep/tests/review_contact_edge_must_carry_r1_probes.rs`
(`r1_a_sphere_supported_rim_in_the_octave_refuses_typed_at_the_annulus_door`,
a fillet torus with `r = 2.1·Kε`).

## The shape of a fix

Decide a length: `ρ + R − r` (with `ρ + R + r > 0`, since `R > 0` and
`ρ ≥ 0`, the area's sign is that length's), or the square root of a
lower bound. The divisor's value is unchanged.

## Closed (2026-11-29, TANG, `tang/tangent-witness-limb2`)

Built in TANG's tangent-witness PR, which reaches the lever on fillet
tori and lands limb 2's other C2-reader change (the `u_ref`-free twin
frame) beside it. `Meters::over_at`'s torus arm decides the length
`ρ + R − r` positive and divides by the area as before, so no
divisor's value moves. Pinned by
`crates/geom-brep/tests/tangent_witness_reads_limb_2.rs`
(`a_small_toruss_lever_is_decided_as_a_length`: a torus `R = 900ε`,
`r = 100ε` and its top latitude, limb 2 passing against both), and the
sweep probe this row named
(`r1_a_sphere_supported_rim_in_the_octave_refuses_typed_at_the_annulus_door`)
reaches the must-carry rule's escalation again.

