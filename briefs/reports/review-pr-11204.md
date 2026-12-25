Review of PR 11204 at `feedf43ca06`

## Verdict: NOT-MERGEABLE-AS-IS

One cause blocks it: the horn's cusp is counted as two poles. This is the MAJOR you already know, and it is wider than one face (F1). The rest of the reader held against everything I tried. I found no silent wrong answer, and the PR closes one that main has (claim 5). With F1 and F2 mended and the merge (F3) built and run, I would approve.

All runs are at the frozen head, on f64 at ε 1e-9, unless said otherwise. "Main" is `bf58c776d29`, built and run separately.

## Findings

**F1. MAJOR, DEMONSTRATED, sure. A horn revolved part way refuses at every angle where main builds it, and two rows are red, not one.**
- Where: `crates/topo/src/spline_trim.rs:1431` `passes_both_poles`, and `crates/topo/src/validate.rs:8556` `NoSide::of`.
- Cause: on `R = r`, `singular_points` returns two entries at one point. The lune's loop passes that point twice. So `NoSide::of` counts 2, not 1, and exempts nothing. `passes_both_poles` then says yes, and the point reader refuses `BothPoles`.
- The horn's circle in four quarter arcs, `Revolution::Partial(by)`:
  - `by` = 2, 1, 4.5 and 0.01 rad, and 12, 20 and 40ε. Main: built, tier 3 Ok.
  - Head: `NotFinished { CurvedSideUnread { why: BothPoles } }` at each.
- Red at the frozen head, both in `crates/sweep/tests/the_football_revolves.rs`:
  - `a_kill_across_a_closed_meridian_through_a_horns_cusp_has_no_turn` (you have this one);
  - `a_horns_cusp_revolved_part_way_is_its_lune`, on its case "the horn's circle in quarters". It is red alone, and nothing but the PR's own code is in play.
- A hand-built horn lune refuses under either bit, at every azimuth that builds, from 1.2 rad to 6e-9.
- What would mend it: tell the two entries apart by the chart end (the `v` copy that the lift already has), not by the point, in both functions. A lune then meets each end once and is `NoSide::BothPoles`.
- Changing `count() == 1` to `>= 1` turns both rows green, but it is the wrong mend: see F2 and F4.

**F2. MINOR, DEMONSTRATED, sure. The reverse half of F1: a horn's petal, whose loop does encode a side, is named as encoding none.**
- Where: the same two functions.
- A petal's loop passes the cusp once, at one chart end. `once(point)` is true for both entries, so `NoSide::BothPoles` exempts it.
- Where the closed form reads the petal, a turned bit is `CurvedSenseInverted`, as it should be. Where the closed form is in band, check 6 says nothing of a turned bit. Seen at azimuth 1e-6 down to `v = 3`, 1e-8 and 1.2e-8 at `v = 1`, and 2e-8 at `v = 2`.
- In every such case check 4 refused the body (`LaminaWedge` ×3), so I have no tier-3 pass. Main exempts these faces too.
- The reader also refuses the petal's right bit as `BothPoles`, whose sentence ("both poles, one of them more than once") is false there.
- What would mend it: the same change as F1, plus a petal row.

**F3. MAJOR for the merge, DEMONSTRATED, sure. The merge conflicts in code, and nobody has built or run the merged code.**
- `git merge-tree --write-tree bf58c776d29 feedf43ca06` conflicts in `crates/topo/src/validate.rs` (check 6's curved arm) as well as in the tracker file. So the diff tree `990c5de37a0` holds conflict markers.
- The two sides differ in substance: `NoSide::ClosedBothWays` against main's `matches!(surface, Torus)`, and `region.cover.clone()` against main's `census()` / `take_entered()`.
- What would mend it: resolve it, then run the torus rows and the `NoSide` rows on the merged head. My results speak for the frozen head only.

**F4. MINOR, DEMONSTRATED, likely. Four parts of the new code can be broken without a red row in what I ran.** I ran 56 of the PR's and neighbouring sweep rows with my probes among them, and the topo rows named under "What I executed".
- `once` (`validate.rs:8571`, `count() == 1` made `>= 1`): nothing goes red. The one row with a loop passing each pole twice (`the ball less both caps`) is answered by the closed form first. A spindle face is where the clause decides, and no row has one.
- The seam's shift (`spline_trim/side/revolved.rs:114`, an image not moved by its period): nothing goes red. I traced it: over 1,815 readings of 546–643 faces at each of three ε, many across the seam, no image was ever moved by a non-zero period. Whether anything reaches it, I did not settle.
- `hull`'s way round the axis dropped (`revolved.rs:242`), and `bbox`'s two ends dropped (`revolved.rs:142`): nothing goes red.
- What would mend it: a row for each, or a line saying that nothing reaches it.

**F5. MINOR, BY-INSPECTION, sure. Four comments are now false.**
- `validate.rs:8589` (`census_finding`): "as check 6's every refused derivation is exempt". It is refused now.
- `validate.rs:10096` (`flattened`): "a face whose images refuse is exempt there, as here". It is no longer exempt "here".
- `spline_trim.rs:10`: "check 6's spline reading ([`chart_side`])". It now reads four analytic charts too.
- `lib.rs:477` (`test_support::spline_chart_side`): "a spline face's loops", with "a face off a spline chart among" the errors.

**F6. NOTE, BY-INSPECTION, likely.** `passes_both_poles` counts a vertex in the band of a pole as on it (`!= Ok(false)`), and `NoSide::of` does not (`== Ok(true)`). So a lune with a corner in that band reaches the reader and is refused as `BothPoles`, whose text says "more than once" when the pole is only undecided. My near-pole lunes did not isolate this: at 0.5–10ε the builder refuses the edge first.

## Claims

1. **The reader never says yes to both bits: held.**
   - Hand-built, on a sphere, a lemon and an apple: a lune with one or two holes; a 12ε hole; a hole outside, crossing or touching the outline, or touching a pole; a lune less a lune; petals at one pole and at both; the complement of two petals.
   - Also lunes with corners 0, 20 and 1000ε off the poles, round holes in a sphere's lune, and petals on both nappes of a cone.
   - No face was read Ok as agreeing with both bits.
   - Asked directly at ε 1e-9, 1e-6 and 1.37e-12: 1,815 readings, none against the true side. The only ones unread under the right bit were 57 one-loop ball faces at each ε, rightly `BothPoles`.
   - **Your question, whether the pole rule is right where the poles are two places: yes, on all three sheets, in every case above.** I found no face that it should refuse and does not. `one_outline` is what does it: without it, 38 lines of my probe output change, wrong bits are read, and two topo rows go red.
2. **`NoSide` names only faces whose loops encode none: falsified on the horn (F2)**, held elsewhere as far as tried.
3. **Charts: held.** The infinite `v` domain and `hull` by reading; the domains by mutant. Shrinking the cylinder's, cone's, sphere's or spindle's domain each turns a row red. The seam's shift is F4.
4. **`Drawn::bbox` outward, 52 halvings: held, by reading only.** Neither has a row.
5. **What newly refuses is not sound: falsified by F1, held otherwise.**
   - Thin sections: 100 random draws of 2–50ε per ε, at radius 1e-4 to 1e3 and height up to 1e4, as lenses, crescents, thin walls, wedges, coins, frustums and caps, at all three ε. Main and head give the same line for every body.
   - **The one difference is in the PR's favour:** a rod wedge (`k` = 33.19, `R` = 1e-4, ε 1e-6) with its wall turned **passes tier 3 on main**, and is `CurvedSenseInverted` at head.
   - Balls cut through both poles, one pole and none, each less and joined with four round pins: head builds all that main builds, and no turned round face passes.
6. **Silence beside check 8: held.** By reading, every caller, `structural_via` among them, goes through `tier3_local_checks_marked`, which runs check 6 and the pcurve pass with no return between. The unread finding is dropped only where a pcurve finding on that face is pushed. By mutant, removing that rule turns `a_sheet_faces_boundary_encodes_its_side_where_a_rim_closes_it` red.
7. **`flattened`: held, by reading.** The set is the same as before.
8. **Check 7's negative volume: reachable, but the rule at the walk is still not pinned.** A turned ball, lemon or apple lune is refused by `NegativeVolume` alone. With the walk's refusal removed, every row I ran stays green: the rays give the same finding. So the tracker row's section stays open as written.
9. **Scalars: held as far as run.** Lemons, apples, needle tips, cones, and bricks and rods in Booleans, at Interval, Dual64 and `Sym<Interval>`: the same lines as main. The four Sym rod cases panic on main as well. Pins through balls have no lane at those scalars, on main either.
10. **Renamed finding: held.** `crates`, the audit doc, the payload sweep script and the binding tag and census are all updated.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q7.

- **S1 (Q1), matters most, sure.** "Does this loop pass both singular points" is written twice, in `NoSide::of` and `passes_both_poles`. They read different corners (image starts against body vertices), treat the band differently, and count differently. Both have the horn wrong, each in its own way. The class is one geometric question with two answerers that nothing holds together.
- **S2 (Q4), sure.** The comments in F5 are one class: text that states the old posture ("exempt") away from the arm that changed. The comment block over the curved arm itself is true and says what is needed.
- **S3 (Q7), likely.** `spline_trim` now holds a sphere's, a cone's and a cylinder's chart, and `spline_chart_side` reads them. The generic reader (`Chart`, `Stretch`) reads as one thing. The module's name and its first line no longer say what it is.
- **S4 (Q3), likely.** The rows in `revolved_rows.rs` are good at the two bits and at the poles. None is about the seam or the hull, which are the parts that `revolved.rs` adds (F4).
- **S5 (Q2), unsure.** `CurvedSenseInverted`'s doc carries the full list of what passes unheld, which is also `NoSide`'s doc. The two must be kept in step by hand.

## What I executed

- Head: my probes (hand-built faces, thin sections, drilled balls, four scalars). The rows of `a_cap_with_poles_on_its_loop_is_held`, `a_side_no_lane_reads_is_read_at_a_point`, `one_region_rows`, `the_football_revolves` and `a_torus_is_claimed_once`.
- Of the torus rows, two passed. I stopped `a_drilled_donut_whose_torus_faces_are_turned_is_refused` at 10 minutes, so I do not know its result.
- Main: the same thin sections, balls, horns and scalars.
- 20 mutants, switched by an environment variable in a local tree, over the sweep rows, except `ClosedBothWays`, which got the lone torus row only and stayed green. 18 of them also over topo rows: `Whole`, `BothPoles`, `once` and the lane skipped over 113 unit rows, the others over the five `revolved_rows`. The lane asked first and `ClosedBothWays` got no topo row.
- Skipping the lane, or asking it of faces that encode no side, turned nothing red. The code says `step-export`'s `m6_6_sense_gate` pins the lane; I did not run that.
- The drilled balls ran about ten times slower at head than on main. The time is in the Boolean's section certifier, not in the reader. Main has since gained a store for those certificates, so I put it down to the older base and not to this PR.
- I stopped `at_f64` part way at head. Its last cases are covered by the ball runs.

## Deviations

- Disclosed: the 1.5ε sphere lens named by the chart-singularity arm. Fair: the body is refused, once.
- Not disclosed: the horn (F1, F2) and the conflict in `validate.rs` (F3).

## Not looked at

- The merged code. Anything under `analysis/`, the `-fixes` branch, and any other review.
- Imported STEP files, spline faces beyond their existing rows, and `step-export`'s rows.
- Two regions of one sphere that share no edge: the PR's own row has it open, and I built none.
- The torus cover (PR 11092's part).

I posted nothing on GitHub and pushed nothing. My probes are local only and hold no row ready to land.

## The reviewer's corrections, sent after the report

- Mutants over topo rows: 17 of the 20, not 18 (four over the 113 unit rows, 13 over the five `revolved_rows`). With no topo row: the lane asked of faces that encode no side, check 7's negative volume, and `ClosedBothWays`.
- Torus rows at the head: four passed, not two. The drilled donut was stopped at 10 minutes.
- F6: the builder refused corners at 1.5ε and 5ε off a pole; corners at 0.5ε built and count as on the pole.
- The slow drilled balls are not this PR's: before PR 11182 a test build derives a kept section again at every ask.
