# Fix pass: PR 10435, which way a planar loop turns

Both reviews of `518a6847c02` are in: APPROVE-WITH-FIXES twice. **Neither had a loop read the wrong way**, and both hold the proof off a point and the proof off the area. The reports are `reports/PR-10435-A.md` and `reports/PR-10435-B.md` beside this file; findings are cited below as A1, B1 and so on. Your hold on pushes is lifted. The rules of `implementer-common.md` stand.

Order: the fixes on your head, then main merged in, then the whole list, then the body. Answer each item in your report as done, done otherwise (say how), or not done (say why).

## The code

1. **The merge takes the one certain outline (A1, B1).** Main returned the unique positive loop, whatever else it had read. The verdicts come in main's order again: one positive; several positive; none positive and some loop unread; none positive and one not wound; all negative. The sentence "since it may be the outline" holds for the third alone. Take one of the two reviewers' rows, and add the case of no positive loop beside an unread one.
2. **The area is asked first (A4).** `turn_about` believes a point at once only where `area_past` holds, and that is the whole of `turn_of_area`. So no point read before the area can answer, and the attempts before it cost time for nothing. Ask the area; then search for points, which all have to agree; then refuse. That looks like three attempts and no scratch carried from one attempt to the next (A, style 5): one search that takes its steps inside itself. If it is less simple than this in the code, say what stands in the way. The module's steps, `LOOKED_FIRST`'s doc and the body's "the first point beside an edge read 50,836" go with it.
3. **A curve is sampled once (B5, and B's style Q1 on three sampling loops).** `scratch_distance`, `scratch_wound` and `breadth` each evaluate 17 points of a curve for every pair of edges, which looks like the reason that 402 spline edges cost 36 s where 402 straight ones cost 0.5 s (dev build). Sample each curved side once for the region. Then give the release figure for a loop of 400 one-span splines that nothing reads. Past a few seconds, say where the rest goes.
4. **One door for the refusal's words (B7, B8, A's style 3 and 4).**
   - The merge, the chord joiner, the split and the section drop `crosses`, and tell the user to move two edges apart where the loop crosses itself. The Boolean calls that its own defect. Every door says which of the two it is.
   - The subject is spelled four times and the ending comes three ways. One place, which every door quotes.
   - Where the two edges stand clearly apart (the search missed the point), the diagnostic must not say that they are too near, nor the recourse ask to move them apart. Say what is true there.
5. **A curved edge's run closes (A8, B10).** `beside` takes a curved edge's ends from its carrier and a chord's from the vertices, and `sides_of` skips a null edge. Either the chain that the angle is summed over closes by construction, or the code says why the gaps cannot move the sum by half a turn, with a number. Say also why an edge left out may lie nearer than ε to a point believed: both its runs are the one edge, and move together.
6. **A closed edge alone (B4).** An ellipse up to 2.8ε wide is refused although its centre stands 1.4ε off, since an edge does not see its own far side. If item 3's samples make that easy, fix it; else it goes to the row of item 8.

## The rows

7. **Three guards that nothing holds (A5, B6):** the `π·ε²` for an edge left out; the disc's area in `turn_said`; how many edges are looked from. A row for each, shown to go red on its mutant. `turn_said` compares with `2·ε²` where a disc's doubled area is `2π·ε²`: use the disc's, or say why not.
8. **What the search misses gets a tracker row, and a *Not yet* in DESIGN (A2, A3, B2, B3, B4).** `the-search-for-a-loops-point-misses-pockets-and-moves-with-the-first-edge`, P2, cost M, on SCALAR. P2 and not the default P1, with this reason in the row: main refuses every one of these loops too; the sketch refuses their like before the reader sees them (A9); no public body is known that reaches it. The row holds:
   - the shapes with their figures (A's table, B's table), and that the reading moves with the edge a loop starts from and with the way it is run;
   - **a search that misses nothing, for lines and arcs.** Where some point stands ε or more off every edge, moving it towards its nearest edge point gives one that stands exactly ε off that edge, or off a corner that points inwards, and no nearer to the others. So look only along each edge's own line offset by ε, and along the arc of radius ε about each such corner. Another edge shuts out the part of that line which lies within ε of it, and that part is known in closed form (a stadium is convex, so of a line it is one interval). A stretch that no edge shuts out is a point; none left on any line or arc is proof that there is none. It costs the square of the edges with no tuned constant, and does not depend on where the loop starts. Offset by a little more than ε, so that the certified reading passes. A spline has no such form and keeps today's search. **This is a sketch of mine: check it, and write in the row what you find wrong with it. Do not build it here.**
   - One row in the test file that pins today's refusal of one such shape, and names the tracker row, so that whoever builds the search finds it. The other red rows of the reviewers are cited from their branches.
9. **The figure 46 of 5,291, farthest 1.10ε, comes out** of the body and of the unit's row: it holds of the shapes drawn and not of loops. Either a committed row takes a figure, or the text claims none. The same for the body's other counts that came from an instrument outside the diff: say that they were taken once, at which commit, or leave them out.
10. **The premise** (each loop is run once; your two gaps): a tracker row, P3, saying which caller might hand over what, and what the reader then says.

## The words

11. The module's header argues the converse for a third of its length, and four of its sentences are off. Shorten it and mend them:
    - the region left after a bridge edge is dropped may have a hole, and its medial axis is then no tree (B9);
    - where the axis branches, the moved loop crosses itself, with no point left that it winds round the old way (your own);
    - "its points" are all points of the loop, not its corners: an edge may bend. Moving three corners alone cannot turn over the triangle of side 3.4ε (A7);
    - a refused loop is not always "thinner than 2ε in the mean" (B4).
12. `LoopTurnUnread::crosses` is also set where two points disagree (B, style). DESIGN's sentence on the area's threshold leaves out the edges dropped (B11): say it, or drop the formula, since the text is there for the principle.
13. Stale prose: `chord_join.rs:4070`, `validate.rs:1686`, and what else still names the mean width or `RingRun`'s old question. `docs/K-REPORT.md` is a record of a run: leave it.
14. `BooleanDecision::LoopTurn` carries keys of the body that the operation works on: one sentence in its doc says so, and what a caller can do with them (A, style 9).
15. One fixture builds a `LoopTurnUnread` for the tests; four files build it by hand (B, style).

## Ruled

- **Check 6 calls an inverted thin loop a defect where main passed it (A6). It stands.** The implementer's brief said that it may not, and the brief was wrong: the turn is proved there, and a loop proved to run the wrong way is a defect whatever its width. The body lists it under "Where it departs from the brief", with that reason.
- The step off an edge in place of the ray stands.

## Then

16. **Merge main.** Conflicts are expected in `edit_refusal_recourse.rs`, `verbs_shell.rs`, `boolean/join.rs`, `merge_faces.rs`, `rim_dim_boolean_twins.rs`, `rim_dim_review_probes.rs` and `docs/predicate-dimension-audit.md`. Your ledger row F63 takes the next free number: main has one of that name. `Decide::sign_within` now takes `impl Into<Against>`, and a claim against a bound is read by `decide_bound`; neither should touch the reader.
17. **The list** of `implementer-common.md`, the six checks outside a touched crate's fast set among them, on the merged head, at three ε where it says so. Eight slow `revalue` rows are red on main, all of them on `ContactRead::Crossing` (`work/embedsmooth/revalue-declared-tangency-reads-a-contacts-touch-that-does-not-re-value.md`): any other name in their lists is yours. No hosted run is waited for. Build one large test binary at a time if memory is short.
18. **The body**, rewritten in place for what the PR now is. Then push, report to `@parent`, and hold.
