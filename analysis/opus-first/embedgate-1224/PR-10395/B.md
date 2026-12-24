Review report, PR 10395


**Verdict: APPROVE-WITH-FIXES.** I found no wrong certificate, hidden crossing or refused good body. One existing test silently lost its guard, one new condition is untested, and some docs overstate.

Head a202aef91d. My scratch edits are reverted.

## Findings

**MINOR 1. An existing row no longer goes red for the break it names.** `crates/topo/src/clearance.rs:19061`, guard at `:19086`. Sure, run.
- `a_pair_beside_a_vertex_two_faces_share_alone_is_never_offered_to_the_verifier` says its second leg is "Red where the routed pair is read near nothing (`Shared::as_near` dropping the vertex)".
- I made `as_near` drop the vertices. The row passes with this PR's code and fails with `to_vertex` also off.
- `to_vertex` reads `sh`, not `near`, so it certifies the pair anyway.
- With `as_near` broken, all 4,883 of topo's fast library tests pass, so nothing there guards that branch now. I did not run its integration tests or slow set under this break.
- The PR body does not mention it.

**MINOR 2. The `alone` check has no test.** `injective.rs:2729`. Sure, run.
- I weakened it to "near is not empty". All four new rows stay green, and so does the slow row.
- `a_grown_pair_that_takes_in_a_second_shared_thing_is_not_asked` therefore shows "not certified", not "not asked".
- The check looks redundant for line-edged planes: `present_plane` already refuses a cell holding another vertex. Weakening it changed no answer over 210,000 oracle queries, 140,000 of them with a second shared vertex in the bodies.
- The body admits a second line of defence only for the shared-edge leg. The same holds for this check in all three legs.

**MINOR 3. `to_vertex`'s doc is wrong about a face that touches itself at V.** `injective.rs:2694-2697`. Sure, run.
- It says a face whose part is "no one wedge at `V`, or none that is cut in two, is presented by neither".
- `present_plane` does present four or more edges at V, as `Presentation::Sectors`.
- In my runs at 1e-12, 1,774 of 9,576 grown pairs with such a face certified, none wrongly.

**MINOR 4. The README paragraph promises more than the code does.** `crates/topo/README.md:764-771`. Sure, by inspection.
- It says both cells "are grown until they hold the shared edge or vertex". Its *Not yet* covers only the vertex.
- `strip`'s own doc says a line edge off a plane is skipped.
- The *Not yet* links no tracker row, which `CLAUDE.md` asks for. The gaps are listed only under "Not covered" in this PR's own row, which will close with it.

**NOTE 5. The stated concession leaves out its exception.** `injective.rs:2699-2704`. Likely, by inspection.
- The doc gives "no deeper than ε" and "ε over the lesser departure sine". The module docs except the sliver past an unspelled rim, counted there as two residuals when the corner is spelled at the stored vertex. That is this function's usual case on finished bodies.
- In my runs, reach from the stored vertex times the sine peaked at 1.12 ε. The corner's own offset can explain the excess over 1.

**NOTE 6. Stale comment.** `clearance.rs:4020` says a routed pair "is asked twice"; it can now be asked three times. Sure.

**NOTE 7. Certification can depend on face order.** Sure, run. In 0 to 0.08% of oracle queries per run, one order certified and the other did not. It is never unsound. The new rows assert both orders agree (`to_vertex_rows.rs:226`). The random row asks only at common points, where both should refuse, so I expect no flakes.

## The claims

1. **Holds.** With faces lifted and slid by up to 0.95 ε each, about 24,000 grown certificates covered a common run. All those I could measure stayed within the bound in NOTE 5. More cells do not widen it.
2. **Holds.** Holes, reflex corners, self-touching faces, spikes that re-enter the rectangle, and two vertices stored at one point gave no wrong certificate.
3. **Holds.** A second shared vertex, keyed before or after V: about 93,000 queries with a common run, none certified. A tie was covered only by the PR's row.
4. **Holds.** My oracle uses exact rationals: convex and jagged polygons, angles 1e-9 to 1.5 rad, sizes up to 10 m, at both ε. Of about 1.15 million queries, about 190,000 had a common run in both cells, and none certified. With grown pairs certified unread, the same oracle caught 10,674 in one 70,000-query set.
5. **Holds.** On every pair `to_vertex` certified in the fast set I also asked `shown_to_cross`: no conflicts, but only 2 such pairs. The stronger reason is the argument: a crossing must clear the band (10 ε), and the concession is a few ε at most.
6. **Holds.** Non-finite places return `None` (by inspection). Frames up to 1 km from the vertex at 1e-9, and 30 m at 1e-12, gave no fault.
7. **Cheap.**
   - In topo's fast set the hook ran at 4,572 splits and certified 2. Most returned at once because the faces share an edge.
   - Outside the new rows, about 190 grown pairs were built.
   - It added about 14 ms in total, against 149 ms for the pairs' own readings.
   - Worst case seen: `a_poked_crowns_crossing_faces_are_never_read_embedded` builds 70 grown pairs, none certify, and it costs 1.7 times the pairs' own readings.
   - Cost grows with the number of shared vertices.
8. **Holds,** by inspection: same order, same early exits.
9. **Rows.**

| Break | Goes red |
|---|---|
| growing off | the first new row, and the slow row with the refusal the body quotes |
| certified unread | the other three new rows |
| boundary not read afresh | the second-thing row |
| corner's place unread | the come-back row |
| `alone` weakened | nothing |
| shared-edge check off | nothing, as the body says |

10. See MINOR 1 to 4 and NOTE 5 and 6.

The fast set passes at the default ε, 1e-12 and 1e-6: 6,020 tests each, one of them mine. `work.py lint` is clean.

## Ratings

- **Idiom and structure: 4.** `on_grown` is a clean extraction and the hook is small; `vertex_rect` half-duplicates `strip_rect`.
- **Test quality: 3.** The rows carry their own geometry and four breaks go red, but one new condition is unguarded and an older row was disarmed.
- **Honesty of docs and comments: 4.** The body is candid about limits and what was not run; MINOR 3 and 4 are untrue as written.

## Style

- **Q4, matters most:** MINOR 1. Other rows that say "red where a routed pair ..." may be disarmed the same way. I checked only this one. Sure for this row, unsure for others.
- **Q1:** `vertex_rect` and `strip_rect` (`injective.rs:2741`, `:2758`) both hull a rectangle with chart points, with two spellings of "certified and finite". Sure.
- **Q1:** `Rect` is introduced at `:2736`, but `strip_rect`, `Piece::rect` and `Piece::grown` still spell the tuple out. Sure.
- **Q1:** `to_vertex_rows.rs` has its own `Face`, `dot`, `along` and common-line code beside the same in `cut_corner_rows.rs`. Likely one of several across `presentation_rows`.
- **Q2:** `to_vertex` has about 40 lines of doc for 15 of code, and the untrue sentence sits in it. Likely.
- **Q3:** MINOR 2.
- **Q5:** MINOR 4.
- **Q6:** the uncovered cases have no follow-up row. Likely. The 59-test table has no register that retakes it, though nothing computes with it.
- **Q7:** the walk now asks `strip`, then the cells, then `to_vertex`, in two places. One "grown readings" step might read better. Unsure.
- **Q8:** the same two-line timing comment is pasted twice in `.config/nextest.toml`. The file already does this elsewhere. Sure.

## Not checked

- `sweep` (this PR adds no rows there), the gate branch, and the 59-test measurement.
- The freed bodies' exact-geometry check.
- Clippy, rustdoc, the slow sets beyond the two corner rows, and topo at `Interval` beyond its fast rows.
- Curved edges on plane faces under growth, which my oracle does not draw.
- My own body-level crossing solids; my crossings were asked pair by pair.
- The base commit: nothing was red without a mutant, except one restriction-count row that my logging tripped. It passes without the logging.
