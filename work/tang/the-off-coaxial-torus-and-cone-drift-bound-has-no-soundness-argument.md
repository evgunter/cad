---
id: the-off-coaxial-torus-and-cone-drift-bound-has-no-soundness-argument
kind: issue
title: The off-coaxial torus and cone drift bound has no soundness argument
status: closed
closed: 2026-12-26
pr: 11545
opened: 2026-11-04
priority: P0
cost: M
---


Filed by the band-meridian lane (2026-11-04), from a check made while measuring the torus-meridian certificate.

`crates/geom-brep/src/tangent.rs` (`circle_span_bounds`, the `Torus` and `Cone` arms) charges `kappa_drift` as `step · 8·dev/r²`. `dev` is how far the carrier's velocity departs from the surface's Killing field (`dev_rot`), and `r` is `r_eff = r·(R − r)/R` for the torus and the carrier's radial floor `g_lo` for the cone. The `8·motion/r²` accounting comes from the line arm (`tangent_span_bounds`). That arm's derivation assumes a **constant** Hessian: on a sphere or cylinder, `κ = d̂ᵀHd̂/|∇F|` moves only through the turning of `d̂` and the drift of `|∇F|`. The torus and cone Hessians vary with the point. So once a carrier is off coaxial (`dev > 0`), `dκ/dt` also carries a `∇³F[C′, d̂, d̂]/|∇F|` term, and the accounting does not charge it. A coaxial carrier is unaffected, because there `κ_rel` is constant by equivariance and `dev = 0`. What is missing is the argument for every other carrier: nothing shows that the factor 8 absorbs the third-derivative term.

No counterexample is known. The oracle `crates/geom-brep/tests/off_coaxial_drift_oracle.rs` (`off_coaxial_drift_stays_within_the_stated_bound`, ignored, run command in its module doc) walks every span of the 9-sample schedule at 64 points. It compares `|κ_rel(t) − κ_rel(tᵢ)|` against the stated `kappa_drift`, at `f64` and at `Interval`, over 1080 rows:
- tori with (R, r) = (1, 0.2), (0.3, 0.2), (0.21, 0.2) and (5, 0.1), each against its top plane, outer-equator cylinder and inner-equator cylinder;
- cones of half-angle 5°, 30° and 80°, each against its inscribed sphere;
- the carrier's centre offset, its axis tilted, or both, by δ ∈ {1e-3, 1e-4, 1e-7};
- the full circle and a sixteenth of it, in both surface orders.

The worst ratio of sampled to stated drift is **0.1168**: the R 5, r 0.1 torus against its outer cylinder, with a centre offset. The ratio does not change between δ = 1e-4 and 1e-7, so the sampled drift and the bound both scale linearly with the miss. No smaller-miss regime is in sight where the margin closes.

Owed: a derivation of `sup|dκ_rel/dt|` for the torus and cone arms off coaxial that includes the `∇³F` term. The bound then either stands with its constant justified or is re-derived. Once that argument exists, the oracle can come off `#[ignore]`.

## 2026-11-29 — made load-bearing (TANG orchestrator)

`a-torus-meridian-rims-span-bound-is-wider-than-the-band` retires the jet schedule's residual sag for C2 limb 2. Until now, that sag refused every off-coaxial torus or cone circle before the drift was read. After the change those pairs rest on this bound, so that row lands with off-coaxial drift read as not certifiable, and this derivation is what certifies them. Two additions from its designers:

- Extend `off_coaxial_drift_oracle.rs` to meridian poses (a sphere centred on the spine, `dev` at its clamp) before trusting any derivation. The oracle samples only near-coaxial misses (δ ≤ 1e-3).
- The bound is loose there too: `dev` is clamped at the circle radius, so the term is `8·r_c/r_eff²`, about 107 per nine-sample span for the torus–sphere meridian against `κ_rel` ≈ 16.5. It converges after three halvings. `must_carry_over_edge` reads the same drift, so it may answer `UnderDetermined` on determinate edges.

## 2026-11-29 — the certificates gate on it; the walk does not (TANG, `tang/tangent-witness-limb2`)

The edge certificate and `contact_verify` now read the drift through
`TangentSpanBounds::argued_drift`, which refuses where a torus or cone
operand's coaxiality defect `dev` is not decided zero
(`tangent_drift_coaxial`; `CertifyError::TangentDriftUnargued`,
`Uncertified::DriftUnargued`). The second-order walk
(`geom_brep::dihedral::WalkSpan`, read by `must_carry_over_edge` and
`edge_wedge_over`) still reads the raw `kappa_drift`, so on an
off-axis torus or cone pair it can demand `ContactMark::Tangent` of an
edge whose certificate then refuses at the gate: a demanded-but-not-
certifiable pair, as the meridian class was before the residual sag
retired. This derivation closes both; until then the walk's demand
rests on the same unargued bound.

`argued_drift` accepts a `dev` decided Zero at the band, so a carrier off the axis by `0 < dev ≤ ε` rides the uncharged `∇³F` term by fiat until this derivation covers it (TANG, PR 7880, 2026-11-30).

## 2026-12-26: a bend that opens on a flare refuses every small cut at its joint (P0; IMPORTGATE, PR 10659)

Raised to P0: an ordinary pipe refuses an ordinary cut. A bend (tube radius
0.25 m, ring 1 m, 1 rad) united by our Boolean with a flare of the same bore (a
0.1 m concave fillet, revolved) meets it tangent along a meridian of the bend's
torus. Main `47e40f0185`, ε 1e-9:

| cut at the joint (the bend below `z = 0`, the flare above; the bend's centre toward `+x`) | subtract | intersect |
|---|---|---|
| half-space `x > 0.037` | builds | builds |
| notch `x > 0.137`, `z` −0.053 to 0.041 | refuses | refuses |
| corner `x` 0.1 to 0.43, `y` 0.11 to 0.6, `z` as the notch | refuses | refuses |
| drill of radius 0.06 along `y` through `x` 0.21 | refuses | refuses |
| the plane of the joint | builds | builds |

Each refuses `CrossingInsertion { DescriptionUncertified { TangentDriftUnargued { surface: Torus } } }`:
the cut splits the joint, and a piece of it is a tangency that `argued_drift`
does not certify. Elbows, bosses, capsules and ball-nosed bores do not hit it.

## Read 2026-12-26 (nothing run)

Does the stated bound hold for the pose of the pipe table, a carrier that is
exactly a meridian of the bend's torus? By hand, yes, for that operand's term.
Worth a second reader before anything rests on it.

- Along a meridian the direction across the carrier is the parallel's, a
  principal one, so its curvature is `cos φ/(R + r cos φ)`. Its derivative in
  `φ` is `−R sin φ/(R + r cos φ)²`, at most `R/(R − r)²` a radian. This is the
  whole rate, with the `∇³F` term in it.
- In `circle_span_bounds` (`crates/geom-brep/src/tangent.rs`) `dev_rot` is at
  its clamp there, `dev = r`, since the circle's centre is `R` off the axis.
  The stated rate is then `8r/r_eff² = 8R²/(r(R − r)²)`, which is `8R/r` times
  the true one, so over 8 times.
- The flare's operand is coaxial with that circle, if it is revolved about the
  joint's axis, and its term is zero already.
- What still refuses the cut is the gate: `TangentSpanBounds::argued_drift`
  sees only `dev`, not that the carrier is a meridian. `off_axis` would have to
  carry the pose.
- Not covered: a carrier only near a meridian (centre or axis off by up to
  the band), any other off-coaxial torus carrier, and the cone.

## Closed (2026-12-26, TANG, `tang/torus-cone-drift`)

The rate is derived and has one home, `crates/geom-brep/src/tangent/drift.rs`
(`CircleRun::curvature_rate`), with its argument in
`crates/geom-brep/README.md`, "How far `κ_rel` drifts along a circle". It is
one bound for a circle in any pose on a plane, sphere, cylinder, cone or ring
torus. The edge certificate, `contact_verify` and the second-order walk all
read it through `tangent_span_bounds`, so what the walk demands the certificate
can certify. `argued_drift`, `TangentDriftUnargued`, `DriftUnargued` and
`tangent_drift_coaxial` are gone. A carrier off an axis by less than the band
is charged like any other.

- **The old constant.** On the pipe's meridian the true rate reaches 1.13 a
  radian, the derived bound is 1.78 and the old one was 56.9. The hand reading
  above (`R/(R − r)²` for an exact meridian) holds, and is what the bound gives
  there.
- **The oracle** has meridian, Villarceau and short touching poses beside the
  parallels, runs by default, and goes red for the bound halved or with any one
  of its three terms dropped.
- **The table above** builds, and so does the drill, in both ops and orders. At
  ε 1e-6 and a tenth of the size the drill's common still refuses, at a spline's
  place on the wall across the joint
  (`a-section-curve-that-ends-on-a-tangent-joint-reads-unread-against-the-wall-across-it`).
- **A correction to the table:** the half-space builds, but tier 3′ left its
  result undecided on main and does now, at the flare's far rim and not at the
  joint (`work/cpair/two-splines-tangent-on-one-side-at-a-shared-end-escalate-beside-it.md`).
- **Small, at ε 1e-6:** the corner and the notch refuse at a tenth of the
  size on `PierceCurvature`, not on the drift: the margin is 3 to 7 ε there,
  inside the band, and it grows with the size.
- **Loose, and kept so:** a circle on a torus that is no line of curvature
  (`a-circle-on-a-torus-that-is-no-line-of-curvature-has-a-loose-drift-bound`).
