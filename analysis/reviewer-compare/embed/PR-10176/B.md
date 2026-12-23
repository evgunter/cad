REST BESIDE A SPLINE REVIEW

PR 10176 at 3db7cf562b. Probe branch: (branch withheld) (c958d54699; probes, env-switched mutants, a cut meter; not for merge).

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. No pair cleared within the band, and none that crosses, in 10,000 fuzzed pairs and 30 body readings of my own. No reading the parent decides was lost. The fixes are doc and test claims, and one cost the body does not disclose.

"Parent" below is the head with the hull reading, the bend cut and the early read switched off (`PROBE_MUTANT=no_hull,no_bend,no_ahead`), not a built merge of 9999 + 10051 + main. Read every comparison with that caveat.

## MAJOR
None.

## MINOR

**M1. A reading that refuses either way costs up to 5.6 times the cuts, and its refusal changes kind.** DEMONSTRATED. Class: code (cost). Claims 6 and 8.
`probe_rows::probe_parts_over_a_cylinder_splines_interior`: an arc concentric with the quarter cylinder spline, z = 0.5, span 0.3..1.2.

| arc | parent | head |
|---|---|---|
| 11 eps outside, at rest | AtBand, 727 cuts, 1.0 s | Undecided(Cuts), 4096, 6.1 s |
| 11 eps outside, turned | Undecided(Cuts), 4096 | AtBand, 626 |
| 100 bands inside, at rest | AtBand, 1205, 1.7 s | Undecided(Cuts), 4096, 6.1 s |
| 100 bands outside, at rest | AtBand, 727 | **Clear, 4045 of 4096** |
| 100 bands outside, turned | Undecided(Cuts) | Clear, 4045, idle run 214 of 256 |

- So "costs nothing elsewhere" does not hold for parts the cells cannot decide: the stall no longer ends them, and they run to the budget. Callers type the two refusals differently (BandGap against BracketBudget).
- The two that now clear do so 51 cuts short of `RUN_CUTS`, and one 42 idle cuts short of the stall. A slightly longer arc refuses.
- An arc a micron inside a spline cylinder is refused on both trees. Not a regression. I could not judge how ordinary it is; an offset face's fit is read as a spline.

**M2. The stall constant's table is stale at this head.** DEMONSTRATED. Class: doc. Claim 11.
- `part_distance.rs:2514` gives 232 idle cuts for `rows::an_arc_beside_a_spline_wall_never_clears_inside_the_band`. Measured at the head: 18 and 41 (parent: 232 and 160). The 232 that remains is `an_arc_on_a_wall…`'s analytic reading, which ends AtBand and does not "go on to clear".
- `Pair::low` (:232) and `BELOW_ZERO_SHARE` (:2536) say a low below zero is the overlap along the cell's normal. Since `low_of` (:1262) it is the greater of that and the hulls' overlap along the nearest direction, which where the hulls meet is "None or any direction" by `nearest_apart`'s own doc. So the stall's share is measured on a quantity whose direction changes from cut to cut. I saw no wrong stall from it; the text is wrong either way.

**M3. Two of the fuzz row's red-claims are not true of it, and one guard has no row.** DEMONSTRATED. Class: test gap / claim. Claim 10.
- `spline_rows.rs:528` says the fuzz is red "where the gap is read along a direction whose length is not divided out". With the division removed the fuzz stays green: the nearest direction is shorter than a metre there, so undivided it under-reads. Three body rows go red instead, by refusing. With the direction lengthened 1e6 times and undivided, the fuzz does go red.
- "Its rounding dropped" (PR body): the gap's high end, and its middle, in place of its low end leave all eight rows green. I could not reproduce the author's red by any definition I tried; it differs from the low end by an ulp against a tolerance of 1e-12 (:614).
- `piece_off_cell`'s `is_certified()` (clearance.rs:7934), which commit f3e2135cb3 counts in the census: removed, everything stays green. An uncertified gap arose 4 times in 6,258 in my direction probe, only along degenerate directions.

**M4. The PR body's gate is a local run with one unnamed hole.** BY-INSPECTION. Class: claim. Claim 11.
- The head has one hosted check, `merge ref`. No CI ran on it (draft). The 8,883 + 11,354 are the author's local run, which I did not repeat.
- "one row with no spline in it did not finish in 20 minutes": not named, and not said to be so on main. Analytic reads are identical by inspection and by measurement, so I expect it is not this PR's, but the body does not show that.

**M5. The rows hold no doubly curved face and the fuzz one Bezier patch only.** Class: test gap. Claims 1 and 7.
- Every body row is developable (plane, cylinder, ridge, fold, square tube). The fuzz is one 3×3 biquadratic, weights 0.5 to 2, piece spans within [0, 1].
- My probes add these and pass at the head; they are on the probe branch for the taking: `probe_the_gap_over_wild_nets_and_long_pieces`, `probe_any_direction_gives_a_distance_from_below`, `probe_a_line_over_a_saddles_middle`.

## NOTE
- **The dispatch's "piece's error left out of its cover" has no referent.** `piece_of` (:1074) covers the edge's stored curve with no error term, and none is owed: the part is that curve. Correction to the brief, not a defect.
- **A decoration is dropped on the way to the gap.** `Hull::support`'s `Chart` arm (clearance.rs:7903) rebuilds with `from_bounds(lo.lo(), hi.hi())`, which `interval.rs:174` calls laundering. It predates this PR for surface covers; piece covers now pass through it, so `support_gap`'s `poisoned` and `piece_off_cell`'s `is_certified` see a fresh `Com`. No wrong bound found. Confidence: unsure.
- **Whose rounding (claim 1):** the reading runs at `Interval` on every lane; an `f64` body is lifted first. Plain `f64` holds only the direction, the bend samples and the stand-off feet.
- `work/embed/a-longer-coil-may-run-a-parts-reading-out-of-its-cuts.md` (3,392 cuts) was measured before this. Not re-measured by me.

## The claims
1. **Each hull holds its content: held.** 6,000 cases, 6,000 read, 3,347 positive gaps, 2,549 past half the sampled distance, worst excess 3.5e-16. Nets of degree 1 to 3 with interior knots, creases at full multiplicity, a collapsed side, folds, weights 1e-12 to 1e6, cells of no extent; pieces on a line over ±50, a circle and an ellipse over several turns, rational splines with knots. **Not sampled: a spiric.**
2. **Any direction: held.** 4,000 cases × 6 directions scaled 5e-324 to 1e307, zero, NaN, infinite, axis-aligned: none above the sampled distance, none NaN. `no_norm` and `far_sides` go red.
3. **The direction only chooses: held.** By inspection `nearest_apart` feeds `support_gap` alone. A fixed direction (1, 2, 3) and one skewed 40 degrees: three rows red, all seven failures `Undecided` at 1.1 bands, no wrong verdict; my fuzz stays green.
4. **The cell's trim: held, by inspection.** A pair past the band is now kept without asking its region, which keeps more. `Outside` still drops only on the region's answer.
5. **Any cut is sound; the search ends: held.** Dropping either half gives `Clear at 0.9 bands` in two rows. A bend cut that does not halve falls back to the wider side. **The stall's meaning: see M1 and M2.**
6. **Helps where it says: held. Costs nothing elsewhere: falsified in part (M1).** On analytic faces identical: 5,150 reads, same cuts and idle runs. On the 77 spline reads of existing rows: none with more cuts, 37,100 → 1,866 in all.
7. **No premise about the surface: held.** Folded and creased nets in the fuzz; a saddle: a line that rises through it 11 eps and 1,000 eps over its middle reads InBand, never Clear.
8. **Only undecided to decided: held for verdicts.** 7 readings move to Clear, 0 the other way, over the 77 and my 30. Refusal kinds move both ways (M1).
9. **The teapot: could not tell.** Not run. The scratch tree is not this head, and the tracker row says itself that the cause is not known.
10. **The rows can go red: held, with M3.** Red: net short of its first, of its last, weights left out, piece by its ends, far sides, length undivided (rows only), either half dropped, no bend cut (rulings at 11 eps stall), no stand-off test (on the carrier past the trim), hull reading off (the three rows the body names). Green: high end, middle, certification dropped.
11. **Docs, rows, body: M2, M4.** The census row is exact: the three files and counts it names are the only reds on the clean head, and `clearance.rs` pins at 62, 20. The module's first page gives the order rightly; it does not say the low end is read before the region beside a spline (code comment at :1267 only).

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. **The three that matter most: S1, S2, S9.**

- **S1 (Q1). Two choosers of a direction for one `support_gap`.** `clearance.rs:7947` `nearest_apart` against `:8098` `support_separation` with `:8185` `searched_separation`. Both pick a direction to read two hulls along; `part_gap` uses the second for a box against a plane part, `piece_off_cell` the first. Nothing says why a pair gets one and not the other. Class: look at the walk's readers in `injective` too. *sure*
- **S2 (Q7). The gap is computed twice per cut.** `part_distance.rs:1473` asks `off_cell` again for the pair `place` just read (:1256), and `Hull::of` rebuilds the cell's hull each time. The pair keeps its low, not its gap. *likely*
- **S3 (Q7).** `bend_in_the_way` returns `Option<Option<usize>>` (:1470): three answers in two nested options, read by position. *sure*
- **S4 (Q7).** `halves` returns the later half first; `of_piece` names them `[later, earlier]` and puts them back (:1530). *sure*
- **S5 (Q7).** The bend is sampled at 0, ¼, ½, 1 of an axis (:1475) on three iso lines: uneven, with no reason given. *unsure*
- **S6 (Q2). Bare numbers that choose:** 0.25 of the lack (:1497), five samples (:1097), `1e-12` (clearance.rs:7960). `NEAREST_STEPS`' "settle in under ten" is a measurement with nothing that takes it again. *likely*
- **S7 (Q1).** A point's hull is built inline in `read_to_face` (:1187) and a piece's in `piece_of` (:1093): two makers of `Piece::hull`. *likely*
- **S8 (Q7).** `Piece::hull` is `Option<Rc<(Hull, Vec<Point3<f64>>)>>`, and `None` means "the face is no spline", a fact of the face kept on every piece and tested at :1270. *likely*
- **S9 (Q4). Text stale or code drifted?** M2's two docs. I could not tell whether the share rule was meant to hold for an overlap along a direction that moves. *unsure*
- **S10 (Q3).** The fuzz `continue`s on `None` (spline_rows.rs:598) and counts nothing: were `off_cell` to answer `None` always, it would pass. *sure*
- **S11 (Q5).** `off_cell`'s doc says `None` "beside any other face"; it is also `None` on a capped cell, a net that refuses, and hulls that meet. *sure*
- **S12 (Q6).** The body's timing tables rest on a scratch tree that is not in the repo, with nothing that takes them again. "Not looked for outside `clearance`" is disclosed and not scheduled. *likely*
- **S13 (Q8).** The module's "The cells" paragraph (:42 to :74) is one sentence longer per unit and is now 32 lines in one block. *sure*
- **S14 (Q2).** `cut_of`'s doc (:1511) argues for the rule at twice the length of what it says the rule is; nine of its twelve lines came with the rule's own commit, so not written after. Worth mentioning only. *unsure*

## Spec deviations
- **Reported by the author:** sweep's slow set whole, ε 1e-6 and 1e-12, viewer, pncad-py and the demos not run; siblings not sought outside `clearance`; the teapot still refused.
- **Not reported:** M1's cost and change of refusal kind; M2's stale table.

## Rubric
- **Idiom and structure: 3.** The reading itself is small and clean; the cut rule carries S2 to S5.
- **Test quality: 4.** Closed-form rows at 9 and 11 eps in two poses go red on a wrong verdict; M3 and M5 hold it from 5.
- **Doc and comment honesty: 3.** The limits of the direction and of the cut are stated plainly; M2 and M3 are claims the tree does not bear.

## What I executed
- **Ran:** the author's six rows at the head; two fuzz probes and two body probes of mine; 18 planted faults, each against the six rows and my probes; topo's `ci` profile (4,704, green in my instrumented tree) and 410 spline, rest and share-nothing rows, each at the head and with the parent emulated, compared reading by reading; the endpoint census on the clean head.
- **Only read:** `rect_net` and the cover's supports; the region and trim path; `DESIGN.md` `[topology.tiers]`; the two tracker rows; the PR body and its hosted checks.
- **Not done:** the teapot; the tour bodies and the body's timings; sweep; a built parent; a spiric piece.
- **Wall clock:** about three and a half hours, most of it builds and the slow mutants.
