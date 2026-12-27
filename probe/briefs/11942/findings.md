# PR 11942: findings and decisions

One review (single, FULL) of e5a14f4174f. No MAJOR. The report is whole below; the decisions come first.

| finding | decision |
|---|---|
| MINOR 1, no row holds that `step` keeps an in-band reading | TAKEN: the reviewer's row 6e02b20adac goes in, red under the mutant at three ε |
| MINOR 2, "right" and "last bits" | TAKEN: "right to within the band", and the derivative's choice between two tied places, in the body and at the site |
| NOTE 3, `meets` at an edge serves nothing and keeps boxes open | on `a-links-least-is-asked-of-an-edge-alone`, with the counts: that row takes the vertex's part out of an edge's path, and no document's leaves change by it today |
| NOTE 4, "invalid whatever the box" | TAKEN: the comment says 0/0 is invalid, and why ±infinity clamped to an end is no loss, since both ends are read |
| NOTE 5, the readings at places that are none are gone | TAKEN: one sentence in the body |
| NOTE 6, a vertex's link | TAKEN: a line on `a-links-least-is-asked-of-an-edge-alone`; the promise's doc sentence says "an edge's link" |
| NOTE 7, the general limit | TAKEN: one sentence in the body, with the blade outside the corner |
| Style, the 60-line proof | TAKEN: shortened, its exception (`counted`'s hole at a vertex) stated, each premise linked to the function that keeps it |
| Style, `least_along`'s length | to the same row, as its case |
| Style, two spellings in `Link` and `Round` | to the same row |
| Style, the eight-line comment at `meets` | TAKEN: cut to what the guard needs |
| Style, the two rows that cannot fail | the level row asserts that no pose refuses if that is true of it; the search keeps no floor or cap on what it saw (implementer discipline, 8), its two fixed poses are the witness |
| Style, the promise that fails at a vertex | with NOTE 6 |

No second review. The orchestrator reads the delta.


---

# Review of PR 11942 at e5a14f4174f

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. I found no member outside a settled box. One row is missing (MINOR 1, written and committed in my worktree), and three sentences of the body or comments claim more than holds.

## MAJOR
None.

## MINOR

**1. No row of the PR's file goes red when `step` drops readings in band.** DEMONSTRATED, `sure` for those rows, `unsure` for the rest of the suites.
- The mutant is `settled` always true in `Link::lowest_on` (`crates/topo/src/link.rs`). All ten rows of `a_links_least_covers_a_root_its_box_gives_no_place` stay green at 1e-9, 1e-6 and 1.37e-12.
- The guard matters. Under the mutant 41 refusals in 1,529 boxes carried nothing open, and two of the settled boxes held a member that refuses at `f64`. The sharp document changed from 24 leaves certified and 1 refused to 13 and 0.
- No answer went wrong under it, because the least still encloses. What is lost is the "nothing left open" half of a certificate.
- I wrote a row, `a_least_read_in_band_leaves_what_was_open`. It is green at the head and red under the mutant at all three ε. It is commit 6e02b20adac in `/home/user/rv-11942`.
- I did not run the topo lib tests or editor-core's other gap rows against the mutant.

**2. "The answer is right there" and "Last bits" are too strong.** DEMONSTRATED, `sure`.
- Of 1,671 `f64` answers that go from open to settled in my draw, 149 differ from an exact oracle by more than 1e-13, by up to about ε. 191 have the other sign, all but one of them within 1e-9 of contact.
- All those I looked at are in or beside the zero band, where a point reads `+d` by design. Main gives the same numbers: the greatest move from main is 8.9e-16.
- So no answer changed. What changed is that these no longer have anything open beside them. The body should say "right to within the band".
- The body gives last bits for values only. Reading the end as `x1` can also change which of two tied places is taken, so a dual's derivative jumps by O(1). One nearly level segment reads 0.28 where main reads 0.68.
- That happened in 4 to 18 readings per run of 12,000 to 30,000 segments. At segments more than 1e-4 from the surface, every derivative I read lay between the two one-sided ones. So it is allowed, but not disclosed.

## NOTE

**3. At an edge, `meets` serves nothing, and keeps about a quarter to a half of the open boxes open.** DEMONSTRATED, `sure`.
- An edge's link has two planes and one line, so `quadratics` is empty and `met_at` is never asked.
- With `meets` always `None`, the PR's own search at effort 4 leaves 39 and 40 of 360 `Interval` boxes open, against 80 and 78. The `Sym` part does not move.
- No member missed: 6,528 members under settled boxes in my hunt. None of my nine documents changed its leaf counts.
- That mutant (claim 8) is therefore green on the ten rows. It can only cost a vertex's link.
- This belongs on `a-links-least-is-asked-of-an-edge-alone`, or is a small gain here: ask `meets` only where a tie could be pruned.

**4. "The margin is invalid whatever the box" does not hold at a point.** DEMONSTRATED, `sure`.
- For a segment level with a plane the quotient is ±∞. Main clamps it to an end and reads a real distance there, for example an `OffsetTie` of 4.09e-9.
- Only 0/0, a ray's case, is invalid. The comment at `meets`, "a distance there is no reading", is the same slip.

**5. "Any reading in band keeps the whole record, as before" holds, except that the readings at places that are none are gone.** DEMONSTRATED, `sure`.
- The kept record equals the record with the step switched off, in the same order, at every open or refused segment drawn.
- Against main's `meets`, the first escalation can differ, mostly at segments of no length or along the edge. The one that goes decides nothing at an edge, so the drive loses no split it needs.
- I drew this at points only, not over boxes.

**6. At a vertex's link a settled box can hold a member that is left open.** DEMONSTRATED, `sure`.
- 29 of 2,082 members under settled boxes. In the six I looked at, the segments were a few ε long and what was in band was `OffsetTie`. All values were inside the box.
- No gap asks a vertex's link. At an edge I found none in about 27,000 such members, 4,944 of them aimed at ends in band.
- Worth a line on the same tracker row.

**7. "What is refused is where its assertion meets its bound" is true of that document only.** DEMONSTRATED, `sure`.
- A blade outside the block's corner refuses 13 leaves. 8 of them stand away from the bound, where the segment's end lies in band of a face's plane carried past the edge (`LinkRead::Wedge` and `OffsetTie`).
- The body does scope its sentence to the document. The general limit is not said.

## The claims

1. **The least encloses every member's.** Not falsified. My oracle is geometry alone: 64 samples, a zoom, and the exact candidates of planes, ties, rays and apex.
   - The links were convex, reflex, near-flat and near-right edges and turned blocks; the segments crossed, touched, or cut the corner. Half-widths ran from 1e-9 to 1e-2, with 8 members a box.
   - Edge, `Interval`: about 285,700 members under 35,300 settled boxes.
   - Edge, `Sym<Interval>`: about 9,300 members under 1,160 settled boxes, 740 of those boxes with the body moving (a corner, or a linear map and a shift).
   - Vertex, `Interval`: about 19,000 members. My `Sym` vertex run timed out.
   - None is outside. In contact I allowed 2e-9, and the greatest excess there is 9.7e-10.
   - By reading, `past_lost_roots`' argument is sound for an edge's link.
   - A body moving at plain `Interval` mostly does not build in the fixture, so that case is thin (182 settled boxes).
2. **What the record no longer tells.** The one production caller is `link_reads` in `crates/editor-core/src/eval/measure.rs`, for a gap of two edges. It returns the number alone. The number then goes to `finite`, and to an assertion or the quieting rule, each with readings of its own. Nothing branches on side, wedge or contact. By inspection, `likely`.
3. **`meets` answering `None`.** Nothing is pruned wrongly: at an edge there is nothing to prune, and at a vertex I found no wrong value. I drew level, along the edge, in a plane, of no length, and nearly level by 1e-17 to 1e-6.
4. **The turns at `f64`.** See MINOR 2. No value moved but by last bits, and nothing outside the gap reads this function.
5. **`x1` at the parameter 1.** Fine. Both ends are always candidates of their own. An interval that only reaches 1 keeps the wider place, which is still an enclosure.
6. **The kept record.** See NOTE 5.
7. **The document.** Nine documents, driven with a budget of 128: the PR's own, two bounds, square, obtuse, sharp and reflex blocks, leans of 1/1000 and 2/1000 of a turn, a tie for some members only (at least and at most), one outside the corner, and one of two axes.
   - Eight drives end. The two-axis one runs out at 68 certified, against 53 with main's behaviour.
   - Of about 20,000 members of certified leaves, 139 lie on the wrong side of the bound, and every one I listed is by less than 1e-9, inside the assertion's own zero band.
   - The PR's document gives 26 certified and 5 refused, as claimed.
8. **Mutants**, on the PR's rows at the three ε, one seed. The result is the same at each ε:

| mutant | red rows |
|---|---|
| `past_lost_roots` hands back `least` | 6 |
| lost ties forgotten | 4 |
| lost nearest points forgotten | 2 |
| `step` drops whatever was read | **0** (MINOR 1) |
| `meets` always `None` | **0** (NOTE 3) |
| the end back to the sum | 1 |
| no step | 5 |
| `meets` as on main | 4 |

With `past_lost_roots` handing back `least`, the PR's document certifies its whole box in one leaf, falsely. So the bound does now stand alone behind the certificate, and that document's row and the search guard it.

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. The two that matter most come first.

- **Q2, `likely`.** `past_lost_roots`' doc comment is a proof of some 60 lines, and a certificate now rests on it. Nothing in the code ties the two: `LEAST_OF_EVERY_MEMBER` is a string that `step` discards. Its premises are kept in other places: "an end is always read" in `ts`, "no kink is lost uncounted" in `counted`, `tied` and `seams`. An open row already says that `counted` has a hole at a vertex, and the new paragraph says "every place that the box loses" without that exception.
- **Q7 and Q8, `sure`.** `least_along` is over 500 lines, and most of it serves a vertex's link that no gap asks. This PR adds a comment and a branch to `meets`, which at an edge does nothing. `a-links-least-is-asked-of-an-edge-alone` is the cure, and its case is stronger now.
- **Q1, `likely`.** `Link::lowest_on` and `Round::lowest_on` now answer a lost root in two ways, and spell the end of the segment in two ways. The body discloses it and no row holds it. It is harmless today, since `Round` reads both ends beside it.
- **Q2, `likely`.** "`None` too where that point has no place…" at `meets` runs eight lines for a two-line guard, and half of it repeats `past_lost_roots`' argument.
- **Q3, `likely`.** `a_segment_level_with_a_piece_reads_its_least` compares `lowest_on` with `Link::offset`, the same reader, so it cannot see MINOR 2. It also counts refusals and only prints them: if all refused, it would pass.
- **Q3, `likely`.** `a_least_with_nothing_on_the_record_is_every_members` prints its count of open boxes and never bounds it. A change that left every box open would be green there. `a_box_that_loses_a_place…` covers two fixed poses.
- **Q5, `likely`.** "Its record is empty where it read nothing in band" is a promise about members too, by the next sentence. It fails at a vertex's link (NOTE 6), and nothing says so.
- **Q4, `sure`.** `at_f64_no_decision_is_asked_for_a_tangent` now reads the private `least_along`. That is right, and it says why.
- **Q6, `unsure`.** `a-window-at-an-edges-end…` cites line numbers beside names, which the discipline allows. By reading, its account of `read_boundary` and `held_to` matches the code. I did not run it.

## What I ran, and what I only read
- **Ran:** the ten rows at three ε, eight mutants, the hunts, the comparison with main's behaviour (switched on by a patch in this tree, not a build of main), nine documents, and `work.py lint` (clean).
- **Only read:** the figures of `a-corner-typed-in-rounded-coordinates…`, the hosted runs, the gates, clippy, and the two runs that the body calls not yet run. There were no comments on the PR when I looked.
- **Two weak spots in my own work:** the oracle was improved partway (an early version was too high at features of 1e-8, which could only hide a miss there), and the documents were driven at ε 1e-9 only.
- **Kept, nothing pushed:** `/home/user/rv-11942`, commits 6e02b20adac (the row) and 5bdc4843741 (the probes and the mutant patch, under `probe/review-11942/`). I removed my target directory.
