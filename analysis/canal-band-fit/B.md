# Review of PR 10442 at 7a58bc61c26 (merge base 1efd3f66b6a)

## Verdict: NOT-MERGEABLE-AS-IS

- **MAJOR 1:** the certificate accepts fits that are not the band.
- **MAJOR 2:** the chamfer fit refuses ordinary chamfers with a false message.
- Both have small repairs, and I tried both. The rest of the argument held under a line-by-line reading and under the attacks below.

"DEMONSTRATED" means that I ran it in my own clone at the frozen head. Probes: `/home/user/scratch-this lane/this lane-probes.patch`. It also holds my env-gated planted faults and the two trial repairs (`SIGN`, `FIX`).

## Findings, ranked

### MAJOR 1. A fit that turns back on itself certifies. DEMONSTRATED (sure)

**Where.** `blend_fit/certificate.rs:688-694` (`goes_once`), with `rows_of` at `:232`.

**The false step.** The code tests that each cell's `c'·T` keeps clear of zero, and allows either sign per cell. The comment says "Neighbours share the value at their knot, so where no cell reaches zero they all have one sign". The module docs say "`c'·T` being continuous". That is false at a triple knot. `rows_of` admits interior multiplicity up to the degree, and there `c` is only C⁰ and `c'` can jump sign.

**What gets through.** I built three fits of true sections with triple knots, for each of the four witnesses. All 12 certify through the public `certify_offset_over` route at ε = 1e-6 (the zigzag was read only through `certify_blend`):

| Fit | Bound | Band left uncovered |
|---|---|---|
| Closed fit, out half way round and back | 8e-9 to 5e-8 m | a band point is 4.4 to 9.2 **mm** from the fit |
| Open fit, 0→2→1 rad | 1e-9 to 8e-9 m | covers its last radian twice |
| Open zigzag, 0→2→1→3 rad | 1e-9 to 9e-9 m | covers 1 to 2 rad three times |

- The closed one is the worst case that the brief names. It carries a certificate for a whole closed band and covers half of it.
- It contradicts "exactly once for a closed fit" in the module docs, and "the fit goes once along the band" in README O3.
- `fit_blend_spec` makes no triple knot, so today's fits are not affected. The claim is that the certificate trusts neither the fit nor how it was made.

**Trial repair.** Requiring one common sign over all cells refuses all 12 folds, still certifies the four smooth controls that have a triple knot, and keeps the 11 existing rows green. The rows do not cover this: the turning-back row uses a smooth fit.

### MAJOR 2. Sound chamfers refuse `SpineUnfound`, with a message that is false. DEMONSTRATED (sure)

**Where.** `blend_fit/spine.rs:150-163` (`spine_of_feet`, second solve).

**What refuses.** Two crossing cylinders of 10 mm and 3 mm, chamfered, ε = 1e-6. Of 96 poses (8 angles, 6 setbacks, two side choices), 27 refuse:

| Pose | Refuses from a setback of |
|---|---|
| Hole at **90°** | 1.5 mm (half the hole's radius) |
| Outer corner at 75° | 1.2 mm |
| Outer corner at 60° | 1.2 mm (0.9 mm at ε = 1e-9) |
| Outer corner at 45° | 0.9 mm |
| Outer corner at 35° | 0.6 mm |

- A random draw of 80 bands at 52° to 90° also lost one chamfer: 10.6 and 7.3 mm, setback 1.6 mm.
- The refusal depends on ε. The 90° outer corner at 1.5 mm certifies at 1e-6 and refuses at 1e-9 and 1e-12.
- Most of these bands are sound. The 90° ones run at 0.84 to 0.85 of the edge's own speed at their slowest, so they do not fold.

**Where it fails.** It is the numeric solve, and not the certificate. The step takes the third equation, `(middle − x)·t(x) = 0`, as having gradient `−t`, and leaves out `t`'s own derivative. With the whole derivative put in, all 96 poses fit and certify. So do the 1e-9 and 1e-12 ones that I tried.

**The message.** The user of the *fit* door reads "a stored blend surface rests on no spine of its supports. Recourse: make the blend again at this tolerance". Nothing is stored, the spine exists, and making it again refuses again. At rest the same variant is classed `Aborts` with "its stored blend is not well-formed" (`validate.rs`, `classify_blend_fit`).

The PR does not report this limit. The next unit would meet it at once.

### MINOR 3. Three user-facing readers call a blend a fitted offset. BY INSPECTION (sure)

- `topo/src/validate.rs:5464`, `ApproxCertification`: "a face's fitted **offset** surface no longer certifies … : the fitted blend does not stay within…". One sentence says both.
- `topo/src/validate.rs:5470`, `ApproxLaneUnsupported`: "a face carries a fitted offset surface".
- `geom-brep/src/offset.rs:316`, `ApproxNesting`: "the surface is already a fitted offset, and offsetting one again is not built".

No reader takes a distance, normal bound or curvature from a blend as if it were an offset's. `SurfaceSlot::offset`, the memo key, `same_values`, the transform, the mirror sides and copy-out all answer truly.

### MINOR 4. The PR's account of what the tests hold is incomplete. DEMONSTRATED (sure)

The body says "Each term of the certificate was removed in turn" and "Two removals fail nothing". I removed ten more pieces of the argument, one at a time, at the default ε of 1e-9. Only the chamfer's side test (`toward`) turned a row red. **Eight more removals leave all 11 rows green:**

- the turn of the arc between `c` and `s`;
- the normal's slack in the ball's feet;
- the swing of the edge's tangent (chamfer);
- `η` in the chamfer's length miss;
- the slip `η|T'|` in the one-way test;
- the whole "tangent keeps to one side" test;
- the contraction's `q ≤ ½`;
- the turned normals in the branch test's `σ`.

My reading is that each belongs in the argument, and most are tiny on real fits. The body should list them beside the other two.

### MINOR 5. Both unheld terms are needed, and each has a bad fit that a test could use. DEMONSTRATED (sure)

- **Cover.** Two planes whose normals are 0.02 rad apart, r = 1 mm, ε = 1e-6, the middle control point pushed past the far foot. Without the term, a fit **16 ε** off the band certifies with bound 0.83 ε. With it, the fit refuses `Cover`. This is a shallow arc, as the body guessed, and it makes a cheap test.
- **Tilt.** A 10 µm post on a floor under a 100 mm ball, ε = 1e-7, the arc's middle pushed 109 µm along the spine. Without the term it certifies with bound 0.988 ε, and it is **1.049 ε** off. So the body's reason ("a tilted fit is still on the band") fails to second order beside a tightly curved foot. The window is narrow: on posts of 0.1 mm and up I found nothing that slips through.

### MINOR 6. The fit door speaks about stored surfaces. DEMONSTRATED (sure)

`fit_to` returns `Unproved`, `NotABand` and `SpineUnfound`, whose text and recourse are about a stored band. Examples:

- An open stretch whose ends are 0.07 µm apart at ε = 1e-6 refuses `Turn`, with "make the blend again at this tolerance".
- A witness 0.05 rad beyond the stretch, on the same branch, refuses `Branch`: "not proved otherwise than that it is another branch". The type is right and the advice is useless. The real need, stated only in the docs, is a witness on the stretch.

### NOTES

- **7.** `cell` answers `Cover` for any `NaN` error (`certificate.rs:560`). So a section far off its circle, such as one with its middle weight doubled, is refused as "does not run from one support to the other". DEMONSTRATED, sure.
- **8.** `StretchEnd::At(start)` on a closed spine marches the whole loop as an *open* fit. The chamfer then certifies and the ball refuses `Turn`. Such a fit is not made periodic, so its join may crease. The two forms disagree. DEMONSTRATED (the crease was not measured), sure.
- **9.** `fit_to` refuses `Unproved` as soon as the bound is met, and does not try a finer round. The only case I found is the one in 6. Likely harmless.
- **10.** The PR conflicts with main in `.config/nextest.toml` and `scripts/gates/knots-f64-interim.counts`.

## What became of each claim

1. **The argument.**
   - It fails at one step, MAJOR 1.
   - The rest follows from what is computed: the contraction, the level's reading, the ball's section and ends, `c` to `s`, the chamfer's three equations with Gershgorin, one foot on each side, and the branch.
   - Neighbouring cells join, since the smaller ball's fixed point is the larger one's.
   - Units are right. No sample or bare float decides a certificate.
2. **Bad fits.**
   - Folds pass. Nothing else did.
   - 240 single-control and weight defects from 0.2 to 30 ε: 101 certify, and all 101 are inside their bound by the author's oracle (largest distance over bound 0.984).
   - NaN, infinity and 1e300 in the net, middle weights scaled by 1e-300 to 1e12, and a radius off by 1.5 ε or 1 % all refuse.
   - Feet slipped together were not tried as a separate case.
   - A fit of part of the stretch certifies by design: the certificate says nothing about the stretch, and only `fit_blend_spec` ties the two.
3. **The two terms.** Both are needed (MINOR 5).
4. **Once round and the branch.**
   - Radii equal to 1e-6 relative certify, with 155 and 230 sections.
   - Open stretches down to a 0.7 µm gap at 1e-6, and 0.07 µm at 1e-9, certify.
   - An end point on the other loop refuses `SpineLost`, typed.
   - A witness off the stretch refuses `Branch`.
5. **Good fits.**
   - Balls certified at every size (big radius 10 µm to 10 m), side choice, support order and angle (90° to 2°) that I tried, and for r down to 0.1 µm.
   - Plane pairs certified with normals 3.1 to 1e-4 rad apart.
   - Chamfers fail as in MAJOR 2.
   - I did not sweep spheres. The author's rows cover one.
6. **The margin.**
   - 95 random mints at 1e-6 and 1e-9: median 0.55 and 0.64 ε, largest 0.994 ε.
   - 570 moved or mirrored images: **none refused**. The bound grew by at most 4e-9 relative at 1e-6, and 4e-6 at 1e-9.
   - 16 turned images at 1e-12, shifted up to 1 m, all certify.
   - So a refusal needs a mint within a few millionths of ε. That is rounding, which `[simple.conditioned]` accepts, and no defect.
7. **The readers.** True but for the wording in MINOR 3.
8. **The periodic fit.**
   - 400 random loops interpolated at the merge base and at the head give the same hash over 144,000 values and derivatives, so the split changed no bit there.
   - By inspection the seam is stored as one row. The author's row checks the seam's bits and its derivatives.
9. **Costs.**
   - 0.1 s at 1e-6, 0.3 to 1.2 s at 1e-9, 2 to 6 s at 1e-12, 2 to 9 s at 1e-13 for the fit, unoptimised. The certificate is about half of that again.
   - Sections: about 35, 130 to 257, 861 to 1027, and up to 2051 at 1e-13. This agrees with the body.
   - The oracle shares no code with the fit, and is sound for crossed cylinders.
   - The nine slow rows earn their place. All 11 rows together take about 20 s on this machine.

## Deviations from the spec

- The row asks for "both witnesses, fillet and chamfer, at every ε", and that is met.
- The row also says what must not certify. The folds of MAJOR 1 are outside its list, and inside the README's claim.
- The reach of the chamfer (MAJOR 2) is not reported.
- Cone, torus and spline supports, and scalars other than `f64`, are reported and filed.

## Style

Questions exercised: Q1 to Q8.

- **Idiom and structure: 4/5.** `support.rs` is a real single place for kinds, and `contraction` is shared by three limbs.
- **Test quality: 3/5.** The bad fits are well chosen and assert the size of the defect first. But eight more pieces of the argument are unheld, and no row has a repeated knot.
- **Doc and comment honesty: 3/5.** The derivation is clear and nearly all true. The one false sentence is the one that hides MAJOR 1.

Findings, the first two mattering most:

- **An invariant in a comment that nothing enforces** (Q2, sure). `certificate.rs:688`. The premise (C¹) belongs in `rows_of` or in the test. It is the only place I found where the argument leans on smoothness.
- **Names that still say Offset and now serve both** (Q5, sure). `certify_offset_over`, `OffsetFitLane`, `HeldOffsetCertificate`, `HeldOffset`, `SurfaceSlot::offset`, `OffsetFitError::Blend`, `OffsetClassification`, `ValidationError`'s texts. `slot.offset()` returning a blend is the one most likely to mislead. The PR neither renames them nor files a row. MINOR 3 is this class reaching the user.
- **Two solves for one point** (Q1, likely). `in_plane` and the tail of `spine_of_feet` are the same Newton with a different third row, and only the second is wrong.
- **One error type for two doors** (Q7, likely). `BlendFitError` mixes the fit's refusals with a stored band's. MINOR 6 and the long "which no stored band raises" arm in `validate.rs` both come from that.
- **`ball_section` takes nine arguments** under an `allow` (Q7, unsure). Half of them are the fit read again.
- **`let … else { panic!("an offset describes this surface") }`** is written out about ten times in tests (Q1, sure). An accessor like `FitCertificate::offset` would serve.
- **Size** (Q8, unsure). About 1,840 lines of new module code, 770 of rows, the rest readers. I would not call it over-built. The 120-line derivation is long, and it is what made this review possible.

## What using it showed about scope

- The door is pleasant to use: supports, sides, a length, a start and an end.
- A caller has to know that the witness must stand on the stretch. The obvious witness, the start point, always works, so the fit could take it from there.
- Folded chamfers do fit and certify once MAJOR 2 is repaired (for example 15° with a setback of 0.4 of the hole's radius). The docs say so, but it makes the validity unit a hard prerequisite.

## Not checked

- `topo` and `sweep` tests, clippy, `cargo doc`, the demos and the gate scripts. I ran none of them.
- A blend slot inside a finished body, and the validator's texts in a running program.
- Scalars other than `f64`.
- The body's eleven removals that do fail a test. I re-ran only the side test.

## Gate runs looked up

- **No gate has run on this head.** The PR is a draft. At 7a58bc61c26 the only hosted check is `merge ref`, which **failed** (run 51529489600). A local `git merge-tree` against main shows the two conflicts in note 10.
- At 5948a1cbed1, 27b7d71c122 and 4909e6c3084 only `merge ref` ran, and it passed.
- The body's local runs are the author's. I confirmed only that the 11 blend rows pass at the head at ε = 1e-9.
- The body itself lists as not run: `sweep`'s tests, which this diff edits, the rest of the workspace, and `cargo doc`. Those need the gate before a merge.

## Isolation

While I waited for the build slot, the process list showed another lane running `geom-brep` tests filtered on `rev_`. I saw that command line and nothing else of it. I pushed nothing and posted nothing.
