# Blind coding, 11050

"exec" is demonstrated by execution; "insp" is by inspection. A's own labels B1 to B4 are A's minors, not reviewer B.

## 1. Bilateral

| # | A's label | B's label | Finding | Class | Severity A / B | Demonstrated A / B |
|---|---|---|---|---|---|---|
| 1 | A1 | MAJOR 1 | An edge ending on a creased spline's interior knot is refused in both orders, where main answers every draw (`strayed`, and the walk's stop at 10 ε). B adds a smooth nine-point circle with doubled knots | code | MAJOR / MAJOR | exec / exec |
| 2 | B4 | MAJOR 1 ("The body"), claim "Main refuses the newly refused pairs in the other order" | The body understates the over-refusal; "main refuses each of the 11 in the other order" holds for its own draw only | doc-or-claim | MINOR / NOTE | exec / exec |
| 3 | B2 | MINOR 2 (charge) | The charge for a member's place (`answers_for`) can be removed with no row going red; the ring row stays green | test-gap | MINOR / MINOR | exec / exec |
| 4 | "Each part put back" (joint wild row) | MINOR 2 (wild row) | The wild-polish row is red only when `strayed` and the both-points rule are undone together, which the body does not say | doc-or-claim | NOTE / MINOR | exec / exec |
| 5 | N2 | MINOR 2 (pieces-hold-no-meeting) | The proof "the pieces hold no meeting" has no row | test-gap | NOTE / MINOR | exec / exec |
| 6 | N3 | MINOR 4 | The drum document row (about 28 s) is green with and without the cure, so it pins nothing here | test-gap | NOTE / MINOR | insp / insp |
| 7 | N4 | NOTE 4 | Closed boxes have members that give the same answer but leave a reading open; main does it too | code | NOTE / NOTE | exec / exec |
| 8 | claim "Proof in `strayed`" | NOTE 2 | Confirmation, no defect: the bend term and the `2·span` term hold | none fits | NOTE / NOTE | insp / insp |
| 9 | claim "`offer` asks one point" | NOTE 3 | Confirmation, no defect: a solved point's enclosure covers its members | none fits | NOTE / NOTE | insp / insp |
| 10 | Style 1 | S3 | The walk's module docs do not mention the finer cut or the `OneStretch` refusal | doc-or-claim | style / style | insp / insp |
| 11 | Style 2 | S13 | Unwrapped doc lines at `ring` and at the head of `polish.rs` | style | style / style | insp / insp |
| 12 | Style 3 | S9 | `Along::beside` and `Along::strays` spell one bound twice | style | style / style | insp / insp |
| 13 | Style 4 | S2 | `WindowBound.strays` is set to ∞ and overwritten by hand in `walk::window` and `Polish::closest`; nothing enforces it | contract-API | style / style | insp / insp |
| 14 | Style 5, Ratings | S7 | `one_member` infers the scalar's kind from whether a hull is finite | style | style / style | insp / insp |
| 15 | Style 6 (second half) | S8 | `window_span` is computed again in `strayed` (B adds the pair's gap, and `strays` for point scalars) | style | style / style | insp / insp |

## 2. Unilateral

### A only

| # | A's label | B's label | Finding | Class | Severity A / B | Demonstrated A / B |
|---|---|---|---|---|---|---|
| 16 | A2 | - | A box joins two span ends that a member keeps apart, and certifies (`joined_to_ends`, `run_joins`). **On main too, identically** | code | MAJOR / - | exec / - |
| 17 | B1 | - | `strayed` can answer over an undecided reading of the pieces (injected polish only; no pose reaches it) | code | MINOR / - | exec / - |
| 18 | B3 | - | The wild-polish row has no floor on how many readings answer: 0 of 400 did at Δ = 1e-2 | test-gap | MINOR / - | exec / - |
| 19 | N1 | - | `first_unanswered` asks a held refusal of the seat without the charge; possible box hole | code | NOTE / - | insp / - |
| 20 | N5 | - | Seven tangent-family readings changed to or from refusal at the band's edge; not traced | code | NOTE / - | exec / - |
| 21 | Style 6 (first half) | - | `read_polished`'s loop reads the same pair twice when nothing was snapped | style | style / - | insp / - |
| 22 | Style 7 | - | The refusal text "a residual the band cannot meter" is odd for a strayed pair | style | style / - | insp / - |

### B only

| # | A's label | B's label | Finding | Class | Severity A / B | Demonstrated A / B |
|---|---|---|---|---|---|---|
| 23 | - | MINOR 1 | A pair that does not move can never close over a box, however fine the cut; main closes it | code | - / MINOR | - / exec |
| 24 | - | MINOR 2 (dropped refusal) | The refusal of a strayed pair at the band's size can be dropped with every row green, and 159 of 8,000 folds then lose a crossing | test-gap | - / MINOR | - / exec |
| 25 | - | MINOR 2 (no finer cut) | The finer cut can be removed with no row going red (A's run disagrees: contradiction 4) | test-gap | - / MINOR | - / exec |
| 26 | - | MINOR 2 (own gap) | The pair's own gap can be left out of the bound with no row going red | test-gap | - / MINOR | - / exec |
| 27 | - | MINOR 2 (halving order) | Main's halving order can be put back with no row going red | test-gap | - / MINOR | - / exec |
| 28 | - | MINOR 3, Departures | The body says no wrong answer is known from the walk's own steps, but main loses 138 of 16,000 folds; no row for it, and the tracker row is stale | doc-or-claim | - / MINOR | - / exec |
| 29 | - | MINOR 5 | A refusal can list fewer meetings than main's, and `arc_pair_meets` reads an empty list as "does not meet" | code | - / MINOR | - / exec at `meet`; callers insp |
| 30 | - | NOTE 1 | A meeting inside both spans, exactly at a crease, is refused. **On main too** | code | - / NOTE | - / exec |
| 31 | - | claim "Ordinary boxes close as before" | 81 of 13,477 boxes that main closes stay open, 73 of them with members that agree | code | - / NOTE | - / exec |
| 32 | - | S1 | `strays` and `strayed` are two ideas under one name | style | - / style | - / insp |
| 33 | - | S4, Ratings | `Found::strayed` is a second refusal channel beside `held`, joined by hand | style | - / style | - / insp |
| 34 | - | S5 | `Seat` nearly repeats `Pair` | style | - / style | - / insp |
| 35 | - | S6 | `answers_for` asks the ring's question a second time | style | - / style | - / insp |
| 36 | - | S10 | The loop over two `&dyn Fn` closures in `read_polished` is awkward | style | - / style | - / insp |
| 37 | - | S11 | `docs/predicate-dimension-audit.md` F35 leaves out the both-points rule and the charge | doc-or-claim | - / style | - / insp |
| 38 | - | S12 | The new rule has no clause on geom-brep's README (unsure) | doc-or-claim | - / style | - / insp |

## 3. Counts

- Bilateral: 15. By severity A / B: MAJOR/MAJOR 1, MINOR/MINOR 1, MINOR/NOTE 1, NOTE/MINOR 3, NOTE/NOTE 3 (two of them, #8 and #9, are confirmations and not defects), style/style 6.
- Unilateral to A: 7.
  - Demonstrated 4: MAJOR 1, MINOR 2, NOTE 1.
  - Not demonstrated 3: NOTE 1, style 2.
- Unilateral to B: 16.
  - Demonstrated 9: MAJOR 0, MINOR 7, NOTE 2.
  - Not demonstrated 7: style 7.
- Total: 38 rows. B's MINOR 2 is one finding in B's report and seven rows here (#3, #4, #5, #24 to #27), so B's unilateral MINORs come from four of B's headings.

## 4. Tally candidates

One.

- **#16 (A2), raised by A only. Class code, demonstrated by a red row. It exists on the base branch too:** A says main has it identically and that it is not this PR's code.

The only other MAJOR in either report is #1, which is bilateral. B raised no unilateral MAJOR.

## 5. Contradictions on a fact

1. **Main's loss on folds.** A: not reproduced; 32,000 refusals and 0 losses on both main and head. B: `second_fold 1e-9 0 8000` loses 138 of 16,000 on main and 0 at the head.
2. **What the body says.** A: it now admits over-refusal on creased splines, the uncovered charge, and main's loss with the walk's own steps. B: it does not mention the creased refusals, and it says no wrong answer is known from the walk's own steps. A says that the body changed at 18:04Z during the review, so B may have read the earlier text; B does not say which it read.
3. **Rows red with `strayed` off.** A: `a_pair_snapped_to_an_end_elsewhere…` and `a_corner_past_a_polished_pair…`. B: the first only.
4. **Rows red with no finer cut.** A: `two_spans_of_one_net_are_read_alike_over_enclosures`. B: none. A ran 562 rows and B 222 or 91, and B's column is headed "rows of the PR", which may explain it.
5. **Whether a closed box can have a member that refuses at the head.** B: held, 0 refusing in 17,649 closed boxes, "no wrong certificate over a box". A: one such box (#16). The draws differ, so B's is a failure to find it and not a disproof.
6. **Callers that read a refusal's `found`.** A: held by inspection. B: the list can be shorter than main's, and one caller answers "does not meet" on an empty one (#29). Neither drove a body.

Differences that are not contradictions of fact:
- Finer cutting as the repair of #1. A cut to 2.5 ε and recovered 600 of 628 lines, 444 of 712 circles and 218 of 660 ellipses ("not the fix"). B cut to an eighth and answered 97.7 to 98.6 % ("not a full cure", but "the likely repair is small"). The depths differ.
- `strayed`'s soundness. Both hold the proof sound (#8), and B found no pair wrongly taken. A's #17 is about undecided readings under an injected polish.
- `Seat` and `answers_for`: A calls them clean, B faults both (#34, #35).

## 6. Doubtful calls

- #2: B puts this inside MAJOR 1 and marks the claim broken, with no severity of its own; read as NOTE. A's further point, that "13 of the 16 are one family" misleads, is folded in.
- #4: A says it under the mutant table with no severity; read as NOTE. A's "joint wild row" is taken to be B's `a_wild_polished_place…`, as both call it slow and red under the same double mutant.
- #4 / #18: same row, two defects (what turns it red; no floor on answers). B never mentions the floor.
- #8, #9: B lists them as notes, so they get rows, though they report no fault. A's side is a claim-table entry, read as NOTE. Without them, bilateral is 13.
- #15 / #21: A's one bullet is split, since B raises only the `window_span` half.
- #16: B's box claim covers the ground but never mentions the end join, so it stays unilateral.
- #20: B also reports seven flagged readings, but those are suspected losses flagged on both sides, not changes between them. Kept apart.
- #21 / #36: the same loop, but A's point is a repeated reading and B's is its form. Merging would give one bilateral, style / style.
- #25: A ran the same mutant and saw a row go red, so A did not raise the gap. Kept unilateral, with the contradiction listed.
- #28: A mentions main's loss, but as something the body admits and A could not reproduce, not as a fault. Counting that as raised would make it bilateral, NOTE / MINOR.
- #29: A looked at the same callers and passed them, so A did not raise it.
- #30: B gives no label for how it was shown; read as exec because it reports what both sides return.
- #31: B's claim table says "roughly", with no severity; read as NOTE. It may overlap #23 in part, as B does not say how many of the 81 are still pairs.
