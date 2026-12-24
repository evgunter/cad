# Review report, PR 10228

Head `209ebeba5e`, diff against main `b69bc6dcf3`.

**Verdict: APPROVE-WITH-FIXES.** I found no wrong certificate and no hole in the cover. The fixes are to rows and text that give a wrong reason for what they show, and to stale docs.

## How I tested it
A scratch fuzz with its own oracle, which samples both intersection conics in space against the curved face boundaries.
- **Poses:** conic slopes 0.03 to 20; corners from 180.001° to 359.99°; `V` tangent, 1e-10 to 0.05 off tangent, and general; bent own edges; lopsided cells reaching 1e-5 to 0.4; arcs of 0.05 to 3 rad; lifts, and the seam at, near and away from `V`. The partner was the mirrored cylinder or the conic's plane.
- **Certificates:** 3,600 poses in 4 seeds. About 1,850 meet and none of them certified. With either piece's check removed, the fuzz goes red (7 and 6 wrong certificates in 250 cylinder pairs), so it can see the fault.
- **Cover:** 157 cut corners, 391,093 face points, none outside both pieces.

An early "bad" pose was an error in my oracle. I fixed it and added a self-check before the counts above.

## Claims
1. **Holds** (run, and the argument read).
2. **Holds** (inspection). The continued span is under a turn by `through_of`'s cap. Only the shared edge needs to be a conic (see MINOR 3).
3. **Holds** (run). No partner built as a copy a turn away was tried; that rests on `apart` and `copy_misses`, by inspection.
4. **Holds** (part run, part inspection). `corner_of` needs exactly two walls. An edge used twice gets no form or leg. A second shared edge or vertex is stopped in `notch_apart`, though no row here covers that: removing the one-edge test leaves all four green.
5. **Holds.** Over 500 poses with the notch off and on, the only changes were 9 `Split` to `Certified`. `Reading::Wedge` arises only on a torus, so its corners are read as before. By inspection, the notch is asked only after the first-order separators fail.
6. **Holds** (inspection). Each face point is conceded in one piece, so the concessions do not add up.
7. **Partly fails:** MINOR 1 to 3.
8. **Fails in places:** MINOR 1, 2 and 4.

## Findings

**MINOR 1. The "true crossing" is not one.** `cylinder_notch_rows.rs:435` and `:459`, and `work/embedchart/a-notchs-second-piece-check-has-no-crossing-witness.md:63`. Sure, run.
- The row says that at `Pose::of(0.0, true, 235.0, -135.0)` both faces hold the other conic, and the tracker calls it "a true crossing".
- In the tangent plane, `A` spans 45° to 280° and `B` 270° to 405°. The other conic leaves at 135°, in `A` only, and 315°, in `B` only.
- My oracle finds no meeting, and `Pose::meet`'s own rule gives false. They overlap by 10° at first order and part at order two, like "on its own side".
- So neither pose that reds a check in this row is a wrong certificate. The table does hold real ones: over a subset of its angles, dropping the first check certifies 11 true meetings, and dropping the second 6.
- A corner of 290° against -135° looks like a true crossing by the same arithmetic (not run).

**MINOR 2. The "conic run on" row gives the wrong reason for its refusal.** `cylinder_notch_rows.rs:433-434` and `:454`. Sure, run.
- It says "neither piece is parted from it", but no piece is tried. The partner at 190° is itself unpresented (`Structural`), so the pair refuses before `notch_apart` is asked. It still refuses with either check removed.
- All 49 poses I tried with a partner past a straight angle refuse this way.
- So the first reason at `injective.rs:23750` ("it then holds the conic continued past `v`") is no witness that the first check bears.

**MINOR 3. The no-notch row's docs list cases it does not have, and the conic premise is unguarded where it matters.** `cylinder_notch_rows.rs:374`; `is_notch`, `injective.rs:17952`. Sure, run.
- The doc names an own edge running on along the shared conic, and one that is a circle of the chart's own. The test has neither: only convex, a non-conic own edge, and a shared row with no form past `V`.
- Two mutants leave all four rows green: dropping `is_curved`, and dropping the conic test on the **shared** edge.
- The shared edge is the one run on past `V`, so its test is the one the argument rests on. The row guards the own edge's, which the argument does not need. The body's "So both edges must be conics" has the same slip.

**MINOR 4. Text that still says only a torus's corner is read so.** Sure, inspection.
- `injective.rs:12093` (`through_of`): the notch rests on the cap because "a wall image's `v` moves at unit rate".
- `injective.rs:4608` (`Presentation::Pair`): "returns a torus notch's two pieces".
- `injective.rs:15255` (`reading_in`): at a decided lean the next edge "is read alone or not at all".
- The title and Finding of `a-reflex-corner-read-only-as-one-run-…md`: "the two-piece notch reads only a torus wedge". The row stays open, so its title is misleading.

**NOTE 1.** `cylinder_notch_rows.rs:509`: by my recount of the 1,296 pairs, 696 must certify, 513 truly meet, 75 overlap at first order only, and 12 are not asserted. The 75 do not meet, so they pin a limit, and a later order-two reading would turn them red. The doc's "lie over one another" half covers this. Sure, computed.

**NOTE 2.** The PR is a draft, so CI ran no tests on this head: "gate ok" is green with every test job skipped. Sure.

**NOTE 3.** The tee passes, and fails with the notch off, as the body says. Run.

## Style
- **Worth most:** the present-tense reasons in row docs were written from the design and not from the outcome (MINOR 1 and 2). Other must-refuse rows could assert *why* they refuse. Likely.
- **Q1:** `cylinder_notch_rows.rs:289` adds another ellipse fixture beside `ellipse_wall` (`injective.rs:48372`) and `ellipse_rim` (`:54955`). Unsure that they should merge.
- **Q2:** `present_notch`'s doc is far longer than its code, and its first bullet carries the torus and conic arguments in one sentence. Likely.
- **Q7:** `is_notch` returns `Option<bool>`, where `None` and `Some(false)` have the same effect at its one caller. Likely.

## Ratings
- **Idiom and structure: 4.** A small change that reuses the existing arms with no new threshold.
- **Test quality: 3.** The closed-form table is strong and independent, but two named rows do not show what they say, and two guards are unpinned.
- **Honesty of docs and comments: 3.** Limits are disclosed well, but one "true crossing" is false and three code comments are stale.

**Style questions exercised:** Q1, Q2, Q3, Q4, Q5, Q7. Q6 only for the body's "Not covered" list. Q8 for `injective.rs` around the notch, not the whole file.

## Not checked
- `topo`'s full fast set. I ran the four new rows, 10 torus notch and wedge rows (all pass), and the tee, at the default ε only.
- `sweep`'s torus body rows: started, and still running when my time limit stopped them.
- The slow sets, the `main-red` claims, other crates and demos.
- Cone or spline partners, and cylinders whose shared conic is only within the band.
- The body's timings and its earlier-main results.
