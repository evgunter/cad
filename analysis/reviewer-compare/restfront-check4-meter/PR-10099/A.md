# Review of PR 10099 (`restfront/check4-meter`, frozen at 954846265e4, base 581ee821dcb)

## Verdict: APPROVE-WITH-FIXES

Counts: **1 MAJOR, 4 MINOR, 7 NOTE**.

The meter's arithmetic, both curvature bounds and the across-the-edge run all held up under fuzzing and mutation. Against main, the only capability lost on ordinary geometry is the just-off-tangent joint that the body discloses. The one MAJOR is the "run from below at every station" claim, which is false for the first bound read (it is main's behaviour kept, not a regression). The rest are stale docs and rows that cannot fail.

## Findings

### F1 — MAJOR (by the brief's rule: a run over-read). DEMONSTRATED. Sure.
**The first run the meter reads is not a per-station run from below.**

- **Where:** `crates/topo/src/wedge_reach.rs` ~l.610–620 and ~l.690 (`EdgeReach::run` via `runs_from_edge`, and `run_at` = min over faces of max(bound 1, `run_across`)). It is consumed first by `decide_parting` in `crates/geom-brep/src/parting.rs`. The `ReadAcross::run` doc in `crates/geom-brep/src/reach.rs` says "run from below at every station alike".
- **What is wrong:** bound 1 is the farthest of the face's boundary points from the edge's whole carrier. That is a property of the face, and at a given station the face can be far narrower.
- **Reproducer:** extrude the triangle (0,0),(1,0),(1,2e-8) to depth 1 at ε=1e-9, and read `topo::edge_wedge_reach(body, bottom x-axis edge, band)`.

| Body | `run()` | `run_at` at stations 1/8, 4/8, 7/8 | Cap's true width there |
|---|---|---|---|
| Triangle, w=2e-8 | 2e-8 | 2e-8, 2e-8, 2e-8 | 2.5e-9, 1e-8, 1.75e-8 |
| Flag (0,0),(1,0),(1,0.5),(0.9,0.5),(0.9,2e-8) | 0.5 | 0.5 at every station | 2.8e-9, 1.1e-8, 1.9e-8 |

- **Consequence:** at a right angle the true parting at station 1/8 is 2.5ε, inside the band, yet the edge reads as a crease. Both bodies come out **BUILT valid** (the triangle also at w=4e-8, 8e-8, 2e-7).
- **Same on main:** not a regression.
- **Bound 2 is exact here:** with `run_at` reduced to `run_across` alone, it reads 2.4999e-9 at station 1/8. The body still builds, because `decide_parting` settles on `run()` before it ever asks `run_at`.
- **No row covers it:** the `section_run` rows test `run_across` alone, and nothing pins the max with bound 1.
- **Context for weighing:** every face with a corner has an across-run that goes to 0 at the vertex. A strictly per-station run would put in-band stations beside every corner. So the fix may be to the words (the run is the face's) or to which stations are held to it. As written, "each must hold by itself" fails for bound 1.

### F2 — MINOR. BY INSPECTION. Sure.
`crates/geom-brep/src/sector_shape.rs:359`: the doc link was changed from `crate::parting` to `mod@crate::parting`. The code at line 370 calls the public sagitta function `parting` (`enters.rs:656`), not the new meter module. The crate now has a public fn `parting` and a private module `parting`; `crates/geom-brep/README.md:528` ("`parting`") means the function.

### F3 — MINOR. BY INSPECTION. Sure.
`crates/topo/README.md:508–512` still says "*Not yet*: check 4 reads the farther face's run, and the angle alone", linking the two check-4 work rows. The PR does not touch this README, and the rows are still `status: dispatched`. The gap marker now contradicts the code.

### F4 — MINOR. BY INSPECTION. Sure.
Stale prose in `crates/sweep/src/extrude.rs`, which the PR does not touch (no file under `crates/sweep/src` changed):
- `:46` "levered at the walls' extent".
- `:420–428` says of `SliverRim`: "Defense in depth: no admitted input is known to reach it. The wedge is levered at the faces' extent".
- `:1014–1026`, the same.

The PR's own new sweep rows do reach `SliverJoin`, and the lever is no longer the extent.

### F5 — MINOR. DEMONSTRATED. Sure.
**The new rows leave much of the meter unpinned.** I mutated by env switch and ran three suites:
- geom-brep: `parting::`, `dihedral::`, `edge_wedge::`, `reach::`, `contact::`, `certify::tests`, `certify::wiring` (235 rows).
- topo: `section_run::`, `wedge_reach::`, `edge_wedge::`, `tier3_tests::`, `validate::tests`, `splitting::`, `boolean::edge_join`, `euler::tests` (420 rows).
- sweep: the 8 new rows (`a_crease_parts…`, `a_shallow_dome…`).

**Killed:**

| Mutant | Killed by |
|---|---|
| Lesser-of-two lever instead of the exact form | 2 geom-brep rows, dome row |
| Drop the ½ | 9 geom-brep rows, 4 sweep rows |
| `above` without the sin²·K turn term | `the_bends_bounds_hold…` |
| `below` = \|k1−k2\| | same row |
| No sign flip of k2 | `the_bend_is_read_on_one_side…` |
| Non-positive-sine branch returns None | `the_lever_is_the_greatest…` |
| Never read `run_at` | 4 topo rows, 2 dome rows |
| `sliver_at` always Ok | 2 sweep rows only; no unit row |
| Spline window ×8 | `a_closed_splines_face…` |
| Conic second meeting ×2 | 3 `section_run` rows |
| `counted` always far | 8 rows |
| Bound 1 only in `run_at` | 4 topo rows |
| Conic second meeting never counted | 7 rows |

**Survived all three suites:**
- `above` without the min with |k1|+|k2|.
- No cosine fallback in `sine`.
- `any_way` as max instead of sum.
- Tangency read with `bend.above` instead of `bend.below`.
- The from-above step using `run()` instead of `run_above`.
- Not stripping `across` when there is no station.
- Keeping even-use edges in the rim.
- `one_conic` off.
- Pad zero.
- `run_at` = `run_across` only.
- `run_at` taking max over faces instead of min — the "narrower face" itself.
- `section_above` ×1e-3.

The two that matter most are the max-over-faces mutant and the tangency-side mutants: nothing pins that R is the narrower face's, or that the tangency side is read from above with the bend from below. Under the max-over-faces mutant the strip row still passes, for a different reason (`ContactContrary`/`MixedDihedral`), because the helper `named()` accepts any finding that names the edge.

I did not run the mutants against `near_run_bodies`, `tongue_rows`, `boxes`, `cover` or any other sweep rows, so "survived" means these three suites only.

### NOTEs
- **N1 (sure, DEMONSTRATED).** The refusal texts are true and the recourse works, but the wording misleads. `SliverJoin` (joint r=1, off 1e-5) says "enclosure [4.99e-11, 9.99e-6] cannot be classified … Recourse: subdivide the parameter box for a tighter enclosure, or move the geometry, or … tighten the tolerance below 4.999e-12 m". The "enclosure" is two different readings (parting from above, and sine·arm), not a box. "Subdivide the parameter box" does not apply at f64.
- **N2 (sure).** The body's "1.3e-17 at f64" for the thin slab is the ε=1e-6 figure, and the body does not say so.
- **N3 (sure).** Rows that lost their subject:
  - bool5r1 and bool5r2 no longer reach the props door's sphere-loop-cusp refusal or the check-7 hand-on. Those are pinned elsewhere.
  - `review_m2_pr3::fixed_self_loop_dihedral…` used to show "no vacuous Smooth" on a true right angle. It now reads Smooth and refuses at MaterialPairing.
  - `survives_sliver_dihedral_isolated_at_rest` no longer reports SliverDihedral.
  - The `near_run_bodies` rows lost their whole-body-walk assertions. This is disclosed, but I saw no filed follow-up.
  - The shallow dome lost its micro-radian gaps and the 1e-6 pin.
- **N4 (sure).** `section_run/rows.rs` `no_run_is_past…` allows `read <= truth·(1+1e-3)`, and the rows cover only full closed conics. My added arc rows (D, thin segment, slot, lens, two flats, filleted square, notched square; 7 boundaries × every edge × 11 stations, f64 and interval) and random polygons found no over-read (polygons: least read/truth 0.128). My sampled truth was unreliable on the notched square's concave arc; I hand-checked three stations there (0.4, 0.596 ≤ 0.607, 0.9).
- **N5 (sure).** f64 extremes: `lever_over` returns NaN for run = ∞ (with bend 0 or 1) and for bend = ∞ with run 0. Whether a caller can reach those I did not establish; unfinished faces take the below-only path. Ordinary and tiny/huge finite inputs are fine. The closed form matches a brute-force maximum to 6e-16 relative, and the interval form had 0 unsound enclosures in 1953 boxes.
- **N6 (likely).** The contact reader's crossing at a folded arm, and a crease dipping into the band between stations, are filed in `work/restfront/`. That file's own admission ("reads as a crease") is the same class as F1.
- **N7 (sure).** `a_rigid_turn_keeps_a_slivers_volume.rs` picks its floor by `format!("{:e}", tol.eps()) == "1e-9"`.

## Claims, one by one

1. **Closed form — holds.** f64 fuzz, interval fuzz and extremes as in N5. Continuity at q=1 and the non-positive-sine branch by inspection.
2. **κ_rel's two bounds — hold.** A 2M-sample fuzz over θ∈[0,π/2] and all curvature signs found 0 violations of below ≤ |cos θ·(k2 − k1 cos θ)|, |cos θ·(k1 − k2 cos θ)| ≤ above. The interval sign of a zero-straddling value is the hull [−1,1], which is sound.
3. **Run from below — false for bound 1 (F1); bound 2 held.**
4. **Doors vs tier 3 — no disagreement found.** Across turned-box booleans (φ 1e-1…1e-8, 3 ops), step booleans and 20 strip booleans, no body was built by a door and then refused by tier 3. PR and main were identical. By inspection, the door's tangency-from-above run is ≥ tier 3's.
5. **The five readers left at the old lever — by inspection only.** Not demonstrated either way.
6. **Capability lost — matches the body.** Identical probe sets on PR and main: extrusions (tapers, kinks, plates down to 1.2e-8, near-tangent joints, fillets r=1e-2…1e-7, lens, chamfers) and revolves (cones, drafts, domes r=1…1e-6, cone-ball). The only differences were `joint r=1 off=1e-5` (parting 5e-11) and `joint r=1e-3 off=1e-3` (parting 5e-10): BUILT valid on main, `SliverJoin` on the PR. The PR builds joints down to parting 1.008e-8.
7. **Fixtures — arithmetic checked on six.**
   - Kinked junction: Rδ²/2 = 1.5e-7, and the new δ = √(160ε/R) = 0.0231.
   - Seam-split ψ/64 values (the geometry of the "/64" itself is not verified).
   - Bisector lune: δ²/2 = 5e-9.
   - Dome gap: sin²/2κ.
   - bool5r2 dimple: θR = 0.5ε.
   - Thin slab: see N2.
   
   All are right. Rows that lost their subject are in N3.
8. **Refusals — truthful; right edge; recourse works.**
   - `SliverJoin` names loop 0 vertex 1, the joint. At the quoted tolerance (4.999e-12 and four smaller values) the body builds valid.
   - `SliverRim` (dimple lune, θ=5e-8 and 5e-7) names loop 0 segment 4 and quotes 4.999e-11 and 4.999e-10. At ε=4.9e-11 both build valid.
   - Tier 3's strip refusal is `EdgeCertification{NotTransverse, margin 5e-12}`: "its faces are tangent where its description says they cross … tighten the tolerance below 5e-13 m". At 4.9e-13 the finding is gone.
9. **Can the rows fail — partly (F5).**

## Spec deviations
- **Reported by the body:** the loose-readings table (band-edge slab, hairline slit sphere, spline wrap edge), the contact reader's crossing, and the capability-lost list.
- **Not reported:** F1 (bound 1 is not per-station, while the docs say it is), F3 (the README "Not yet" left standing), F2 (the retargeted link).

## Scores
- **Idiom and structure: 4.** The meter is one small module with a single decision ladder, and the run is split into two named bounds. It loses a point for the fn/module name collision and for sines computed by hand beside `parting::sine`.
- **Test quality: 3.** The closed-form and bound rows are sharp: single-term mutants die in one named row. But 12 of 25 mutants survive, including narrower-vs-wider face and the tangency side, and `named()` accepts any finding.
- **Doc and comment honesty: 3.** The PR body is candid about losses and loose readings. The code docs claim a per-station run that bound 1 does not give, and three places outside the diff now describe the old lever.

## Style
Questions exercised: Q1, Q3, Q4, Q5, Q7. Q2, Q6 and Q8 turned up nothing I would report.

- **★ Q5 — `crates/geom-brep/src/reach.rs` (`ReadAcross::run` doc) and the `parting.rs` module doc.** They state that the run is from below "at every station alike". The implementation of that bound is the face's farthest boundary point from the carrier. A reader who relies on the doc will conclude a station-level guarantee that the code does not give. The class is a doc stating the principle as though the current means met it. Sure.
- **★ Q3 — `crates/sweep/tests/` new crease rows, helper `named()`.** It passes on any finding that contains the edge key. Under a mutant that swaps narrower for wider face, the row passes on a different refusal than the one it is named for. The class is rows asserting "refused at this edge" where the claim is "refused for this reason". Sure.
- **Q4 — `crates/topo/README.md:508–512`; `crates/sweep/src/extrude.rs:46`, `:420–428`, `:1014–1026`.** Present-tense design text beside the code describes the lever this PR replaced, and a gap marker announces as missing what the PR adds. The class is governing prose in files the diff did not open. Sure.
- **Q1 — `crates/geom-brep/src/sector_shape.rs:359`; `enters.rs:656` against `parting.rs`.** One crate now uses `parting` for a public function and for a module with a different meaning, and a doc link was moved to the wrong one. Sure.
- **Q1 — `crates/geom-brep/src/dihedral.rs:1253` and `:2995`.** The dihedral's sine is computed by hand beside the new `parting::sine`, which has a cosine fallback the hand copies lack. Unsure whether the difference is intended.
- **Q3 — `crates/topo/src/section_run/rows.rs`, `no_run_is_past…`.** The "never past" row allows a 1e-3 relative overshoot and exercises only whole closed conics. Partial arcs and mixed boundaries are where the counting logic lives. Likely.
- **Q7 — `crates/sweep/tests/a_rigid_turn_keeps_a_slivers_volume.rs`.** The floor is chosen by comparing the tolerance's formatted text with "1e-9". Sure.

## Not checked
- Shells, tilted splits, spline walls and lofts in the PR-vs-main comparison.
- Claim 5 beyond reading.
- Mutants against topo's `near_run_bodies`, `tongue_rows`, `boxes`, `cover`, and sweep rows other than the 8 new ones.
- Whether any caller can reach the NaN inputs in N5.
- DESIGN.md's `[edges]`, `[tolerance.epsilon]` and `[topology.tiers]` text directly, and the bodies of the two check-4 work files.
- Full workspace test run, clippy, and docs build.