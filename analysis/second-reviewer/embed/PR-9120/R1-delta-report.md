
## # Delta review: PR 9120

# Delta review: PR 9120 @ `25e019de00` (since `3b6b60477e`; main `3373a6ba31` merged)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. No verdict moved in anything I ran. The fixes are one filing sentence that is false, two row docs that name a red condition a built mutant does not produce, and a `ray:mid` leg that can be built.

Probe branch `embed/widths-as-signs-review-ad2f82` @ `99e6d31ff5`. Hosted on the head SHA: `gate ok`, `test (kernel)`, `lint`, `slow set` success.

## By claim

**1. TAKEN items — done, with two exceptions (MINOR, test gap, DEMONSTRATED).**
- (a)/(b) kind table: each site fits where it is filed. The cap's base lean is read at the site by `positive(base, SELF_INTERSECTION_CORNER)` (band), the strip end and `ray_inside` by `leans_in` (sign); each closure's comment names its kind. The table adds a third label, "sign that is not a side" (column advance, `monotone`, `graph_slope`), where your brief's test was side-or-clear and (c) said stop. `[topology.tiers]` itself says only "a sign", so I read these as fitting; yours to rule. **NOTE.**
- (d) is not met at two legs:
  - `a_cap_lean_inside_the_band_is_not_read`: doc says "Red … if a decided sign is read as positive whatever it is (`−50Kε`)". Green under `cap:abs` (any decided band sign read positive). Over the reach the lean runs from positive at the corner to `−50Kε`, so it is never decided negative. `cap:abs` reds three other rows (`a_cell_past_a_far_edge_facing_away_is_not_vacuous`, `a_presented_end_holds_the_faces_part_at_random`, `lines_not_of_one_convex_piece…`). The row is red under `cap:flip` and under the cap read by sign.
  - `an_end_narrower_than_the_band_is_not_read`: doc says "or a lean holding zero read as a side (the straight one)". `stripend:zero` reds no row, which the body's own table also shows (8-zero = 0). The row is red under `stripend:flip`, `abs` and the lever.
- Per-θ pins: `acute_in_band` (`Structural` at θ ≤ 1e-8, `Local` above) is used by all three rows; green at ε 1e-6.
- `monotone`: the two off-centre pole cells are in; `monotone:mid` reds the row; `abs` stays green. The doc's argument is sound: the enclosure over the cell holds the centre's value, which is positive definite, so it is never wholly negative.
- Narrow-face row: table, 4096-pair pins and three poses as described. "At the door's 65 536 it refuses the same way" is stated, not asserted.
- Item 7: the seven hand spellings now go through `enclosure_sign_as`; the 700-row set is green.

**2. No verdict moves — held on what I ran.**
- Fillet corner (`leaning_turn(-tan 3e-5°)`, both orders), head and main `3373a6ba31`: pair `2v1×9v1` `Embedded` with one receipt (candidates 3, discharged 13, splits 10); whole body refused at `2v1×12v1`, edge `20v1`, `Departure`; discharged 505 on main, 490 on head. Matches the body.
- Six sweep rows on head and main `3373a6ba31`: same three ok, same three red with the same messages (hourglass, two tipped cones, twisted loft).
- My narrow prisms on the new head, widths `2Kε`, `20Kε` and `Kε/2` (123 of 132 asks finished): every verdict equals the earlier main run. So the cap going back to the band refused nothing main certified there.
- **Tour not run.**
- Is `fd9ebc138a` enough? Main's later commits change `injective.rs` by one `#[expect]` reason and `clearance.rs` not at all (checked). They also change 24 files under `topo`, `geom-brep`, `geom-core`, `geom` and `sweep` (1130 insertions), which decide what reaches the door. The body's argument covers only the two files. My spot checks on `3373a6ba31` agree, and the hosted gate ran on the merge. I would accept it; the body should say the populations were not re-measured and why that is judged safe, rather than imply the two files are the whole question.

**3. Mutant table — reproduced for the cells I built** (ray, cap, strip end, `monotone`, `pvc`; 700 rows): ray flip 34, mid 0, zero 3, abs 0, lever 1; `monotone` flip 1, mid 1, abs 0; cap flip 12, abs 3, read-by-sign 2; strip end flip 8, mid 0, zero 0, abs 3, lever 1; `pvc` mid/zero/lever 0. I got cap zero 3 where the body says 4 (my `zero` takes an enclosure holding zero as positive; the definitions may differ). Not rebuilt: `leaving`, `leaves_curve`, column, `leaves_line`.

**`ray:mid` can be told by a row (test gap, DEMONSTRATED; no body affected).** `sector_of_reach(PZ, PX, [cos θ, sin θ, 0], (1, 2), 1e-2)` in a cell holding vertex 1:
- θ = `−3e-8` (a slit): head `Structural`, `ray:mid` `Local`, at ε 1e-9, 1e-6 and 1e-12.
- θ = `+3e-8` or `1e-7`: the same at ε 1e-9 and 1e-6 (at 1e-12 the corner is decided acute and both read `Pair`).
- Scan: 3 rims × 13 angles (1e-17 … 1e-7) × both signs × 4 headings × 2 cells × with/without the vertex near = 1248 legs per ε. `ray:mid` differs from the head on 200, 256 and 152 legs at ε 1e-9, 1e-6, 1e-12.
- Every difference is `Structural → Local`. None is `→ Pair`, so the mutant presents no spike the head refuses, and I found no body. The fixture is `Interval`; I did not build a second scalar's.
- Why the acute rows miss it: they are reached in band only at ε 1e-6 and at θ of 1e-7 or 1e-8 on a rim of 10.

**4. Census — held.** Green at 362/141 on a clean checkout of the head. Against main `3373a6ba31` the unit removes the same two lines (four reads) and adds no endpoint read in non-test code.

**5. Docs — held, one nit.** `PIECES`, `_COLUMN`, `_CORNER_DEPARTS`, `_MONOTONE`, `_CORNER` and `enclosure_sign_as` describe the head. Ledger rows for column, corner-departs and `monotone` give `sign`; the corner row states both kinds. The spike rows and the ray comment name `in_quadrant` and the 1.5e-8 cancellation. `_CORNER`'s doc still says `in_quadrant` decides "which of two presentations", where the corrected filing says refuse-or-cut. Two row docs are wrong as under claim 1.

**6. Filings.**
- **MINOR (claim, DEMONSTRATED):** `work/embed/a-narrow-face-a-few-bands-wide-…-refuses-turned.md` says "the reviewer's bodies, which were not committed". They are committed and pushed: `crates/topo/src/review_was_probe.rs` on my probe branch (`402dd44869`, named in my first report). The lane's "did not reproduce" used different shapes and a different pose (0.7 rad about (1,2,3), no translation). On this head my bodies still read: sliver `1e-2 × 2Kε` and spike `w = 2Kε` `Embedded` as built, `Refused(Budget)` turned 0.3 rad in plane and moved to (37.1, −12.3), and mirrored-turned.
- Twisted loft: **red on main `3373a6ba31`**, confirmed. Fourth seam 95 discharged / 94 splits against 92 / 91, as filed. `cost: E` with "not traced" and two possible outcomes is under-priced by `work/README.md`'s `E`.
- Hourglass: red on main `3373a6ba31` with the filed message. Fine.
- `in_quadrant` filing: corrected, cost M. My scan agrees with its thresholds (rim 1e-2: `Structural` at 1e-7; rim 1: `Structural` at 1e-9).
- Strip-middle filing closed as a distance: `bv = toward_face(a)` so `|b| = |a|` and `h·len` is metres. Agreed.
- Germ seed: the body says it was not re-run. Not checked.
- Programs: the two `main-red` rows sit in `work/green/`, the rest on `embed`/`embedcorner`. No objection.

**7. NOT TAKEN — reasons still true**, except the last:
- `pvc` mid/zero/lever: still no row; none built by me either.
- `leaves_line` mid/zero: `2v1×12v1` is still refused on the head.
- Rotation: filed P3; see the correction above.
- "`ray:mid` covered by the per-θ pins": false, as the body says. A leg exists (claim 3).

## Style (delta only; Q1, Q2, Q3 by mutant, Q5 exercised)

- `injective.rs`, `a_cap_lean_inside_the_band_is_not_read` and `an_end_narrower_than_the_band_is_not_read` docs. Each lists red conditions leg by leg; one condition in each is not produced by the built mutant. This is the same shape as my first report's MINOR 3, on the re-stated text. **sure**
- `narrow_faces_rows.rs`, the row doc. Pinning `Refused(Budget{Pairs})` at 4096 pairs pins that nothing decides the pair within a budget; a reading that gets slower or faster keeps it green. The doc says what it is, so this is a note on what the pin can catch. **likely**
- `narrow_faces_rows.rs` `Pose`. A third pose vocabulary (turned about (1,2,3), mirrored in y) beside whatever other rows use, hand-rolled Rodrigues included. I did not grep for an existing turn helper. **unsure**
- `SELF_INTERSECTION_CORNER_DEPARTS` doc: one line left over 100 columns ("definite `Positive` reads the corner convex…"). **sure**
- PR body, "by kind" table: "sign that is not a side" is a term the design clause does not have. **likely**
- `SPIKE_AT_A_ROUNDING = 1e-17`: named now, and its doc gives the thresholds; the name still says "rounding" for a refusal the doc attributes to `in_quadrant`'s band. **likely**

Not read: `injective.rs` end to end; main's own hunks in the delta beyond checking they touch no turned site; `work/` log files.

## Executed vs read

Executed (unoptimised test profile, binaries copied out per tree): 20 keyed mutants over the 700 rows; the spike scan at three ε, head and `ray:mid`; the census on a clean head; the fillet probe and six sweep rows on head and on main `3373a6ba31`; my narrow prisms on the head at three widths. Read only: tour, the sweep populations, receipts beyond the fillet body, the germ seed. Wall clock: about 40 minutes by the container's clock.
