# Review: PR 8634 `embed/contact-depth` @ 39f4dd1b99 (diff 72682e4ba2...39f4dd1b99)

**Verdict: APPROVE-WITH-FIXES.** I found no MAJOR. The mathematics holds at every site I checked, and every mutant the PR lists goes red as it says. But hosted CI on the frozen head is **red partly on this unit's own account** (M1), and the corner's reported deviation rests on a justification that is false (M2). Probe branch: `embed/contact-depth-review-375fb9` @ 2786f8ea3e (no PR).

## MAJOR
None. Nothing I built or mutated certified a crossing of more than ε.

## MINOR
- **M1. Hosted CI red on the head, two of the causes this unit's** (DEMONSTRATED: run 49257114076, head 39f4dd1b99, `test (kernel)` failed). Class: test gap / process.
  (a) The slow-set entry `topo: clearance::lens_pencil_rows::the_curvature_is_read_from_below_at_any_angle_and_radius` (`.config/nextest.toml:1274`) names the row this diff renamed. It "matches no test". The renamed row `the_lens_is_read_with_no_length_at_any_angle_and_radius` is now in the fast set at 0.746 s alone against the 0.25 s bar for an edited row.
  (b) The new sweep row `a_brick_on_a_tangent_cylinder_holds_a_tie_and_a_horn::the_tie_pair_is_parted_and_the_body_refuses_at_its_horn` costs 2.19 s alone against the 0.25 s bar for an added row.
  Inherited, not this unit's: lint's `payload-rung-sweep` on `StrangerPart` (as ruled); the `near_run_bodies` "listed twice" entries (4 copies already on base 72682e4ba2); the near-run, notch, fin-crown and closed-spine timings.
  The PR body's "Gates" section reports green and never ran check-fast-set-times or check-slow-set-names, so its gate claim is contradicted by the head's own run.
- **M2. The corner point's split cannot resolve a deep corner. It walks to the floor, not to a refusal naming the contact** (DEMONSTRATED, probe `tied_rows::review_probe_a_deep_corner_splits_at_every_cell`). Class: contract (and the doc claim behind it). I took the corner row's sphere/plane at β = 1e-2 and halved the cell 45 times down to 2 mm·2⁻⁴⁴. Every halving read `Split`. G at the corner point is fixed, and L and S converge to their values at that point, so G²/(2L) evaluated at the point is a lower bound for every cell holding it: the same monotonicity argument that licenses the end's point-first refusal. The deviation's reason, "a smaller cell narrows L and S" (`corner_depth` doc at injective.rs:2003-2021, the PR body, the row's doc), is false in exactly the case it is meant to cover. The contract says that where no smaller cell can resolve it, the question refuses naming the contact. Here it refuses at the depth floor under a different name, at the floor's cost. A point-first read at the corner is constructible.
- **M3. The shell op's sentence describes only half of `TangentContact`** (`shell.rs`, the new `R::TangentContact` arm): "could cross beside it deeper than the band". The refusal also fires where the relative curvature is not one sign at the point (`!curves_off(here)`, the infinite-radius case `margin_reach_rows::the_class_decides_which_separators_run` pins). `clearance.rs`'s doc and `say()` name both halves. Class: doc.
- **M4. The live-path rule is unmet, and I could not meet it either** (claim 8). Class: test gap (program rule 1).
  - The **end** argument holds by inspection. An End needs α × lever < Kε, where the lever is `folded_lever_arm` = min(1/κ, reach). So depth > ε needs κ·reach² < K²ε/2 (≈ 5e-8 m), and there the faces stay within ≈ Kε of each other over their whole reach.
  - The **tie** has no such argument in the filing. If tier 3 admits slopes up to Kε/arm with κ just past 2Kε/arm², the depth reaches Kε/4 = 2.5ε. I did not trace what tier 3 bounds the slopes by (`tied_vertex::read_tie` decides only the parting's sagitta), so the tie may be the constructible must-refuse body. `unsure`.
  - Not attempted: a curvature changing sign along a contact (needs a spline contact) and a reached cusp.
- **M5. Rows pinned as "must refuse" are bodies that do not cross** (DEMONSTRATED, probe `review_probe_the_depth_is_blind_to_the_rates_sign`). Class: test gap. The depth r²/(2κ) ignores the rate's sign. In these rows the rate and curvature point the same way: a cylinder leaving at +α and curving to +y, which in the cell never dips under y = 0. That case refuses exactly like −α, which does cross by R·sin²α/(2cos α).
  - Rows: `contact_depth_rows::a_contact_leaving_at_an_angle_refuses_at_its_point`, `tied_rows::a_tie_leaving_at_an_angle_is_read_by_the_depth_it_concedes` and `crease_rows::a_creases_curve_is_read_by_its_bend_and_its_depth` ("twice the zero": tilt toward the parting, bend toward it).
  - The contract's depth is sign-blind, so the code is the contract. But the rows' docs call these crossings the proof concedes when no crossing exists, and a sound sign-aware depth would turn them red.
- **M6. Survivor `mB`: `sine_along`'s slope enclosed at the piece's middle point, not over the piece. No row goes red.** Class: test gap.
  - On every analytic contact g varies at most linearly along the side (cylinder, cone and torus contacts: g ≡ 0), so the mutant is exact there.
  - It under-encloses only where g″ ≠ 0 along the side, which takes a spline contact. At an End tier 3's band bounds the true sine anyway.
  - So I do not judge it able to turn an invalid body `Embedded`. But the enclosure's domain has no pin.
- **M7. A tie's point-first refusal pre-empts this cell's later arms** (BY-INSPECTION, `first_order` at the `deep.get()` early return, injective.rs:17635). `TangentContact` is returned before the vertex-alone planes and the remaining separators are tried. Main's tie reading returned false where not `level`, and those arms then ran. A tie that parts at first order with depth over ε (the sign-blind case in M5) now refuses where main could have certified through those arms. The identity run says no body in the population does. `unsure`.
- **M8. Claim-12 miss: `opening`'s guard multiplies a rate by a length and decides it at the band** (injective.rs:2371). The guard is `is_zero(t.off * t.reach, band)`, with `reach = |f|·width`, the cell's own reach, beside the tie. It only narrows (refuses or splits), so it is not unsound. But it is a rate × length decided against the band, where the contract says "no rate is multiplied by a length". Pre-existing; untouched by this diff. Class: contract.
- **M9. Filing honesty.** Class: doc/claim.
  - `a-sound-crescent-tip-body-carries-two-coincident-unshared-edges` is banded P3 as "latent unsoundness". The body it describes is pinned `SOUND` (`Tip::Built`) by the finish while its boundary meets itself, which is `work/README.md`'s P0 "a live wrong answer" (or at least P1). I did not re-measure the coincident edges, so the diagnosis is untested by me. `short_arcs_at_a_crescents_tip` passes on the head (it pins `Built`).
  - `the-certificate-proves-no-depth-for-the-conceded-crossing-between-an-ends-stations` stays `status: open` although the unit row says it "Closes" it and the new section says the fix landed.
- **M10. The sweep row's doc overstates what it asks.** It says "in every pose: the wall and the cylinder, asked alone, are embedded", but the pair alone is asked only as built (the `pair` block after the pose loop). Class: doc.

## NOTE
- N1. `mC` (radius from the enclosure's largest magnitude) survives. At a point the enclosure is rounding-wide, so it is near-equivalent. The recourse is a display number. No action owed.
- N2. A contact point where κ = 0 that is no cell's middle is never read first. Such a cell splits to the floor, not to `TangentContact` (decision 5 covers only middle points). This is inherent to reading the middle point.
- N3. Point-first on an end refuses from one separator's failure while the other separator only splits. The depth is symmetric to first order (relative twist is zero along a tangent contact), so near the threshold the two can disagree by rounding. Edge case. `unsure`.
- N4. The cusp now fires only on normals opposed to rounding. In-band near-cusps that the old reach-levered reading routed to `Cusp` now walk to the floor (the refusal's kind changes). It certifies nothing (confirmed by inspection).
- N5. This unit newly certifies near-flat contacts: the sign is strict, and a tiny κ with a ~0 rate gives a ~0 depth, where main's sagitta refused. That is inside the ruled contract; the band-proximity over a long reach is the distance asks' business.

## Claims
1. **Sound at each site: held, by inspection.**
   - `contact_depth`: parametric Taylor along chart lines. Dividing g by |∇ψ|·|Φ_w| over the side piece and h by |∇ψ|·|Φ_w|² over the cell gives an upper bound, since S_cell,hi ≥ S_side,lo.
   - `corner_depth`: G ≤ |g_a|+|g_b| at the corner point; L is `cornered`'s floor over R; the same S over R. Upper bound.
   - `tied_parted`: rate and bends are per metre because `ray`/`parting_dir` are unit (`direction_and_length`). The rate is read at the vertex, κ over the arms.
   - `lens_bends`: the dropped −H′s″/s′ term is harmless, because the parametric Taylor bound with |C′|²_hi ≥ |C′_W|² is conservative.
   - `depth_within`: r = max|first|.
   - Decision 4's sum is not constructible: no edge error reaches these readings (`Rim` carries none). I agree with the filing.
   - The one caveat is sign-blindness (M5), which only refuses.
2. **The enclosure: held, by inspection.**
   - g′ = Hψ[Φ_t,Φ_w] + ∇ψ·Φ_wt. The polarisation with zero acceleration is correct, and g′ is enclosed over the piece's side box.
   - `CONTACT_PIECES`: exhaustion returns only `Split` (code). Under `mD` the three red rows are all `Within`→`Split` controls, none a `Refuse`. Body verdicts were not rerun under `mD`.
   - **7.2e-15 vs 0.07: not re-measured** (no kiss instrumentation). My probe is one piece over the whole side. On the cylinder the widths are identical along and over the side box (Φ_w constant). On the posed torus's top circle: 1.26 along against 2.37 over the side's box. The form needs its halvings.
3. **Point first.**
   - Monotone for the end and the tie (inclusion isotonicity: rate ⊇, least κ ≤). Held.
   - The radius is 1/least|κ| and infinite on a zero-holding enclosure, which is what the contract names. Held.
   - It fires only on pieces whose zero lies along End/Seam edges. A Seam's `Deep` is dropped by `seam_parted`'s `== Parted`. Held.
   - See N3 and M7.
4. **What went: held for what I ran.**
   - `extent_of`, `parts` and `Psi::lipschitz` are `#[cfg(test)]`; no production reader is left.
   - See N5 for what newly certifies.
5. **Cusp: held.** It cannot fire on a G1 seam (the sum is 2n). It misses a cusp opposed only near an end (stated). It routes only.
6. **Lens: held, by inspection.** ψ_sep = Q/(ρ+r). On the other face Q = μP_eP_f + R, with μ decided one sign (`curves_off` on |μ|) and the planes' sides checked. So ψ ≥ −|R|/r, within ε where R is decided Zero. κ only sizes the ball. I could not construct a counterexample.
7. **Seam and corner.** The corner is falsified (M2). For a deep seam, `Deep` is dropped and the pair falls to the other arms; whether those resolve it I could not tell.
8. **Must refuse:** none built. See M4.
9. **Spot-checks on the head, all green** (gate env, opt 1, f64; not compared against main):
   - My probe `review_probe_end_bodies_in_every_pose`: lune extruded ±1, lune as a hole, crescent partial and full, sphere-cone on axis. 24/24 `Embedded` in the four poses.
   - `a_brick_on_a_tangent_cylinder…` (the tie body).
   - `short_arcs_at_a_crescents_tip`.
   - `a_turned_sliver_validates_and_measures_its_own_volume` (one of the four the hooked reruns did not cover).
   - `a_declared_wedge_0_kiss_holds_by_the_second_order_arm`.
   - `a_plane_tangent_to_a_hole_keeps_its_tied_vertices`.
   - `wedge_end_doors::a_plane_tangent_to_a_hole_answers_every_op`.
   - `…_holes_union_is_embedded_whichever_side_hole_and_tilt`.
   - **Tour not run**: a release build of the detached workspace was beyond this box's memory and time.
10. **Mutants:** table below. Every one the PR lists reproduces by name.
11. **Census:** `certified_endpoint_census` is 5/5 on the head, run with probes removed, `--run-ignored all --ignore-default-filter`; injective.rs is at 374/149. Each new read asks first: `least_curvature`, `sine_along` (speed), `corner_depth` (speed), `shared_normal` (norm), `tied_parted` and `lens_bends` (the bend's `is_certified`), and `depth_within` (`first`). Held.
12. **Class sweep:** M8. The pencil's ball is the cell's reach against √(2ε/κ) and routes only. I also swept for `sagitta`, `Margin::levered`, `extent_of`, `.arm` and `edge_runs`/`vertex_runs` below line 24000 (production): only test-only `parts` and the dead `Facts` fields remain.
13. **Docs:** M3, M9, M10, plus the stale prose in the Style section.

## Mutants (topo `--lib --profile ci`, filter `injective::|order_two::|near_run_bodies|clearance::|shell::`, 730 rows; all 730 green under the survivors mB and mC, so the set is green on the head)
Each is a text replacement in the head's source.

| Mutant | Definition | Red |
|---|---|---|
| m1 | `depth_within` returns `Some(depth)` undecided (every site) | 15: the PR's 13, plus the corner row and `order_two::rows` |
| k1 | `corner_depth` always `Within` | 1: `a_corner_leaving_its_separator_at_a_rate_is_read_by_its_depth` |
| m2 | `sine_along` reads `psi.rate(q, fw)/speed` over the side box | 1: `a_posed_torus_on_its_top_circle_is_read_along_the_contact` |
| m4 | the cell's least κ replaced by κ at the cell's middle point | 1: `the_depth_reads_the_least_curvature_over_the_cell` |
| m6 | both point-first `Refuse` returns become `Split` | 8, the PR's list exactly |
| s1 | the tie's `kappa = bend*toward*(-1)` | 23, the PR's count |
| g1 | `gradient_norm` dropped from `curving_on` and `sine_along` | 1: `the_depth_is_in_metres_whatever_the_gradient` |
| mA (mine) | the over-cell least κ taken from the contact point's `here` | 1: `the_depth_reads_the_least_curvature_over_the_cell` |
| mB (mine) | `sine_along`'s slope box at `(m,m)` | **0: survives** (M6) |
| mC (mine) | radius from the largest magnitude | **0: survives** (N1) |
| mD (mine) | `CONTACT_PIECES = 1` | 3, all `Within` controls turned `Split`; never a verdict: `a_posed_torus_on_its_top_circle…`, `a_plane_leaving_a_seam_ruling_is_parted_by_the_cylinders_carrier`, `a_side_along_a_seam_and_a_crease_is_not_read_at_second_order` |
| mE (mine) | the depth decided against (Kε, K²ε) | 9: the contact, crease, lens, tie and `order_two` depth rows |

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8 (partially). Q6 is in Spec deviations.

- `injective.rs:714-725`: `Facts.edge_runs`/`vertex_runs` are kept and filled in production under `expect(dead_code, "no reading takes them")`. Tier 3's runs are crossed for every face's facts and read only by rows. Dead data with a production cost. `likely`.
- `injective.rs:1581` `parts`, `:16091` `Psi::lipschitz`, `:17992` `extent_of`: production readings retired to `#[cfg(test)]` and kept alive with their rows. The rows now pin code no path runs (Q3: they can go red only for a reason no user meets). `sure`.
- `injective.rs:1706` `curves_off`, `:2312` (tie `read`), `:14288` `lens_bends`, `:19806` `cusp`, `:1958` `least_curvature`: one question, "is this enclosure one strict sign", spelled five ways. They are `decide(...) matches Pos|Neg`, `definite_as(...) == Some(Positive)` (twice), `decide(...).is_ok_and(!= Zero)` per component, and a hand `lo>0 / hi<0` with its own `is_certified`. `sure`.
- `injective.rs:1904/2023/2284/14288`: one depth, four pre-packagings.
  - `contact_depth` goes through `least_curvature`; the tie and lens take `kappa.lo()` after a separate sign decide; the corner builds `|g_a|+|g_b|`.
  - Every caller passes `metres_per_unit = 1.0`, a knob never varied (Q7). Its only effect is the merge note's zero-speed divergence from main's copy.
  - `sure`.
- `injective.rs:1997, 2043, 3670`: the "enclosure certified and lower end > 0" guard on a speed or norm is written three times, with `partial_cmp(&0.0) != Some(Greater)`. `likely`; there may be more elsewhere in the crate.
- `injective.rs:1916, 2332`: the refusal radius `least_curvature(here).map_or(INFINITY, |k| 1/k)` is written twice. `likely`.
- `injective.rs:1716-1757, 1839-1854`: three enums for one ladder. `EndRead {Parted, Undecided, Never, Deep(f64)}` mirrors `Depth {Within, Split, Refuse(f64)}`, then `EndExit`; `second_order_edge` translates one into the other. `likely`.
- `injective.rs:17627, 17797, 17869, 17879`: a `Cell<Option<f64>>` out-parameter threads the tie's refusal through `pieces_parted`'s `||` chain. `notch_apart` passes a throwaway `Cell::new(None)`, so a tie refusal on the notch path is silently dropped. A side channel where a return type would do (Q7). `likely`.
- `injective.rs:219-222` (module doc) says the second-order arm "concedes the first-order terms of its Taylor reading … at a sine zero only to the band". `:1611-1614` (`curving`) says "but those within the conceded first-order terms". Both describe the conceded-unbounded first order that this unit replaced with the depth. "What went" text still live (Q4). `likely`.
- `injective.rs:2596-2602` (`lean`) still reasons with "the band's threshold at the arm, `K·zero/arm`" and "a cell shorter than `√(zero·arm/K)`". The certificate no longer reads the arm, and the opening is a sign. The argument's premise is gone (Q4: the doc rotted). `sure`.
- `injective.rs:15807` (`Implicit` doc): production prose cites "the test-only `Psi::lipschitz`" as what reads the length property. `unsure`.
- `injective.rs:43`: the module-doc line runs to ~120 columns after the edit; cosmetic. `sure`.
- `injective.rs` `Boundary::with_tie`, and the `departure` doc "That refusal fires on no body": a fail-closed defence for a state the doc says is unreachable, kept with its fixture row. Q7 taste. `unsure`.
- `crates/sweep/tests/a_brick_on_a_tangent_cylinder_holds_a_tie_and_a_horn.rs:60-100`: the row pins a valid body's refusal and the face keys by `Debug` strings (`"FaceKey(6v1)"`). It can go red only when either changes, which a correct horn reading would do (the doc says so). A characterization pin of a wrong answer. `likely`.
- The same row cannot see the tie reading. `s1` (bend sign flipped) was not run against sweep. The pair alone is asked once and is Embedded on the head; whether it is also Embedded on main through other arms is untested, so it may not pin the tie reading at all. `unsure`.
- `order_two.rs:31-37`: accepts `metres_per_unit >= 0.0`, so a zero speed reads depth 0, Within (the merge note). Q1: two copies of one function diverge on that input, and the shared home lives inside topo with main's own copy. `likely`.
- Q8: I read every function this diff adds or rewrites in full: `depth_within`, `curving`, `curving_on`, `cornered`, `curves_off`, `second_order_edge`, `end_parted`, `contact_depth`, `least_curvature`, `sine_along`, `corner_depth`, `tied_apart`, `tied_parted`, `opening`, `tied_read`'s change, `lens_bends`, `lens_parts`, the `pencil` change, `cusp`, `shared_normal`, the `first_order` and `seam_parted` changes, `TangentContact` and its `say()`, and the shell arm. I read every new row in `contact_depth_rows`, the restated tie and crease rows I cite, the sweep row, and every work file.
  - **Not read:** the rest of injective.rs's 59,446 lines; the lens/pencil row bodies beyond their docs; most restated crease rows' bodies.

## Spec deviations
- **Reported, judged:**
  - The cusp's middle point: an improvement (Q6 satisfied).
  - The pencil's missing depth: correct; claim 6 held.
  - The corner splits instead of refusing: **not** an improvement. Its reason is false (M2), and it is unscheduled: no filing.
  - The seam splits: acceptable, since a seam's faces lie on opposite sides.
  - Decision 4 and the live path: filed.
  - Row 8's contrast is gone and the issue was re-worded: fine.
- **Unreported:**
  - The depth is sign-blind, so rows pin non-crossings as must-refuse (M5).
  - A tie's refusal pre-empts this cell's later arms (M7).
  - The shell sentence names half the refusal (M3).
  - The renamed lens row and the new sweep row break the slow-set gates (M1).

## Rubric
- **Idiom and structure: 3.** The depth has one home, but the sign is spelled five ways, there is a three-enum ladder, a `Cell` side channel, and dead production fields.
- **Test quality: 3.** All the PR's mutants reproduce, and the controls carry the reds. But two of my mutants survive (one an enclosure's domain), the must-refuse rows pin non-crossings, and two rows break CI's time gates.
- **Doc and comment honesty: 3.** The new functions' arguments are checkable from their own docs. Stale first-order and arm prose remains (module doc, `curving`, `lean`); the corner's reason is false; the shell sentence is half; the gate claims contradict the head's run.

## Executed vs read
- **Executed:**
  - the 614-row base set on the head;
  - 12 mutants, each built and run on 730 topo rows;
  - 3 topo probes;
  - 8 sweep rows, including my end-body probe (24 verdicts);
  - the endpoint census (5/5);
  - the hosted run's job logs and annotations.
- **Read only:** claims 1, 3, 5, 6, 12 and 13 (by inspection); the PR's identity census numbers; the main comparisons; the 1e-6/1e-12 rows; the tour.
- **Wall clock:** about 1 h 45 min (09:48–11:33 UTC). Most of it was a cold opt-1 topo test build at 1 job: 3 jobs ran out of memory on this box.
