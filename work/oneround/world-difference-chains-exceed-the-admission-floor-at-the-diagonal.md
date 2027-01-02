---
id: world-difference-chains-exceed-the-admission-floor-at-the-diagonal
kind: unit
title: Ten decision sites whose chains start from a world-coordinate difference lose their rounding charges, now that the admission floor stands at the box's diagonal
status: closed
opened: 2026-12-12
priority: P1
cost: M
parent: site-rounding-charges-owed-a-re-posing
refs: [8299, 9010]
closed: 2026-12-24
branch: oneround/world-differences
---


Filed by ONEROUND's U1 (`oneround/pads-deleted`, PR 9010) at its fix
pass, under the review of `1ef47085bec4`. U1 deleted the rounding pads
the census (`analysis/oneround/reposing-census/` on
`oneround/reposing-census`) read as pads on well conditioned formulas.
The review demonstrated one of them, `pair_section::torus::sphere_gap`,
reading the wrong side at the least ε. The fix brief then asked for every
deleted decision site's chain to be bounded against the admission floor,
with two in-box points a box diagonal apart and a radius past the box
admitted. Ten sites do not fit. They keep main's charge exactly as main
has it, and are this row.

## The yardstick

The admission floor F = `SHORT_CHAIN_ULPS · u · box` = 16,000u ≈
1.78e-12 m, which is `(K − 1)·ε` at the least admitted ε (2e-13, K 10).
A site is well conditioned in the README's sense ("Float rounding": "a
short, division-free chain of operations on in-box coordinates") only
where its chain's rounding is at most F on every admitted input. D = the
box diagonal, 2√3·10³ ≈ 3,464 m.

## The ten

Bounds are first-order worst cases from the stored inputs: each rounding
times the magnitude it rounds at, propagated, with stored unit vectors
read as exact.

| site (decision) | chain | bound | /F at D | oracle-measured |
|---|---|---|---|---|
| `pair_section::torus::sphere_gap` (`st_critical_gap`) | q = c − centre (1·D); h = q·â (4·D); q⊥ (7·D); ρ (9·D); `√((ρ∓R)² + h²)`; − levels | ≈ 11uD + 2uR | 2.4 | yes: 1.2–1.3 F, wrong side (below) |
| `pair_section::ruling::RuledCylinders::discriminant` | gap = (o₂ − o₁)·n̂ from the stance (≈ 6·D); x = ρ cos φ − gap; r − \|x\| | ≈ 7uD + 3uR | 1.5 | no |
| `RuledCylinders::discriminant_slope` | x as above, × sin φ | ≈ 7uD + 3uR | 1.5 | no |
| `pair_section::cones::against_sphere` (`kc_sphere_on_axis`, `kc_apex_on_partner`, `kc_sphere_tangency`, `kc_sphere_between_nappes`) | w = c − apex (1·D); h (4·D); across (7·D); ρ (9·D); g = ρ cos α ∓ h sin α (≈ 13·D); \|g\| − R | ≈ 13uD + uR | 2.8 | `kc_sphere_tangency`: ≤ 0.77 F in 400,000 draws |
| `pair_section::cone_torus::apex_on_torus` (`kt_apex_on_torus`) | q = apex − centre; s, h by `square_part` (9·D, 4·D); `‖(s − R, h)‖ − r` | ≈ 11uD + 2uR | 2.4 | ≤ 0.11 F |
| `pair_section::torus` coaxial tube (`st_coaxial_tube`, its rounding share) | q (1·D); h (4·D); d = ‖(R, h)‖; `min(d + r − R_s, R_s − \|d − r\|)` | ≈ 9uD + 3uR | 2.0 | no |
| `curve_face::circle_torus::meridian` (`curve_face_pose_meridian`) | w = c − t_center (1·D); h₀ (4·D); w⊥ (7·D); offset (9·D); `√(h₀² + (offset − R)²)` (≈ 10·D); + tilt × r | ≈ 10uD + 3uR | 2.2 | no |
| `profile::seg::segment_clear_of_circle` (`circle_foot_past_segment`) | tc = (c − a)·û, û's own ≈ 2u; L − tc; all at ≤ 2,828 (sketch coordinates ≤ 10³) | ≈ 7u·2828 | 1.24 | no |
| `topo::solid_contain` torus root slack (`RayHit::pair`, both lanes) | a quartic's root t solved from origin − centre (≥ 1·D); \|t\| ≤ D; the charge was 8u·\|t\| | ≥ several·u·D | ≥ 1.7 | no |
| `topo::solid_contain::reach_margin`, the incidence's `+ rounding_charge(1)` | `\|d·n\|/\|n\| + tilt` ≈ 6u absolute, × off ≤ D in the rise | ≈ 6u·D | 1.3 | no |

**The coaxial tube carries a second obligation.** Audit #17 of
`crates/geom-brep/tests/conic_sizes_are_decided.rs`
(`the_audits_open_sites_refuse_past_the_range`: a sphere of radius
1.5e308 coaxial with a torus of radii 1.7e308 and 1e308) refuses only
because main's charge overflows. `d` and `d + r` reach `inf`, the
charge's argument does too, the floor is `inf` and the margin is NaN,
which escalates as `Invalid`. With the charge dropped, the pose answers
`Ok(Built)` with no components on a margin of `inf`, where the true
section is two circles (PR 9010's review demonstrated it). So the site's
re-posing has to bring a size-read refusal with it, a margin that is no
finite length refused through its size read, and the audit row goes red
without one.

**An eleventh site of the same shape**, kept as main has it with no row:
`curve_pair::pose::window::Window::along_b`'s skew term
`16ε·(sa + |k|·sb)` (`crates/geom-brep/src/curve_pair/pose/window.rs:426`):
the velocities' rounding at the semi-axes' scale, times the reach, about
6 F at a semi-axis of 10³. PR 9010's review measured it zeroed: geom-brep's
`ci` profile passes 2,861 of 2,861 at the default ε and at 1e-12, and at
2e-13 shows the same 44 reds as the unmutated head. Nothing pins it.

**The pattern.** Each chain starts from a difference of world
coordinates (a centre less an apex or a foot, two axes' origins), then
projects it and takes a norm: 9 to 13 roundings at the scale of the
difference. At the diagonal the floor covers about 4.6 such roundings
(16·box / D). The sites U1 kept as deleted have no world difference in
their chain (a last subtraction, a negation, an exact comparison), or an
error relative to a quantity already under the band (Taylor tops,
ceilings, a closure slack).

**Demonstrated** (the review of PR 9010, `zz_review_pads.rs.txt` on
`oneround/briefs`, lifted into the tree as
`torus_gap::sphere_gap_reads_no_wrong_side_at_a_band_below_the_least_eps`): a torus of
radii `0x3fd376f400537a34` and `0x3faaeaed3e837ab7` centred near one
corner (`0x408c7cdc3ba1ce47, 0x408e9196ddc2ddf1, 0x408ced85e7a6613b`),
against a sphere centred at the opposite corner, at
`CAD_TOLERANCE_EPS=2e-13`. With the charge deleted it reads "not
tangent" at an exact gap of 1.30e-13 m and "tangent" at 2.14e-12 m. The
chain is off by 1.2 to 1.3 F (`h` and two norms round at `|q|` ≈
3,300 m), and main escalates both.

**Sampled under the floor.** Against an exact oracle, two of the ten
stayed under F where they were drawn: `kc_sphere_tangency` at 0.77 F at
most, and `kt_apex_on_torus` at 0.11 F.

**Main's charge is not the bound either.** At most of the ten, main
charges `rounding_charge(size)` = 8u·size with size ≈ D, i.e. 1.7 F:
under the worst-case bounds above. It moves the escalation edge out by
about a floor; it does not cover the chain's worst case.

## The question

As the README states it, "a short, division-free chain of operations on
in-box coordinates" fits under the floor only for chains of about four
to five roundings at the diagonal. A world difference followed by a
projection and a norm is past that at every one of these sites. So:

- is the floor's count (`SHORT_CHAIN_ULPS`) re-weighed against chains of
  this shape, so that they are admitted as exact; or
- is each site re-posed (its chain started at the carrier's own scale,
  for example from a frame at the carrier or a datum read at the point
  of use), its charge going with the re-posing, as Ev ruled on PR 8299;
  or
- something else?

This row states the question. It answers none of it, and the ten
charges stay as main has them until it is answered.

## Answered, 2026-12-24 (orchestrator)

PR 9580 (approved by Ev, on main) took the first option. The floor is a
distance budget at the box's diagonal, `ADMISSION_FLOOR = 32·u·D`, and the
least ε is 1.37e-12 with it. The README says of it: "A reading outside the
rule is re-posed. This is the one statement about rounding, and no site
charges it."

The row's worst case is `13uD + uR`, inside `32uD`. So each of the ten
charges goes once its family's interval test shows its chain to fit, as
the README asks. The bound for the two in `solid_contain` was only a
lower one ("≥ several"), so either may prove to be outside the rule. One
that is gets a re-posing and its own row, and keeps its charge until then.
The eleventh site (`Window::along_b`) is read the same way.
The coaxial tube's second obligation stands.

## Closed

Answered by PR 9580: the floor is a distance budget of 32 u·D at the
box's diagonal, so a chain fits where its family's interval test holds
it. Worst seen, in u·D, at 1e-9, 1e-6 and the least ε, by `geom_brep::admission_family_rows`,
`curve_pair::pose::window`'s row and `profile::admission_family_rows`:

| site | worst | |
|---|---|---|
| `torus::sphere_gap` | 22.0 | charge gone |
| the coaxial tube | 14.9 | charge gone; the pose reads its lengths as sizes, so past the range it refuses `TorusPoseRefusal::PastRange` |
| `cones::against_sphere` (five decisions, of which `SphereBetweenNappes` reads the generator's stand-off that the row holds) | 18.2 | charge gone |
| `cone_torus::apex_on_torus` | 20.4 | charge gone |
| the circle's meridian deviation, by a meridian (it divides by `R − r`, outside the README's form, so it is held on a drawn family) | 2.3 | charge gone |
| `RuledCylinders`' discriminant and slope, from the gap on | 5.1 | charges gone |
| `seg::segment_clear_of_circle` | 7.7 | charge gone |
| `Window::along_b`'s skew | under 0.1 | charge gone; the parameter's `2ε·abs(m)` stays |
| `solid_contain`'s torus root slack | 1,670 | kept, then gone with its quotient |
| `reach_margin`'s incidence | past 250 | kept, then gone with its quotient |

The two kept are
`solid-contains-torus-roots-and-reach-incidence-divide-by-what-may-vanish`.
The gap that the ruled cylinders are read off is
`two-crossing-cylinders-gap-rounds-over-their-axes-sine`.
