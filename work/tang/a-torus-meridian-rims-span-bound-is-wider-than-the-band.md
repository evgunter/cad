---
id: a-torus-meridian-rims-span-bound-is-wider-than-the-band
kind: issue
title: The jet schedule's span bound on a circle carrier off a torus's axis (the G1 tube chain's meridian rim) is ~1.2 m, so its declared Seam cannot verify
status: closed
closed: 2026-11-29
opened: 2026-10-10
priority: P1
cost: M
---

Found by CONTACTHOLD's `contacthold/tangent-locus` lane while measuring
its on-surface fix in `topo::boolean::contact_verify`
(`tangent_locus_relation`, `on_surface`).

## What

`geom_brep::tangent_span_bounds` (`crates/geom-brep/src/tangent.rs`,
`circle_span_bounds`) gives the G1 tube chain's shared rim
(`crates/sweep/tests/mate7a_torus_rest.rs`, rings 5 and 1.1, tube 0.06)
`residual_sag = 1.2141624731781409` m on its `[0, 2π]` schedule (and
`0.32` m on the semicircle rims), against ε = 1e-9. Every sample's
implicit residual is below 4e-16. The rim is a MERIDIAN circle of
both tori, whose axis is perpendicular to the torus's, so the
equivariance argument that zeroes the bound for a coaxial circle does
not apply. The docs on `tangent_certificate_lane` name this class
("in-lane but uncertifiable") and say it was latent. It is not latent
now: the chain is minted by `sweep::tube_along_arc`, and the boolean's
witness lane reads it.

`contact_verify` used to subtract that sag from the residual, so a
1.2 m pad read definitely negative and "verified" the seam. Once the
verify side carries the sag (as the edge certifier's
`tangent_hull_sup` does), the declared seam escalates at
`contact_tangent_on_1`: the sample is decided on the wall, the span is
not. The test is re-pinned as
`mate7a_torus_rest::the_g1_tube_chain_declared_a_seam_escalates_at_the_witness_lane`,
and `a-torus-seam-graze-needs-the-rim-root-deflated`'s fixture now stops
there, before the graze it is about.

## The shape of a fix

A meridian-aware bound. In the torus's meridian half-plane the
linearized residual is `((ρ − R)² + z² − r²)/(2r)` with `ρ = |w|`. For a
carrier whose plane contains the torus's axis and which stays on one
side of it, `ρ` and `z` are first harmonics of `t`, so `f∘C` is a
trigonometric polynomial of degree ≤ 2. The circle arm's own
`A₁ + 4·A₂` bound then applies with no `√g` term, and it is exactly
zero on a true meridian. Whether that is a gate or a continuous
blend with the present bound is the design question the lane docs
leave open.


## Decided (2026-11-29, TANG orchestrator, from two designers who agree)

Two designers weighed the row (rounds 1 and 2; both Opus 5.5, Fable being out). They agree, and the decision is the orchestrator's: it brings the code into line with ratified text rather than changing it.

- **Premise correction.** The motivating fixture moved: since D10 stage 4 the G1 tube chain glues its meridian as a rim junction and unions in both orders (`mate7a_torus_rest::the_g1_tube_chain_is_one_bent_tube`); the test this row cites no longer exists. Even with an exact span bound, the chain's rim would refuse at second order: on a meridian shared by two tori, or by a torus and a cylinder, `κ_rel ∝ cos φ·(1/(R₁ + r cos φ) − 1/(R₂ + r cos φ))` vanishes at the meridian's poles. So the class this unblocks is a circle off the torus axis with `κ_rel` bounded away from zero: a ball centred on a torus's spine (`topo/tests/a_meridian_witness_contradicts_only_off_its_locus.rs`, pinned `SagUnreached`).
- **Diagnosis.** The bound is not loose by a factor. The circle arm bounds the torus residual's two summands' second derivatives separately and adds them. On a meridian they cancel exactly, so the bound is non-zero (about 1.21 m) on an exact configuration, and refinement divides it by 4 per halving. A Villarceau circle pays the same way (about 1.08 m). Spheres, cylinders and cones have no false width; the cone arm carries an unsound presumption at its `|h|` kink.
- **Decision.** The tangent certificate's zeroth-order reading ("the witness stays within ε of each surface between samples") reads **C2 limb 2** (`pcurve_cache::limb2_offset_sup`, the per-operand limb of `analytic_edge_limbs`), as C7 (`crates/geom-brep/README.md`) already says it does ("C2's hull bounds … between samples"), and as the Intersection certificate already does. `TangentSpanBounds::residual_sag` and `gap_sag` retire, with the circle arm's torus and cone residual algebra. The touch reads the two operands' limb-2 bounds summed. `kappa_drift` stays. Consumers: the edge certifier's `tangent_hull_sup` and `tangent_gap_hull_sup` (`geom_brep::certify`), and `topo::boolean::contact_verify` (`on_surface_as`, the touch). Its sample-wise "definitely off" side stays. C7's example wording ("as a residual and its span sag do") is re-worded to follow the code.
- **Rejected:** a meridian gate or blend in the torus arm (this row's own hypothesis). It misses Villarceau circles, is discontinuous at a near-meridian tilt, and repeats the pose's meridian rung. Also rejected: a composite-factored sag inside `tangent.rs`, which states the claim a second time beside C2. And `curve_face::pose`'s `Lies` as the reader: it has no general rung, and C5's "No door decides a pose of its own" governs doors, not certificates. That the pose and limb 2 duplicate each other is its own row (`work/splice/the-curve-face-poses-lies-and-c2-limb-2-certify-one-claim-twice.md`).
- **Gate on landing.** Once the residual passes, certificates of off-coaxial circles rest on `kappa_drift`, which has no soundness argument there (`the-off-coaxial-torus-and-cone-drift-bound-has-no-soundness-argument`: the `∇³F` term is uncharged; its oracle covers only near-coaxial misses, δ ≤ 1e-3). So this lands with off-coaxial drift (`dev > 0` on a torus or cone) read as not certifiable. It then certifies nothing new; that row's derivation, with its oracle extended to meridian poses, is what lets the ball-on-a-spine pair certify.
- **Band.** Stays P1: it is two instruments for one claim (`work/README.md`, Priority).
- Off-question rows filed: `work/germ/torus-curvature-bound-splits-its-residual-term-by-term.md`. The designers also measured `kappa_drift` on non-coaxial circles as loose (`8·r_c/r_eff²`, about 107 against `κ_rel` ≈ 16.5, converging in three halvings). That note goes onto the drift row.

## 2026-11-29 — the build's 1e-12 fork, decided (TANG orchestrator, from two designers)

The lane's first build read the touch as the two operands' limb-2 bounds summed. About 20 coaxial-fillet sweep rows then refused at ε 1e-12. Two designers weighed the result over two rounds.

- **Not a floor: three causes.**
  - (1) At f64 the reports were limb 2's stop values. Its rounds stop at the first round that clears ε, so the bound it returns is "something under ε" (m6_5 at 1e-12: sphere 5.79e-13 + cylinder 5.79e-13, against a net rounding of 1.35e-15). Summing two stop values lands in (ε, 2ε].
  - (2) At Interval, limb 2's twin frame (`pcurve_cache::orthonormal_chart`, `Frame::of(o, te)`) is built from the torus's parameterisation reference `u_ref`, whose construction spread (±7.8e-15) enters every control. `fillet_h5_hostless_rim_interval` reads 1.55e-12 and stalls; with `u_ref` exact it reads 2.9e-13 and passes.
  - (3) What remains is the quartic's R²/r conditioning, already `work/shell/the-torus-composite-bounds-a-thin-torus-far-above-its-carriers-rounding.md`, re-banded P1 today with its fix shape.
- **Decided.**
  - The **touch is one signed reading** of the pair's separation: per part, on one shared partition, `s = ε₁d₁ + ε₂d₂`, each `dᵢ` limb 2's signed distance (its metre conversion is `f` over a divisor certified positive per part), refined against s's own bound and decided at ε. This replaces the earlier bullet "the touch reads the two operands' limb-2 bounds summed". The sum is sound but answers a stricter question than the claim Ev ratified in PR 4595 (the pair touching within ε, the witness's position along the normal cancelling). A declared witness displaced δ along the shared normal of an exactly touching pair reads `s = 0`, yet the sum refuses once δ > ε/2.
  - The witness claims stay limb 2's |dᵢ| at ε, and first-clear stopping is right for them.
  - `NurbsLane::tangent_witness` stops exporting "where limb 2 stopped".
  - Limb 2 frames a surface of revolution by its origin and axis alone, and a plane by its normal, never by `u_ref`.
- **The split between the designers.** One leaned at the end to the sum refined toward a target (simpler; it reuses limb 2's data unchanged; stricter by at most a factor of 2 on a witness's offset, and reachable only with a handed-in witness). It called the choice close and named the signed form exact. The other moved to the signed form for that reason. The orchestrator takes the signed form on final-state grounds (`docs/prompts/designer.md` §4).
- **Sequencing.** The two C2-reader changes (the signed per-part output and the `u_ref`-free frame) land in this row's PR, on PCERT's ground; PCERT has no orchestrator on the track. Any 1e-12 row still red after them is the quartic's, pinned with that reason to the SHELL row.
- **Rejected:** re-pinning the rows to refuse (a capability loss at an admitted ε, which would be Ev's call); one composite of `f₁ − σf₂` (mixed units: m² against m⁴); a coaxial rung in `tangent.rs` (the claim stated twice).

## Closed (2026-11-29, TANG, `tang/tangent-witness-limb2`)

Built as decided, with the 1e-12 fork's ruling:

- **The witness** between samples is C2's limb 2 against each surface
  (`edge_nurbs::tangent_witness_limb`, the lane's `tangent_witness`),
  in the edge certifier and in `contact_verify`. It answers the claim
  alone and hands on no bound. The sample-wise "definitely off" ruling
  stays (`contact_verify::on_surface_at`).
- **The touch** is one signed reading of the pair's separation
  (`pcurve_cache::touch_enclosure`, the lane's `tangent_touch`). Per
  part, on one partition both operands share, it reads `c₁d₁ + c₂d₂`,
  each `dᵢ` the part's signed distance (`SpanHull::signed`: `f`'s
  enclosure over `Meters::signed_divisor`). It is refined against its
  own bound and decided at ε. The sides are one along the edge: σ in
  the certifier (a flip refuses on the orientation's margin), the
  faces' senses with the normals' agreement in `contact_verify`.
- **Retired:** `TangentSpanBounds::residual_sag` and `gap_sag`, with
  the circle arm's torus and cone residual algebra.
- **Limb 2's twin** (`pcurve_cache::limb2_twin`) is framed by its
  origin and axis alone, squared once.
- **Limb 2's torus lever** is decided as the length `ρ + R − r`
  (`work/pcert/limb-2s-torus-lever-is-an-area-decided-against-a-length.md`,
  closed).
- **Off-coaxial drift** on a torus or cone refuses typed:
  `CertifyError::TangentDriftUnargued` and `Uncertified::DriftUnargued`.
- **The meridian, Villarceau and coaxial circles' witnesses** clear
  limb 2, and a meridian lifted 100ε is limb 2's measured miss
  (`crates/geom-brep/tests/tangent_witness_reads_limb_2.rs`).

The ball on a spine certifies once
`the-off-coaxial-torus-and-cone-drift-bound-has-no-soundness-argument`
derives the drift.

