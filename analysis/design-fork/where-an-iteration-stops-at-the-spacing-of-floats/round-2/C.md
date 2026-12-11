## For Ev

**Recommendation (likely; the measured parts are sure).** Both loops stop on what they observe and say nothing about rounding. Two places remain entitled to speak about rounding: the exact comparison of float spacing with ε (`SweepFloor`), and the `Interval` certificate, from its own enclosure. I moved on four of the six open points, and I withdraw the centre of my first report (a reading "at one point at `Interval`" to name the reason).

Terms:
- *The march* is the `f64` tracer that proposes intersection points; nothing it says is trusted.
- *The certificate* is the `Interval` check that decides.
- *Limb 2* is the check that an edge's curve lies on its surface within ε, by halving spans in rounds.
- *The box* is the session box, 1e3 m. *ε_min* is the least admitted ε, about 2e-13 m at K = 10.
- *Observed stop*: Newton keeps the best state it saw, and stops at 1%·ε, after two corrections in a row that do not improve it, or at its fixed cap.

**Premise check (sure, measured).** The question assumes the march is an iteration "whose progress is limited by the spacing of floats". Inside the box it is not. Every spline-wall state reached the 1% target, even at 1000 m at ε_min. The limit was the predicted noise, not the floats.

### What I measured

Scratch debug build of `origin/main` with probe code that is never to be merged.

1. **The march settles everywhere in the box under the observed stop.** A plane against a spline wall, by placement:

| ε | certifies today | certifies under the observed stop |
|---|---|---|
| 1e-12 | 0–500 m (refuses from 520 m) | 0–1000 m, every placement |
| 4e-13 | 0–100 m | 0–700 m |
| 2e-13 (ε_min) | not run | 0–300 m |

 A cylinder against a sphere certifies at every in-box placement at 1e-12 and at 2e-13.
2. **Newton refused no state:** 0 of about 170 000. The worst kept in-box state had residual 0.28 ε (quadric, 1000 m, ε_min). An accept share of 0.5 and of 1.0 gave the same certifying rows and the same refusing rows.
3. **Today's noise target makes the kept states worse.** At 300 m and ε = 1e-12, today's march stops at 0.45 ε. The observed stop reaches 0.01 ε from the same arithmetic.
4. **What still refuses in the box refuses at the certificate, by placement alone.** The same wall certifies near the origin and fails at 800–1000 m (4e-13) and 600–1000 m (2e-13).
 - Refusing took 64–122 s. One row ran its whole 20 000-step budget while reporting its trend as "Stalled".
 - Today the march refuses these in about 1 ms.
5. **Existing march-side tests under the observed stop:** 244 of 248 pass. The 4 that fail are the 4 that pin today's settling refusal. Three of them now certify. The fourth, a wall at 1e6 m (a thousand boxes out), ends on a cell-budget wall.
6. **"Split the edge into shorter edges" is false as told today.**
 - A 10 m end piece of the 12 km fixture keeps the whole's bound (9.1e-12).
 - In-box rims are told it at admitted ε: radius 335 m and 500 m at 4e-13, radius 900 m at 1e-12.
 - Their halves and 9 m arcs keep the bound to within about a fifth, and all still refuse.
 - Only pieces near the surface's stored origin certify.
7. **Limb 2 without its floor stop** (`round_floored`):
 - 64 probe rows had identical outcomes, bounds and stories. The stop fired on 5, all at least 6 km out, saving one round each.
 - 141 limb-2 tests pass both ways.
 - The family-scalar test passes both ways: 1.9–2.0 s with the stop, 2.1–2.3 s without.

### The six points, as one final state

**1. The march's accept test: no share, and no `Interval` reading in the march (likely).**
- A state is kept when its residual is within ε, the tolerance itself.
- `SSI_SETTLE_MAX`, `Readout`, both `*_NOISE_ULPS` counts and the refusal at mint go. `SettlingUnresolvable` has no producer left and goes too.
- The step test's "ε plus the settle" becomes ε plus the start state's own residual.
- This holds by the admission rule, not only by measurement. At the box edge floats are at most 0.58·ε_min apart, so a point on the locus has a float neighbour within about 0.3 ε (measured 0.28). "The floats cannot name a state within ε" is therefore never true in an admitted run.
- What remains is the rounding of the `f64` evaluation. `[simple.conditioned]` says the `f64` lane does not account for that and the `Interval` lane does. Here the `Interval` lane is the certificate.
- I moved to deleting the share because it is inert (measurement 2).
- I did not move to a reading over the state's float cell on every short stop. Every state that stopped short went on to certify, so on the pass path that reading could only keep a branch or lose a certifying one. Its refusal arm was never reached.
- If a refused state ever appears in an admitted run, the cell is the right construct. My point reading is not: it misses pure quantisation.

**2. `CarrierNet::rounding` and `NetSize.rounding`: delete (likely).**
- The other report is right that it was never against the principle: it is part of an enclosure's width.
- Once the stop is observed, nothing reads it.

**3. Limb 2's kernel-limit story: from the stop that ended the rounds (likely).**
- The stop (stall or work wall) travels on the result, and the story claims no cause.
- The bound, the extent and the uncleared spans stay in the payload.
- My point reading is withdrawn. It would have claimed a cause, and no lever the user holds follows from one.
- No new per-span floor of two failed halvings. The loop's existing stall and work stops end the rounds with the same outcomes (measurement 7).
- `round_floored`, `ROUND_FLOOR_FACTOR` and both `KERNEL_LIMIT_*` factors go.

**4. "Shorter edges": gone.** Sure that today's text is false; likely that it should go outright and not be kept behind a condition.

**5. Re-posing: part of the answer, as its own unit, aimed at the certificate and not the march (likely).**
- Re-posing the march's residual buys nothing I could measure. The march already settles everywhere in the box.
- What fails by placement is the certificate (measurement 4) and limb 2's net (measurement 6). Both are the same defect: a reading taken far from its frame's origin.
- Final state: those readings are framed about a pivot that follows the piece being read. In-box placement then stops mattering, and no story is needed.
- Until then, only the certificate can truthfully say "this reading's enclosure is wider than the band here", from its own enclosure.
- I did not trace which certificate reading rounds at world scale (unsure).
- I did not check one report's claim that the shift is exact. Nothing here needs it.

**6. The sentences: two, close to one of the other reports' wording.** This is an addition for you to accept or decline, not my reading of your principle.

> "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates, and its refusal names the stop that ended it. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of spacings is an estimate of rounding, which no site holds."

- The second sentence should be said. `SweepFloor` is the one scale refusal that is right by construction: a pair at 1e7 m at ε = 1e-9 refuses there in every mode I ran. Without the sentence it reads as a violation.
- My third sentence, on enclosure builders, is dropped. The README already lists that kind of site.

### What this final state costs

- **Later, quieter refusals near ε_min.** A body far from the origin with ε within a few times ε_min refuses at the certificate, after real work and without naming placement. Today it refuses at once with a lever that is true there.
- Point 5 is the cure.
- A stall stop in the certificate's refinement would cut the wait. It ran its whole budget while reporting "Stalled".
- **Bodies past the box lose the march's scale story.** They certify, or refuse at the exact spacing door, or hit a budget wall. Their right story is "past the box", and I found no door at the SSI entrances that asks it (I searched for the box's names only).

### What moved me, and whether my first argument is answered

- **Moved me:**
- "Newton did not reach its target" means two things, rounding or no locus. The observed stop removes that at the root, because missing the target is no longer a failure.
- The cell is the right construct, not the point.
- The story should be the stop that fired.
- The net's number is an enclosure part.
- **Did not move me:** keeping `SSI_SETTLE_MAX`; an `Interval` reading in the march on any path; keeping the net's number; a new per-span floor; re-posing the march's residual.
- **My first argument is answered.** The other reports answer it for limb 2. For the march, the cell and the measurement answer it together.

**Confidence.** The measurements: sure, on the fixtures named. Points 1, 2, 3 and 5: likely. Point 4: sure that it is false. Unsure whether some body outside my ladders has a Newton refusal caused by the floats in an admitted run.

## For the orchestrator

- **Your reading of my first report is right** on all six points.
- **Clean-up is done.** The scratch worktree, target directory, logs and scripts are removed, nothing is running, the build slots are free, and `/home/user/cad` is untouched (the worktree registration is removed).
- **How the measurements were made:**
- A detached worktree of `origin/main` at `79d8fdee8b`, debug build, through `with-build-slot.sh`.
- Probes, selected by environment variable: one disabled `round_floored`; one replaced the march's mint and Newton loop with the observed stop at a chosen accept share.
- Two scratch tests ran the ladders, using the existing fixtures `far_plane_wall`, `far_cylinder_sphere` and the 12 km skew ruling, plus rim circles on a cylinder about the origin.
- **Limits of the measurements:**
- The observed-stop probe kept "ε plus the predicted settle, capped at the share" in the step test, not the state's own residual.
- The cell reading was not implemented. What I say about it is reasoned from the kept residuals.
- There is no baseline run at 2e-13, and no baseline timing of the march-side suite.
- The whole integration binary was not run in any mode: debug did 213 of 1285 tests in 5 minutes. I ran these instead:
  - 248 march-side tests under the observed stop: `m5_pr7_ssi`, `intersect_table`, `m5_pr9_tangent`, `spline_pair_*`, `onpair_plane_nurbs`, `torus_doors_ssi`, `ssi_limb3_one_arc`, `nurbs_nurbs_section`, `section_reads_at_the_reach`.
  - 141 limb-2 tests with and without the floor: `closed_form_limb2`, `analytic_rung3_certificate`, five `pcurve_*` modules, `m7_8_plane_nurbs_edge`, `offset_fit`, `offset_mint`, `plane_cone_arc`.
  - editor-core's `m10_4_stackup_interval::a_foreign_verdict_or_box_refuses_typed`, twice each way.
- Another lane's battery ran alongside the limb-2 timings, so those times are loose.
- **The four tests that change under point 1** (all in `crates/geom-brep/tests/m5_pr7_ssi.rs`):
- `a_domain_no_operand_bounds_refuses_naming_the_domain`: now certifies.
- `a_far_quadric_pair_past_what_its_coordinates_resolve_refuses_by_scale`: certifies at 2.2e6 m.
- `a_far_plane_wall_pair_certifies_or_refuses_by_scale`: certifies at 520 m.
- `a_wall_too_large_for_its_coordinates_refuses_by_its_scale`: `CellBudget { budget: 200000 }` at 1e6 m.
- **Findings to file** (I am read-only; `geom-brep` program):
1. `recourse::kernel_limit_end` tells "split the edge into shorter edges" for in-box rims at admitted ε, and following it does not help.
   - Radius 335 m at 4e-13: whole bound 1.39e-12, 9 m arc 1.17e-12.
   - Radius 900 m at 1e-12: whole bound 3.49e-12, 9 m arc 2.85e-12.
   - `closed_form_limb2.rs::a_twelve_kilometre_edge_refuses_as_the_kernel_limit_at_its_extent` pins the same story on a fixture where a 10 m end piece keeps the whole's 9.1e-12.
2. Limb 2's net is framed at the operand's stored origin (`Limb2Net::of`, `projected::chart_frame`), so its bound follows distance from that origin and not the span. The open row `work/shell/the-closed-form-net-builder-rounds-at-a-km-radius-not-at-the-span.md` is its home; these in-box numbers belong on it.
3. The SSI refinement runs its whole step budget while its own trend reads "Stalled". Plane × spline wall at 800 m, ε = 4e-13: `RefinementExhausted { stop: StepBudget { budget: 20000, trend: Stalled }, samples: 18476, refusal: CertificateEscalated { limb: HullValueChart .. } }`, 122 s debug. This is a third loop of the kind this question is about.
4. The same wall, admitted and in the box, certifies at 0–300 m and refuses at 600–1000 m at ε = 2e-13 with `TubeNotOneArc { rungs: 20, cause: Undecided(..) }` after 64–83 s. At 4e-13 it refuses at 800–1000 m with `FootPointInconclusive` or the refusal above. The certificate's readings are placement-dependent inside the box.
5. No session-box predicate was found at the raw `ssi::*_ssi` doors. I searched for the box's names in `geom-brep` and did not trace callers.
6. Today's noise target leaves kept states at up to 0.45 ε where the same arithmetic reaches 0.01 ε (wall, 300 m, 1e-12). This is evidence for the deletion, not a separate defect.
- **Feasibility, kept apart from the recommendation:**
- The march change is local to `ssi/march.rs` and its `settling()` readers (`boundary.rs`, `pair.rs`).
- `subdivide_until` has to return which stop fired; today it discards it.
- Re-posing the certificate's readings is the large piece and is unscoped here.
- **Where the three reports still differ, as far as I can tell:**
- Whether any `Interval` reading sits in the march (point 1). This is the one I would put to Ev as the fork.
- Whether limb 2 gets a new per-span floor (point 3).
- The wording of the sentences (point 6).
- Measurements 2 and 7 bear on the first two.
