# Review of PR 10817 at `57b00f41a389688237a442cd5fce57300ff7ded6`

**Verdict: APPROVE-WITH-FIXES.** No side of a non-crossing loop was read wrong. Fix 1 before the merge. 2 and 3 are regressions from main that need a fix or a corrected claim. 4 is test teeth.

Rows: branch `scalar/review-branch` (<commit>), `crates/topo/src/spline_trim/side_review_rows.rs`. Three rows there are red at the head on purpose: findings 1, 2 and 3.

## Findings

**1. MINOR, fix before merge, DEMONSTRATED, sure. The cap picks an answer.** `side.rs:915-949` (`side_at`). When the counter runs out while the reader is testing a point that winds otherwise, `shown` returns `Ok(false)`, and the side already found is returned with `ran_out` dropped. A figure of eight of 20,000 segments reads `Crosses`; the same figure with 40,000 reads `Ok(Negative)`. Main reads both `Thin`. Rows: `p_eight_under_the_cap` (green), `p_eight_past_the_cap` (red).
- This breaks `[failure]`, "A cap decides whether there is an answer, never which", and the brief's "No bound on work picks an answer".
- The reach is small, which is why it is not a MAJOR: the first certificate must fit under 65,536 pieces and the second must not. The counter is shared by every point tried on the face, so failed tries lower that threshold. I built no body that does this.

**2. MINOR, DEMONSTRATED, sure. The search misses points that main's reading does not need, so "No miss is known" is false.** A strip 1 m long and 1.9ε wide, each long side one edge, with a 1 cm square room off it (1e7 ε at ε 1e-9). Of 95 places for the room, 40 read `Thin` at ε 1e-9 and 38 at 1e-6. Main's area reader reads all 95 at `f64` and `Interval` (stated chain, isometric tiling). Row: `p_a_room_off_a_strip_is_found`.
- Cause: an edge is looked from at sixteenths of its parameter (`clear_point.rs:200-207`). All the discs in the strip tie, so `refined` moves four arbitrary ones.
- Consequences, by inspection: check 6 passes such a face unread, so a flipped one that main names is no longer named by check 6. With a ring, `loops_bound_a_region` refuses it (`loops.rs:125`). A strip under 2ε should be refused by other checks on a finished body; I did not build one.
- Owed: correct the PR body and the tracker row ("None is known"), and add this shape there. Looking per Bézier piece as well as per edge would find this one.

**3. MINOR, DEMONSTRATED, sure for the reading, unsure for its reach. A single closed edge that crosses itself reads a side set by where the edge starts.** A symmetric figure of eight as one edge, from 20 start places: 10 read `Positive`, 10 `Negative`, none `Crosses`. Main reads the symmetric figure as `Thin`. `beside` looks only at an edge's middle, and the search stops at the first side. Row: `p_one_edge_that_crosses_itself`.
- The docs do say "evidence and no certificate". But a lobe here is half a metre across, not "thinner than the reading", and `loops_bound_a_region` now accepts a loop whose way main left undecided.
- I did not check whether another door refuses such an edge on a body.

**4. MINOR, DEMONSTRATED, sure. Parts of the certificate, on which the answer rests, are held by no row.** Each mutant below left all 43 non-ignored `spline_trim` rows green:
- `stands_clear`'s plain term with no 2ε taken off, or only ε. The search's own `stands` masks it. `p_the_certificate_holds_an_edge_off_the_sheet` goes red under both.
- `closing_off`'s plain term with no 2ε.
- `spot`'s `creased` guard removed.
- `winds_round`'s `seams` tie removed.
- `RanOut` reported as `Thin`: no row requires `RanOut`, and the one row that meets it accepts either.
- With the certificate skipped altogether, one row goes red (`a_segment_that_closes_a_joint_is_held_clear`).

**5. NOTE, by inspection, likely. The proof's premise is not what the kernel holds a vertex to.** The docs say every point `C` is within ε of the sheet. A vertex is held to ε of its edge's end, and the edge to ε of the sheet, so a vertex may be 2ε off. 3ε still covers it on a flat sheet (the worst case is √5 ε), so the result stands there and the sentence does not.

**6. NOTE, sure. The hosted gate says nothing about this head.** The PR is a draft: `gate ok` is green while lint, tests, interval and the slow set are all `skipped`. The body also lists the doc gate, fast sets and slow rows as unfinished, and there is no follow-up comment. Those results are owed before the merge.

**7. NOTE, sure. A refusal's text is stale.** `props/quad_lane.rs:2120-2122` (`L::Way`) tells the user "a loop thinner than the tolerance, or a chart that folds". A fold is no longer a cause; a crossing, a reached cap and a missed point now are. `loops.rs:125` drops the cause with `map_err(|_| ...)`.

## Claims

1. **Proof: held**, with finding 5. I derived it separately: a dangerous `C` has sideways ≤ ε and plain ≤ 3ε, so failing either one is enough. On sheets of radius 5 to 50ε, edges up to ε off, I moved every edge point 0.999ε at the normal line: about 540 faces read per run, 4 runs, none carried over. At radius 3ε nothing read.
2. **Certificate: held.** The ellipse bound is right, and each piece uses one of the two bounds whole. The vertex joins, joint closings and chord length each have a row that reddens. A dual was read only, not run.
3. **Winding: held.** Lattice polygons (rays through vertices, along edges and iso lines) and 150 random bands of a closed channel per run, started anywhere, with holes: all right. Doubly closed charts by inspection and the PR's table row only.
4. **No side read wrong: held for loops that do not cross**, falsified for crossing ones (1, 3). 240 fat faces per run, 4 seeds: affine charts of either hand, wild bicubic ones with folds, rings, both senses. All read, none wrong.
5. **What main reads is still read: falsified** (2).
6. **`Crosses`:** never said falsely in my runs. It misses 1 and 3, and then a side is answered.
7. **Verdicts: not settled across the suites.** 40 cubes topped by random bicubic nets, 3 seeds: each reads its side, and tier 3 names its flip and not the honest face. I did not run lofts, sweeps, blends, cuts or imports against base; the author's count of 993 faces stands alone there.
8. **Fold: held as described, by reading.** The PR's row has `embedded` refuse the folded cube top while `geometric` passes it. Main's `Fold` was an exemption in check 6, so check 6 loses no refusal. But a folded face **with a ring** was refused a volume on main (`Way`), and no longer is on that ground.
9. **Deleted rows: held.** By subject:
   - Tiles, floors, speeds, quartering, budgets, width by quadrature: gone with the code.
   - Lunes, rational arcs, weights, knot domains, far sides, seams, collapsed sides, windings, metres: each has a new row.
   - No replacement found for a thin **wound** band or a chart of **no area**. Both behave; `p_a_thin_wound_band_and_a_chart_of_no_area_read_no_side` holds them.
10. **Cost: linear in the edges.** Debug build, straight edges, reads / refuses: 4 edges 1.7 / 38 ms; 256 edges 64 / 481 ms; 4,096 edges 0.74 / 2.5 s. Not timed beside main.
11. **Rows can fail: in part** (4). `closing`, `joins`, `chord`, `crosses`, the closing's sideways term and the old `restricted` cut all redden.

**The two late edits.** `restricted`: its mutant reddens 20 rows, so it is well held. The rounding charge: `[simple.conditioned]` is read rightly, and the conclusion holds, but for another reason than the row gives. `stored_extent_bound` is not asked of splines (`geom/src/cover/stored.rs:144,173`, `StoredExtent::NONE`). What excludes a 1e7 m triangle is the session box, 1e3 m, at the finish. The row's `admitted` therefore names the wrong bound. A reading made before the finish can still meet such a face; the finish then refuses the body.

## Style
Exercised: Q1 to Q7; Q8 for the topo files only.

- **Matters most. Q1, likely.** There are now two searches for one question: `clear_point` and `loop_winding/turn.rs`'s `Region::search`. The tracker says the first could replace the second, in a dated note on an existing row; no unit is named for it.
- **Matters most. Q3, sure.** The search and the certificate each spell the 2ε rule (`stands`, `past`, and again in `closing_off`), so end-to-end rows cannot tell which one held. That is the class behind finding 4.
- **Q7, likely.** `SideUnread` mixes "undecided at ε" with "the search did not find one": `Thin` says both. The next PR turns `Thin` into a refusal, whose text would then tell a user that a face with a centimetre room is thin.
- **Q2, likely.** `side_at` holds "a side is returned only if the evidence was complete" by the order of two loops and a captured `ran_out`, and no comment says that it can be dropped. Finding 1 lives there.
- **Q5, sure.** `clear_point`'s "what the loops wind round on either side of every edge is what tells a loop that crosses itself" is not so past 256 edges, or for an edge longer than its middle.
- **Q7, unsure.** `best` keeps corner touches among the four to be moved, and `refined` returns a corner unmoved, so corners can use up the moves.
- **Q4, sure.** `quad_lane.rs:2121` (finding 7). I would grep other refusal texts for "folds".
- **Q6, likely.** The face count and the 19 mutants were not taken again after the last edits, and nothing in the tree goes red if they stop being true.

## Executed
- `topo` lib tests at head, debug, one job: the 43 non-ignored `spline_trim` rows, green at ε 1e-9.
- 13 mutants of my own, switched at run time, over those rows; two of them again on my certificate row.
- 11 probe rows. The fuzz and shape rows at ε 1e-9 and 1e-6, 3 or 4 seeds; the two cap rows and the cost row once, at 1e-9.
- Base `topo` lib tests: the room off a strip, and the figure of eight at 20,000 and 40,000.
- `work.py lint`: ok.

**Not executed:** `sweep`, `verbs`, `editor-core` and STEP suites; the ignored rows; ε 1.4e-12; a dual; clippy and the gates; the author's 19 mutants; a recount of the faces.

## Deviations
- Two PRs, and check 6 still passing unread faces: disclosed, scheduled in the row, fine.
- `RingRun` kept for PR 10675: disclosed, fine.
- Old rows replaced: better, apart from the two subjects in claim 9.
- `restricted` changed: disclosed and held by rows.
- Silent: the miss in 2, the cap in 1, and the ringed folded face in claim 8.
