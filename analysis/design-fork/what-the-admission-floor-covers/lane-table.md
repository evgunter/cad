# The pads-deleted lane's table (its message of 2026-12-12 00:28Z, verbatim from "Method")

Method: first-order worst case, from the stored inputs. Each rounding is counted times the magnitude it rounds at, with two in-box points a diagonal apart (D = 2√3·10³ ≈ 3,464 m) and radii R taken as given. Stored unit vectors are read as exact (their defect is Q6's, frame-rotation's). The yardstick is F = 16·u·box = 16,000u ≈ 1.78e-12 m, which is (K−1)ε at ε 2e-13. "fits" means bound ≤ F on every admitted input.

| # | site | chain | bound | /F at D | verdict | oracle-measured? |
|---|---|---|---|---|---|---|
| 1 | torus::sphere_gap | q=c−centre (1D); h=q·â (4D); q⊥ (7D); ρ (9D); √((ρ∓R)²+h²); −levels | ≈11uD+2uR | 2.4 | FAIL | yes (reviewer 1.2–1.3F) |
| 2 | RuledCylinders::discriminant | gap=(o₂−o₁)·n̂ from the stance (≈6D); x=ρcosφ−gap; r−\|x\| | ≈7uD+3uR | 1.5 | FAIL | no (512k runs, verdicts only) |
| 3 | RuledCylinders::discriminant_slope | x as above, ×sinφ | ≈7uD+3uR | 1.5 | FAIL | no |
| 4 | RuledCone::discriminant | δ's own charge kept (U6); the widen covered only r−δ | ≈uR | ≤0.07 (fits for R ≤ 16 km) | fits | no |
| 5 | RuledCone::discriminant_slope | a negation | 0 | 0 | fits | no |
| 6 | Cell::new TURN_HAIR | exact comparison, no chain | — | — | fits | no |
| 7 | cones::against_sphere (4 rows) | w=c−apex (1D); h (4D); across (7D); ρ (9D); g=ρcosα∓h·sinα (13D); \|g\|−R | ≈13uD+uR | 2.8 | FAIL | kc_sphere_tangency only (reviewer ≤0.77F) |
| 8 | cone_torus::apex_on_torus | q=apex−centre; s, h via square_part (9D, 4D); ‖(s−R,h)‖−r | ≈11uD+2uR | 2.4 | FAIL | yes (reviewer ≤0.11F) |
| 9 | torus coaxial tube, rounding share | q (1D); h (4D); d=‖(R,h)‖; min(d+r−R_s, R_s−\|d−r\|) | ≈9uD+3uR | 2.0 | FAIL | no |
| 10 | circle_torus::meridian | w=c−t_center (1D); h₀ (4D); w⊥ (7D); offset (9D); √(h₀²+(offset−R)²) (≈10D); + tilt·r | ≈10uD+3uR | 2.2 | FAIL | no |
| 11 | profile end_clear_of_circle | 2D q−c (≤2828), norm, −r | ≈3u·2828+uR | 0.53 (fits for R ≤ 7.5 km) | fits | no |
| 12 | profile segment_clear_of_circle | tc=(c−a)·û with û's own ≈2u; L−tc, all ≤2828 | ≈7u·2828 | 1.24 | FAIL (marginal) | no |
| 13 | harmonic_roots_as angle | ≈4u of an angle in [4,8) rad, ×ρ ≤ 10³ | ≈4u·10³ | 0.25 | fits (the reviewer's 4.4e-13 m is right) | no |
| 14 | level_on fourth (centre charge, up::<33>) | Taylor top: relative ≤33u of a sub-band remainder | relative | ≪0.01 | fits | no |
| 15 | height_fourth (up::<16>) | same kind | relative | ≪0.01 | fits | no |
| 16 | CEILING_PAD's 4 readers | ceilings/floor, relative ≤12u, of band-sized slacks | relative | ≪0.01 | fits | no |
| 17 | rotational::end_slack | non-negative sum, relative ≤4u; 1.5 over √2 is a 6% margin | relative | ≪0.01 | fits | no |
| 18 | solid_contain torus root slack (both lanes) | t solved from origin−centre (≥1D), \|t\| ≤ D; the slack was 8u\|t\| | ≥several·uD | ≥1.7 | FAIL | no (item 5b owes it) |
| 19 | reach_margin incidence +rc(1) | \|d·n\|/\|n\|+tilt ≈6u absolute, × off ≤ D in the rise | ≈6uD | 1.3 | FAIL (marginal) | no |
| — | Bracketed::at floor | a doubling seed; decides nothing | — | — | not a decision | — |

Fail besides sphere_gap: 2, 3, 7, 8, 9, 10, 12, 18, 19 (nine; 12 and 19 within 1.3F). Fit: 4, 5, 6, 11, 13–17.

Pattern: every failing site's chain starts from a world-coordinate difference (a centre less an apex or a foot, two axes' origins), then projects and takes a norm: about 9–13 roundings at that difference's scale, so 2–3F at the diagonal. The floor covers about 4.6 roundings there (16·box/D). The sites that fit have no world difference in the chain (a last subtraction, a negation, an exact comparison), or an error relative to a quantity already under the band (Taylor tops, ceilings, a closure slack).

Sampled against an exact oracle, two of the world-difference sites stayed under (0.77F and 0.11F); sphere_gap did not (1.2–1.3F). Base's own charge at most of these was rounding_charge(size) = 8u·size with size ≈ D, i.e. 1.7F. That is also under these worst-case bounds: base's charge is not the bound either; it moved the escalation edge out by about a floor.
