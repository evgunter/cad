# Review of PR 10442 at 7a58bc61c26 (lane this lane)

**Verdict: NOT-MERGEABLE-AS-IS.** A fit that is not the band certifies, with a bound of 0.004ε. The hole is narrow (one missing comparison of signs). I found no other bad fit that certifies, and the rest of the argument held on a line-by-line read. The branch also conflicts with main, and no gate has run on it.

"Demonstrated" means run in my clone at the frozen head, `geom-brep` lib tests at opt-level 1, ε = 1e-6 unless stated.

## Findings, ranked

**MAJOR 1. A fit that turns back at a triple knot certifies, and a closed one may cover only part of the band.** DEMONSTRATED. Confidence: sure.
- **Where:** `crates/geom-brep/src/blend_fit/certificate.rs:688-698` (`one_way`), `:232` (`joined`), and the doc at `:94-97`.
- **Cause:** `one_way` accepts each cell whose `c'·T` is wholly positive *or* wholly negative. It relies on "Neighbours share the value at their knot, so … they all have one sign". `rows_of` admits interior knots of multiplicity 3. There `c` is only C⁰, so `c'·T` jumps, and one cell may be positive and the next negative.
- **What I built:** legs of the exact band joined at triple knots, for both witnesses in both forms, certified through `certify_blend`. All of these returned `Ok`:

| Fit, by spine angle | Certified bound (boss's fillet) | What is wrong |
|---|---|---|
| closed, 0→2→0 rad | 4.1e-9 | first and last rows equal, so it reads as "once round"; the described loop is up to **10.7 mm** from it |
| closed, 0→0.5→0 | 1.5e-11 | the same, 12.2 mm |
| open, 0→3→1 | 2.1e-8 | folded back on itself |
| closed, 0→3→1→2π, and 0→3→1→5→2→2π | 2.0e-7, 8.8e-8 | right as a set, but run over three and five times in places |

- **Claims that are therefore false:** "exactly once for a closed fit" (module doc), "The fit goes along the band once, without turning back" (PR body), and "the fit goes once along the band" (`crates/geom-brep/README.md`, O3).
- **Reach:** the fit door makes only simple knots, so nothing in this PR mints one. The certifier is what later units trust, and its contract is to trust neither the fit nor how it was made.
- **A fix that works:** I required one common sign over all cells. Every fit in the table then refused `Unproved{Turn}`, the plain once-round fit still certified, and the 11 rows still passed. Limiting multiplicity to 2 should do as well (not run). The existing turning-back row uses a smooth fit, so it cannot see this.

**MAJOR 2. The fit door refuses ordinary good bands, because a poor first round ends the fit.** DEMONSTRATED. Confidence: sure.
- **Where:** `blend_fit.rs:356` and `:359`, the two `?` in the loop of `fit_to`, with `SEED_CELLS = 16`.
- **Cause:** a cubic through 16 sections can overshoot to a negative middle weight, or have no findable spine. The door returns that error and does not refine. The comments there say that no round's refusal is about another's. These are.
- **Cases:** I changed only the seed count.

| Case | 16 seeds | 64 | 256 |
|---|---|---|---|
| 1 mm fillet, 8.9 mm hole through an 11 mm shaft (sides Against, Along) | refused | ok | ok |
| the same family, spine radii ratio 0.999 and 0.9999 | refused | refused | ok |
| 10 mm and 4 mm cylinders at 10°, 0.5 mm fillet | refused | ok | ok |
| the same at 5° | refused | refused | ok |

- **The refusal is not true.** It is `Structure(NonPositiveWeight)`, at every ε, with the text "could not assemble a spline … weight 28 is -0.12", rather than a stall or a wall. The PR body discloses no such limit.

**MINOR 3. A chamfer refuses because an iteration called Newton's is not one.** DEMONSTRATED (the refusal in Rust; the cause in a Python replica of the solve). Confidence: sure of the refusal, likely that this is the whole cause.
- **Where:** the second solve of `Band::spine_of_feet` (`spine.rs`). It holds the row `t` fixed while `(middle − x)·t(x)` also varies through `t`. So it converges linearly, at a ratio of about the spine's curvature times the offset of the feet's middle.
- **Ratio just under ½:** it uses up `NEWTON_STEPS = 32` while its steps are already 1e-14 m, and returns `None`. The 0.5 mm chamfer at 20° is this case (ratio 0.49, converged at step 40). It refuses at 16, 64 and 256 seeds.
- **Ratio over ½:** the stop rule accepts at the first step under 1e-6 of the length, leaving `c` about 1e-10 m off in the replica. That would starve ε = 1e-12.
- **Ratio near 1 (10°, 0.5 mm):** it does not converge.
- The message, "rests on no spine of its supports", is false for these. The doc of `newton` ("which Newton's are") is false for this caller.

**MINOR 4. "Two removals fail nothing" understates what no test holds.** DEMONSTRATED by plants. Confidence: sure.
- With each of these removed, all 11 rows stay green:
  - `slip`, the `η|T'|` allowance in `one_way`
  - `swing` in the chamfer cell
  - the contacts' turn `2r·max ω/cos(θ/2)` in `moved`
  - both `straight` tests, for the first and last cells
- Loosening the contraction from q ≤ ½ to q < 0.99 also passes.
- By derivation each term is right and needed. The PR's statement that each term was removed in turn, with two exceptions, does not hold.

**MINOR 5. Both terms said to stop no bad fit do stop one, and the code says otherwise.** DEMONSTRATED. Confidence: sure.
- **Cover:** two planes whose normals differ by 0.045 rad, r = 1 mm, an arc 0.25ε high, the middle control point set beyond the first end along the chord. Without the cover test the fit certifies at 0.65ε while running **2.5ε past the foot**, and at 0.75ε while running 5.6ε past. With it, `Unproved{Cover}`.
- **Tilt:** an open stretch whose end section is bowed 20 µm along the spine at its middle control point. Without the tilt term it certifies at 0.37ε while the true end arc's middle is **8.3ε** from the fit. With it, `Bound` at 20ε. The author's second-order argument holds inside a stretch and fails at an open end.
- So keep both, and add these two as rows. The doc of `a_fillet_wrong_only_between_its_edges_does_not_certify` (`rows.rs`) says neither kind of bad fit exists. That comment is false.

**MINOR 6. Readers that still say "offset" to a user whose face is a blend.** BY INSPECTION. Confidence: sure of the text.
- `crates/topo/src/validate.rs:5464`: `ApproxCertification` renders "a face's fitted **offset** surface no longer certifies against the surface it approximates". This is the at-rest message of every blend that fails.
- `validate.rs:5470`: `ApproxLaneUnsupported` says the same.
- `crates/geom-brep/src/offset.rs:316`: `ApproxNesting` says "already a fitted offset" for any `Surface::Approx`.

**MINOR 7. The class and the text of some refusals.** Confidence: sure.
- BY INSPECTION: `validate.rs:4427` says that `NotABand` and `SpineUnfound` are refusals "which no stored band raises", or descriptions of no blend. `measure` raises both on stored fits. So a stored band that fails to find its spine aborts as malformed, where the same fit failing a bound is in-band.
- DEMONSTRATED: `fit_to` returns `Unproved` for a fresh fit with the stored fit's words. For an open stretch 1..2 rad with its witness at 0, on the *same* branch, the user reads "it is another branch of the blend than the one described … make the blend again at this tolerance". The door knows both the witness and the stretch, and could refuse the request by name first.

**NOTE 8. The PR conflicts with main** in `.config/nextest.toml` and `scripts/gates/knots-f64-interim.counts` (from `git merge-tree`; main is 1190 commits ahead). It is a draft.

**NOTE 9. An open stretch that nearly closes refuses `Turn` when its gap is within about 2η.** DEMONSTRATED: hole's chamfer, 0..6.2831 rad, a gap of about 0.26 µm. It is conservative, and the words do not say so.

## What became of each claim

1. **The argument.** I re-derived the contraction (singular values, η, q), the ball section (ends, whole, `c` to `s`), the chamfer's Gershgorin bound and foot side, `one_foot_each_side`, once along, and the branch.
   - The only step that fails is the common sign, MAJOR 1.
   - Bounds are over whole-cell Bernstein hulls. The samples (Greville points, Newton) only choose `c` or a direction.
   - Refused square roots and `NaN` do refuse. Cells join at a simple or double knot, and at the seam.
   - Units are consistent: `q`, `ω`, `sine` and `σ` are ratios or angles, and each is multiplied by a length before it meets one.
2. **No bad fit certifies: falsified by MAJOR 1 only.**
   - Refused as they should be, or certified only while within ε by the oracle: both feet turned together, a wrong radius, a sheared section, middle weights × 1e-9 to 1e9, and `NaN`, `∞` or 1e200 in the net. Shear is over-charged, never under.
   - 240 random single-control defects: 126 certified, and the oracle's distance was at most 0.98 of the bound. 114 refused, 45 of them within ε.
   - Partial cover: the description names no stretch, so an open part of the band certifies by design, and `BlendDescription`'s doc says so.
3. **The two untested terms:** both needed, MINOR 5.
4. **Once round and the branch.**
   - Two cylinders with a relative radius gap of 1e-2 down to 1e-10: the other loop always refused `Branch`, even with the loops 0.3 µm apart.
   - A true witness exactly at the near-touch refuses for the ball once the gap is 1e-6 or less.
   - The 1e-8 and 1e-10 chamfers refuse `SpineUnfound`.
   - A witness 10 µm off is accepted. One 100 µm off is refused or accepted by direction.
5. **Good fits.** Certified: plane, cylinder and sphere pairs, spheres in both orders, all four sides for crossed cylinders, 10 µm to 10 m, and plane pairs with 1e-4 to 3.14 rad between normals. It starts to refuse at shallow crossings and near-equal radii, MAJOR 2 and MINOR 3.
6. **The margin is not a defect.** I rotated bands and moved them 0, 0.1, 10 and 1000 m.

| ε | bands | bound/ε median | max | refusals |
|---|---|---|---|---|
| 1e-6 | 80 | 0.35 | 0.947 | 0 of 320 |
| 1e-9 | 80 | 0.68 | 0.987 | 0 of 320 (worst drift 6e-4 ε) |
| 1e-12 | 24 | 0.63 | 0.740 | 13 of 24 at 1000 m, none nearer |

   - The 13 are coordinate rounding (an ulp at 1 km is 1.1e-13 m), which is what re-deriving at rest accepts.
   - None of these bands was over 0.99ε. In another sweep one was at 0.998ε, so a refusal near the origin is possible and rare.
   - I moved the description and fit by hand, not through `topo`'s slot. I did not try mirrors.
7. **Readers.** I followed every match on `SurfaceDescription`. None takes a distance, normal bound or curvature from a blend as an offset's: the certificate enum forces the choice, and `SurfaceSlot::offset` compares the blend's length only for scalars that never read a record. The faults are the messages in MINOR 6.
8. **Periodic fit.** By inspection the split keeps the old arithmetic term for term. The seam's two rows are the first row's own bits. The new unit row compares two callers of one shared solver, so it would not catch a change to both.
9. **Costs.** Sections 35 / 131–257 / 861–1027 at ε = 1e-6 / 1e-9 / 1e-12, consistent with the PR's counts. My times at opt-level 1 are 0.02–0.04, 0.10–0.34 and 0.8–1.5 s. At 1e-13: 1027–2051 sections, up to 3 s. Growth is near ε^(-1/4), as said. I did not re-take the unoptimised times.
   - **Tests:** the oracle is truly independent. The nine slow rows earn their place. The comment in `nextest.toml` lists costs for seven of the nine.

## Deviations from the spec

- The row asks for both witnesses, in both forms, at every ε, and for refusal of fits moved, on the wrong side or branch, or slipped. That is met.
- The kinds not served, f64 only, and no copy-out test are disclosed. The first two have rows. The copy-out gap has none that I found, and should be named in the unit that first puts a band on a body.
- Not disclosed: MAJOR 2 and MINOR 3.

## Style

**Questions exercised:** Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only for the files touched.

- **Idiom and structure: 4/5.** `support.rs` really is the one place that knows a kind, and the `Level` abstraction is good.
- **Test quality: 3/5.** Strong oracle and well-chosen bad fits, but five plants survive and the turn row misses the C⁰ case.
- **Doc and comment honesty: 3/5.** The derivation is clear and mostly exact. Three sentences are false (MAJOR 1, MINOR 3, MINOR 5).

Those that matter most come first.

- **(sure) Names that say Offset and now serve both:** `OffsetFitLane`, `OffsetFitError` (with a `Blend` arm), `certify_offset_over`, `HeldOffset`, `HeldOffsetCertificate`, `OffsetClassification`, `SurfaceSlot::offset()`, `OFFSET_FIT_DOOR_HOLDERS`. `SurfaceSlot::offset()` returning a blend beside `FitCertificate::offset()` returning `None` for one is the worst pair. No row schedules the rename.
- **(sure) An invariant held by a comment** (`certificate.rs:688`). It is the MAJOR. The class is "adjacent cells agree because the polynomial is continuous". I looked for others, and the uses of `c` and `T` themselves are fine, since both are continuous at any admitted knot.
- **(likely) Three near-copies of one solve** in `spine.rs`: `onto_spine`, `in_plane` and the closure in `spine_of_feet` differ in one row and one right-hand side. The third is the one that is wrong.
- **(likely) `ball_section` takes nine arguments** under a clippy allow, and `measure` is about 150 lines. A small struct for the fit's channels would carry both.
- **(unsure) `fit_blend_spec` is public as a free function and as a lane method.** Two doors to one thing.
- **(unsure) `offset_of`** in `offset_fit.rs` ends in `unreachable!` because the shared certifier returns the enum. Calling the offset's certifier directly would avoid it.
- **(sure) `BlendFitError` carries `support` and `u` fields** that its messages discard (`support: _`, `SpineUnfound { .. }`). A user with two cylinders is not told which one.
- **(unsure) Size.** About 1,840 lines are the module and 770 its rows. I would not cut the module. The dozens of `let … else { panic! }` edits in tests might be one helper.

## What using it showed about scope

- The door is pleasant to use: supports, sides, length, a point and a stretch are enough, and it was fast and right over a wide range.
- What is missing in practice is resilience at the start of the fit. The first general case that a user tries after the tee (a hole nearly as large as its shaft, or an oblique branch) is refused with a message about a weight.

## Not checked

- Anything on a body: tier 3, mirroring and copying through `topo`, `sweep`'s tests, the demos, docs, clippy, the source gates.
- A bad closed fit that only the tilt term stops, for example near a fold.
- Costs at opt-level 0. The `Interval` and dual lanes beyond reading the types.
- I saw that lane directories named this lane and canal-rev-e exist, and opened neither. I saw no other review.

## Gate runs looked up

The only check on 7a58bc61c26 is run 51529489600, job "merge ref": **failure**. It says that the PR conflicts with main and that CI created no run for this push. So there is no `gate ok`, no lint and no test result at this commit, and the body's local runs are the only evidence. They leave out `sweep`'s tests, which this diff edits.

The probes and planted faults are in `/home/user/scratch-this lane/probes.patch`, which applies to the frozen head (select a plant with `CANAL_MUT`). Worth keeping as rows: `p1_triple_knot`, `p2_tilt`, `p3_cover`, and the near-equal cases of `p4_spread`.
