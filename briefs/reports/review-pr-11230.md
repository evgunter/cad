REVIEW OF PR 11230

Frozen head `e17e1423f0c`, merge base `ffac6a6fd9`. ε 1e-9 unless said. Branch `scalar/review-a-loop-of-arcs`: commit `dc45117d71` holds rows to keep, `ec1c4e7553` holds probes not to keep.

**Verdict: APPROVE-WITH-FIXES.** Finding 1 has to be fixed: a row of the PR is red. I found no body that main refuses and this head passes.

# Findings

**1. MAJOR (a red row; the code is right). DEMONSTRATED. sure.** `a_torus_is_claimed_once::a_cut_donut_whose_torus_faces_are_turned_is_refused` fails at the head.
- It is one of the three slow rows that the PR body says were left out, so the fast set does not show it. The diff edits its file, so by `nextest.toml`'s header the per-PR gate selects it.
- For "less x > 1.6", the list `ringed` still expects `CurvedSenseInverted`. The head gives the count, then `PinchCornerCrossed` ×4 and `CycleOffFaceSide` ×3.
- The comment above it ("The last leaves one torus face between loops of arcs") describes the old reading.
- The body is still refused, so only the expectation is stale. The other two slow rows pass (`drilled` 204 s, `lone` 85 s).
- Run: `cargo nextest run -p sweep --cargo-profile dev --profile ci --ignore-default-filter -E 'test(a_cut_donut)'`.

**2. MINOR. DEMONSTRATED. sure.** The closed form tells a face of no area where its doc says it refuses.
- `torus_face`'s doc (`props/curved.rs`): "a face or a rest too thin to have one refuses". `TorusChart::is_the_rest` meters only what the loops bound, never what is left.
- A loop round the whole torus (seams used twice), with the bit against it, answers `Ok { flux: 0.0, area: 0.0 }`.
- Tier 3 refuses the STEP rows of this shape by `PinchCornerCrossed`, so it shows at the measure's own door only.
- Red row: `review_torus_by_the_bit::a_rest_too_thin_to_be_a_face`. It stops at its first case, gap 0; its gaps of 1e-12 and 1e-10 were not reached.

**3. MINOR. DEMONSTRATED. sure.** A wrong `same_sense` in a STEP file is explained worse than on main.
- Scene: a whole-turn round, fillet, groove or bead written with its seam, the torus face's sense flipped.
- Main: "a curved face is inside-out: its stored orientation disagrees with its boundary".
- Head: "a face's boundary passes one point twice and crosses itself there, so a corner of the face holds another of its edges".
- The boundary is fine and the bit is wrong, and nothing points the user to the bit. The new name's good words never reach bands, which are what a whole turn makes.

**4. MINOR. DEMONSTRATED. sure.** `torus_face` now refuses a patch that main passes.
- Scene: the fillet of a post on a plate, radius 36 ε, turned 12 ε rad.
- Main passes tiers 3 and 3′ at 3.6e-8. Head: `VolumeUncomputable`, `Escalated`, mean width 9.899e-9 in the band (1e-9, 1e-8).
- Main took `abs()` and decided nothing. No everyday body does this: at 1.5 rad and on a whole turn, radii of 36 ε to 100 ε pass on both trees, and 40 ε at 12 ε rad passes too. A thinner quarter round is refused by the profile's gate.
- The body's "refuses nothing **by the new name** that main accepts" stands. The brief's "refuses nothing that main accepts" does not, at this scale. It wants a line in the text.

**5. NOTE, and not this PR's: a silent wrong volume on main and head alike. DEMONSTRATED. sure.** A STEP torus band of two rims and **no seam**, `same_sense` flipped, imports and passes tiers 3 and 3′:

| profile, whole turn | right | flipped |
|---|---|---|
| round | 3.0901 | 2.4584 |
| fillet | 18.9059 | 19.8534 |
| fillet and round | 18.8544 | 18.2227 |
| groove | 3.0751 | 10.9746 |
| deep groove | 2.7803 | 3.5699 |
| bead | 3.3671 | 2.4611 |

- The bored groove is refused (an unrecorded contact). Values are identical on both trees.
- `band_seam` (`step-import/src/normalize.rs`) takes the bit to choose the band and mints the seam on that side, so no corner is wrong. Its doc says that tier 3 "and the oracle volume row catch" such a file. Tier 3 does not.
- I did not check each for a self-crossing. The groove's may well be sound, as on part of a turn; by the author's table the round's crosses its body.
- Two texts in this diff's reach are therefore incomplete. The gate's row and the parked row say "on a whole turn all nine are refused", which holds only for a face with its seam. `check-6-passes-…-does-not-read.md` says "no STEP file that was tried does". It wants a tracker row, and a line on EMBEDGATE's.
- Run: `seamless_bands` in `step-import`'s `zz_review` target, on the probe commit.

**6. MINOR. BY-INSPECTION. sure.** Text that this change made false:
- `topo/src/validate.rs:10087`, check 6: "(the arcs read below for one all the same are a defect)". They are not read any more.
- `step-import/src/normalize.rs:73-76`: the whole torus "is read by that gate on the body: its chart Green form reads the winding off the loop's cyclic order". Check 9's corner arm refuses it now, as the PR's own `probe_review.rs` says.
- `docs/predicate-dimension-audit.md:516` cites `torus_material_sign`, which is gone.

**7. NOTE. BY-INSPECTION. likely.** `TorusFaceOutsideItsLoops` can say the opposite of what is so. Where a loop uses both seams and holds a disc's rim, the loops bound the torus less the disc. With the bit turned the face *is* the disc, all cycles wind nothing, and the message says "everything on its torus outside its boundary, and not the patch inside it". With the bit right, the same torus less a disc passes, though README and variant doc say that such a face is refused. No kernel door is known to build one.

# Claims

1. **Closed form by the bit: held.** `review_torus_by_the_bit`: my own 80×80-node Gauss quadrature of `(x − about)·n`, a tilted frame, the torus at the origin and 300 m off, three reference points up to about 300 m away, both ways round, both bits, started at each edge. Agreement is to 1e-12 of the scale. Faces: patches, slivers, patches across either seam and over half the torus, bands of both kinds and their rests, holed bands, a loop winding both channels with one hole and with two, the rest round two patches. I held it against my sums, and not against the lane's quadrature.
2. **Images a turn away: held.** Four patterns of shifts on a patch, both bands and a holed band; and four notched donuts at tier 3 and in volume.
3. **Holes: held.** With the bit turned, every holed face gives `RingWoundWithFace`, none a number. A hole that leaves 0.01 round it in a band still measures. **Mutant**: the holes read against `total.area` as main did turns the PR's own `the_rest_round_two_loops_is_the_torus_less_both` red, so it is pinned.
4. **The refusal by name.**
   - *Topology: held.* 12 hand-made notches (across both seams, `u` over 5.8 rad, below the equator, images shifted): the notched donut and the plug with its bit wrong get that one finding each, the plug with its bit right passes, volumes to 1e-9. Row `a_notch_on_a_torus_at_any_pose`. **Mutant**: the winding condition taken out turns the groove row and the whole-turn band row red.
   - *Refuses nothing that main accepts: held but for finding 4.* 86 sound bodies give the same volume and verdict on both trees.
   - *Nothing gets past it: held as far as I could reach.* Every subset of torus bits on those 86 bodies: 10 profiles at 0.52, 1.5, 3.3, 6.1 rad and whole; donuts, rounds, fillets, grooves, beads less wedges, with holes in a band, over a rim, across a seam, through the tube; tubes in two and four faces. **228 wrong-bit bodies: main refuses 228, the head refuses 228**, at ε 1e-6, 1e-9 and 1.37e-12 alike on the head. The reverted bodies were tried too, and none passes. By reading: a face that the closed form reads either has only contractible cycles, and is named, or keeps a seam, whose end the loop passes twice, so check 9's corner sees the turned bit.
   - *Its words*: good for a part-turn fillet; see 3 and 7.
5. **Who sets the bit: settled for `step-import` only.** Part-turn faces are refused before a body, in the same words on both trees. Seamed bands are refused by the gate (finding 3). Seamless bands pass on both (finding 5). `heal`, `blend`, `revolve`, `mirror`, offsets, `Revert`: not gone through.
6. **Readers: held for what I ran**, with `outside_its_loops` made to answer false, on three notched donuts:
   - `point_in_solid`: 2541 points against the set itself, 0 wrong, 0 unread.
   - Less a ball inside, in the notch's air, or clear of it: right, on all three. Across the wall: a volume on one, typed refusals on the other two (`Sphere(CutIn)` in band, and `ResultInvalid` with a `VolumeUncomputable` escalation). I did not ask whether a whole donut does the same.
   - **STEP out and in, not run by the author**: it writes, and the import refuses it by name (no bound of the torus face is an outer one). Nothing wrong is answered, but the parked row should say so, since that donut will finish once the refusal goes.
   - Boxes and cover (`is_bounded_side`) read the bit, by reading. Part distance: not run.
7. **Thin faces**: finding 4. **Thin rests**: finding 2.
8. **The count: held.** 12 random plane cuts, of which the Boolean refused 3. The other 9 pass, and are refused with one torus face turned or both, with the same words on both trees. In 6 of them the count alone sees both turned.
9. **Spindle: not settled.** I read only that `Tube::Sheet` keeps `total.area` and the sheet's sign reader. I tried no sheet patch clear of its apexes.
10. **Text**: findings 3 and 7. `NegativeVolume` ("encloses negative volume, so it is inside-out") does not lead a user to one face's bit; it is the general text and not this PR's.
11. **Refused census: no body found.** None of the sound bodies above is refused by it. Whether a dropped refusal is ever the one needed: not settled.

**The two known cases**: the STEP part-turn fillet with `same_sense` flipped is answered the same by main. The face with a plane's section: I did not build that fillet. The path is the same by reading: its closed form refuses on both trees, and main's check 6 returned nothing for a torus there too.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7.

- **S1, matters most (Q5, Q4; sure).** Check 9's corner arm is now all that refuses a turned band, and `pinch_corner_errors`' doc does not say so. It still tells its story as "a face check 6 has refused is not read". Whoever relaxes that arm for a kiss would open the band case. The rows would go red, but the reason is written in no code comment I found.
- **S2 (Q1; sure).** The torus's whole area and flux have two homes: `whole_torus` (`curved.rs`) and `torus_whole` (`quad/rotational.rs`), names swapped, neither citing the other. One is generic and one at `Interval`, which may be the reason, but nobody says it. The PR did fold `whole_surface`'s copy in.
- **S3 (Q1; likely).** "Is this face the rest?" is decided by area in `is_the_rest`, `cover::is_bounded_side` and the quadrature's count of tori. Three readers, one question, no cross-reference.
- **S4 (Q7; likely).** `Tube::Ring(sense)` works, but it puts a face's bit in an enum that said which *surface* is read, and `Tube::Sheet` carries something else (an apex side). `torus_chart` needs it only for the holes' sign. A chart that did not know the bit, with the holes checked by the caller, would keep "the chart" and "the face" apart.
- **S5 (Q7; likely).** `outside_its_loops` turns every `Err` into `false` through `matches!(…, Ok(true))`. Its doc says so, and I believe that every such face is refused elsewhere, but the claim "elsewhere" is not written down.
- **S6 (Q7; unsure).** Check 6 computes `torus_chart` for the finding, then check 7 computes it again to measure.
- **S7 (Q3; likely).** `a_whole_turns_torus_face_with_its_bit_turned_is_a_band_still` asserts that a name is absent. It would hold for any other refusal, so it does not pin `PinchCornerCrossed`, on which S1 rests.
- **S8 (Q2; unsure).** `census_finding`'s doc is about as long as the function and half of it is on what the function no longer does.

## Executed

- The PR's file `a_torus_is_claimed_once.rs`, all rows, slow ones too: one red (finding 1). At 1e-6 and 1.37e-12: its rows but the three slow ones and `small_window`, green.
- Corpus, thin faces, random cuts and STEP flips on head and base, each in a small test target of its own; notches and closed-form sums on the head.
- Three edits to the sources, all taken out again: the holes' sign, the winding condition, the refusal switched off.
- `geom-brep`'s `all` with my rows registered: the expected one red, the aggregation guard green. In `sweep` I registered my row in `all.rs` but built it only in the small target; `sweep`'s `all` was not built.
- The probe commit sets the notch row's helper `pub`; take the row from `dc45117d71`.

**Not executed**: the fast sets, hosted CI, clippy, the gates; part distance, offsets, `split` and the mesher; the verbs of claim 5; spindle sheets.

## Deviations

- Disclosed: the notched donut, the row's own subject, is still refused, now by name. Better than passing two crossing bodies, and it has its parked row. Fine.
- Disclosed: a section-edged face with a wrong bit passes. On EMBEDGATE's row. Fine.
- Disclosed: rows not run. One of them is red (finding 1).
- Not disclosed: findings 3, 4 and 5.
