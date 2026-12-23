**Verdict: APPROVE-WITH-FIXES, for the pair landing together after the rest ask.** No MAJOR. No whole body in the band read `Embedded` in anything I built. No valid body that main holds is refused. The fixes are one row that cannot go red, and claims in docs, the tracker and the PR bodies.

Trees: "pair" is 8634's head. "main" is e0bf0052da. "scratch" is 295010a98f, asked nothing of a cylinder node. Probes and mutants: branch `(a probe branch)` @ ed3a2962b9.

## MAJOR
None.

## MINOR
**M1. At `Interval` the rest ask stands down, so landing after it does not close the gap there.** (contract + tracker claim; DEMONSTRATED at pair level only)
- On scratch, `RestAsk::at` returns `StoodDown` at every box scalar (`clearance/part_distance.rs:3002-3012`).
- The neck prism's pair `X`,`Z`, with a pinch of 0.01, 0.5 or 0.95 band:

| tree | f64 | Interval |
|---|---|---|
| main | Embedded | Embedded |
| pair | Embedded | Embedded |
| scratch | refused, edge named | **Embedded** |

- Main certifies it too, so the lever never caught this pair and it is no regression.
- The WHOLE neck in band is rejected on all three trees at both scalars: another pair's part names it at 0.5 and 0.95 band, and the walk tells a crossing at 0.05 and at 0.
- I built no whole body that shows the gap. Why I think it is hard, an argument and not a proof: where the returning edge comes near G away from anything shared, the walk's own distance is in the band. Beside a shared cell, the edge's other face usually meets G there as a part.
- A second body supports that: a keel spanning a shallow groove, both its ends on the groove wall, never leaving the band. It was built at the default ε and asked at ten times the band, with its keel at half that band. Scratch at f64 names `WholeEdge`. The pair (f64) and scratch (Interval) refuse `Departure` from the walk. I did not get main's leg.
- Owed: `the-rest-ask-at-box-scalars-needs-the-edge-read-correlated-…` says those pairs "keep today's reading by the cell walk". 8537 changes that reading, so the row needs re-reading and a priority (it is P2). 8537's "Order" section should say `f64`. Its "named by nothing" is true of a pair, and not of any body I built.

**M2. One restated row cannot go red for what it says.** (test gap; DEMONSTRATED)
- `margin_reach_rows::a_strip_inside_the_band_is_certified_by_its_side_at_a_wide_wedge` says "Red if a length gates it again". With the length back at both arms it stays green.
- Its three assertions are the old row's, unchanged. 0.8·√2 and 0.6·2·sin(1.3) both pass the band under the old lever. It needs a width or an angle that the lever refused.

**M3. The horn's far height is in no roster.** (doc)
- `lens_parts` now decides a distance at the band at `SELF_INTERSECTION_DEPARTURE` (`injective.rs:18082`).
- `docs/predicate-dimension-audit.md:857` lists `sign_on` alone for that site. The constant's own doc (`injective.rs:395-399`) says it is a value over a presented face where no side is shared.

## NOTE
- **N1. Claim 3's "valid if not" is true of the body and not of the verdict.** Tongues 1.05 bands clear (valid by closed form) that main refused `OpensWithinBand` in 5-6 splits: with `xt` 1.5 they are now `Embedded` (8 of 8 compared). With `xt` 1.001 they refuse `Departure` after 2,894-4,095 splits (7 of 7). Main refuses them all, so nothing is lost.
- **N2. Valid door-built bodies refused on main and on the pair alike**: crescents 2 and 10 bands thick (pair budget), a rod's segment 1.1-20 bands deep (pair budget), a ball's cap 1.1 bands deep, and the valid groove at `Interval`, split for split. At 1,000 bands the pair embeds the rod segment inside a 4,096-pair budget, where main spends it.
- **N3. Scratch only:** the L 1.05 bands clear refuses `WholeEdge`, since a head's level is 1.1 bands. The part ask clears the same vertex. Yours to weigh with the rest ask.
- **N4. What the certificate concedes has no bound along the separator now.** The docs say it reaches "ε over the lesser departure sine" (`injective.rs:239-268`), or 2ε where a plane holds an edge only to the band. With no lever that sine may be a rounding. Depth stays within ε, or 2ε. For flat faces the asks bound the reach: a far part past 10ε puts the crossing in the first tenth. No text says so.
- **N5. PR body tables.** 8537 says "the six restated cell rows": I count ten red in the fast set, and no body row, as it says. 8634's `near` says one row: I get five.

## Claims
1. **Held.** My statement first: each separator is zero on the shared cell. A face's side is the strict sign of the enclosure of its rate across its own zero side, over the whole rectangle. So the separator is strictly monotone along every line leaving that side. Opposite signs put any common point on both zero sets, hence on the shared cell. The carrier arm is the same with one face identically zero. No length enters. The module's argument agrees, with N4.
2. **Held for whole bodies.** Closed-form oracle written apart from the engine's: tetrahedra, wedges, grooves, steps, near corners, tongues, L, notch and star prisms, 0.02-40 bands, 1e-3 to 100 units, posed, both scalars (tongues and prisms at `Interval` stopped part way). The arms and stars also ran at ε 1e-6 and 1e-12. Every in-band body that built and passed tier 3 was rejected by a named part or a proved crossing. On curved faces with no boundary near: a certified cell is monotone off the shared cell, and a dip elsewhere is read by the walk's distance. Pair-level exception: M1.
3. **Held with N1**, over the tongue family.
4. **Held.** 239 bodies whose rim lies 0 to 1e-7 from another face's plane, asks off, judged in exact rational arithmetic on the stored vertices. 65 certified, all on the true side, least sine 3.3e-14. None of the 120 that cross or the 8 that touch was certified. Behind it: outward rounding over the stored body, strict exclusion of zero, then the asks.
5. **Held, by argument and mutants.** H″ of one sign makes H convex, and H(F) past the band from below puts F past the dip. The depth uses the largest speed over the run, so a varying speed errs safe. Undecided leaves the horn unread.
6. **As stated, falsified, and harmlessly.** Several restated rows pin a certificate of a cell pair whose BODY is in the band: the flat strip, the eared strip, the folds below the band, the crease, the thin wedge, the two-piece corner, the 180° partner, the pinched rims. Each says so and points at the asks. The body rows I read (tongue, cone cut, thin rod sector, brick on a cylinder) are of valid bodies. The folded pinched pair sharing one rim has no body row: its doc cites one that covers only the wall case.
7. **Cost.** No door I tried builds a body in the band: profiles and booleans refuse it. Hand-built in-band tongues at a 4,096-pair budget: 111 s against main's 37 s over 84 bodies, on a loaded box. The worst single ones go from about 0.01 s to 2.4 s. The door-built, arm and star bodies I compared grow no split count past 1.3x. I did not trace the 225 s row.
8. **Held but for M2.** Every mutant below went red.
9. **Falsified in M1, M3 and N5.** The rest I checked is true; `work.py lint` passes.

## Mutants (fast rows of the reading modules, base green: 1,008 on the pair, 977 on 8537)
| mutant | red rows |
|---|---|
| asks off / parts only / wholeness only / held refusal dropped | 9 / 8 / 1 / 9 |
| side read at no strict sign: carrier arm / planes | 30 / 8 |
| opposite sides not required | 9 |
| horn: none / above / zero / unsigned / near | 2 / 1 / 2 / 1 / 5 |
| length back (8537): both / carrier / planes | 10 / 3 / 3 (the last two without the eared-strip row) |

- The horn read from its near end is the `near` mutant.
- Author's earlier set, all red: m1, m2, m3, m4, m6, k2, kc, a1, c2, q1, s1, o1, p1, c1, g1, j1. Not re-run: `l1`. `e1`'s code is gone.
- Wholeness has one fast red row. Its body rows are in the slow set, which I did not run.

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q7; Q6 on the filed deviations; Q8 on `first_order`, `sign_on` and the asks. The first two matter most.
- **A test's name says the opposite of what it pins** (Q5, sure). `self_intersection_proves_injectivity.rs:8566`, `a_cone_cut_a_millionth_past_a_graze_runs_out_of_pairs_and_…`, now asserts `Embedded` for both. The tongue's rows were renamed and this one was not. `.config/nextest.toml` and several `work/` rows spell it.
- **`Departs::At` carries a magnitude that no separator reads** (Q7, sure). With `parts` gone, `sign_on`'s sine is read by tests alone, and its `ra.min(rb)` at a corner (`injective.rs:21499`) computes for nobody. `tied_side` reads one from `departing` directly.
- **`with_runs` keeps no runs** (Q5, sure). `injective.rs:1127`: its doc says none is kept. About 138 mentions.
- **Comments still explain a lever** (Q4, sure on the first, likely on the second). `injective.rs:35150`, "the departure is levered at the faces' reach"; `:31255`, "levered at a real reach". Probably more in fixtures: grep `lever` and `reach` under `cfg(test)`.
- **"No length gates the certificate (DESIGN …)" is restated in about a dozen row docs** (Q2, likely). It is one rule with one home in `read_apart` and `departing`.
- **A line citation has drifted** (Q4, likely). `a-spline-cells-curvature-…` cites `injective.rs:3445-3465`, which is now the tied-side code.

## Spec deviations
- Reported by the author: 8537 alone refuses valid bodies; the depth is blind to the rate's sign; no live must-refuse body for the depth; the walk's longer end. Each is filed.
- Not reported: the `Interval` stand-down against 8537's stated order (M1).
- Mine: after two trees overwrote each other's binary in the one target directory, I threw that comparison away and gave each tree its own. Still one build at a time.

## Rubric
- Idiom and structure: **4**. The removal is clean and one arm reads one thing; a dead magnitude is left.
- Test quality: **4**. Every mutant is caught and the asks are pinned by name; one restated row is vacuous.
- Doc and comment honesty: **4**. Row docs say when a certified pair's body is in the band; the order claim, one roster and one test name are off.

## Executed, against only read
- Executed: all probes above, 28 mutants on the pair, 4 on 8537, main and scratch comparisons, tracker lint.
- Only read: the horn's argument, the merge resolutions (by interdiff), the restated `sweep` rows, DESIGN and README. No integration suite, slow set or hosted run, and I looked up no hosted run for either head.
- Wall clock: about 1 h 25 min.
