# Fix pass: PR 10104, a run that folds back is known by its edges

The review's report is `briefs/report-pr-10104.md`, its rows are on `scalar/review-folded-run`. Verdict: not mergeable as is. This is what I make of it. The gap is in the unit's brief, which I wrote, and not in how you built it: its three steps left out the operand's own coincident edges, and "same place is decided from keys" missed one place on two keys.

## 1. The rule (finding 1, taken whole)

**One rule for "the same place", asked of every pair of edges on the run, and not a list of the edges one act minted.**

- **A place is a vertex up to what the operation has recorded as one place.** Two vertices are one place where they hold one point key, where a null edge joins them (`NullCopies`), or where the operation's records tie both to one vertex of the other operand: its vertex contacts (`red.contacts.vv()`), and a pierce whose ring the vertex serves (`red.pierce_rings`). `slit_tip_on` already walks these three by hand. Make one reader of them and let it use that.
- **Two straight edges between the same two places are one segment.** Two of them on the run, run opposite ways, bound nothing and are both left out, whoever minted them. The run folds back where one straight edge is left, between the closing chord's two places. `twins` goes if this covers it, and I expect that it does.
- **It stays a reading of records.** No distance is measured here, and nothing is one place because it computes near. If a pose is left whose coincidence no record holds, tell me the pose before you add a measurement: that is the open question of PR 10034.

What this is for: in the review's second row, a lump's end divides each of the slit's two edges. My reading, not checked: both new vertices are then in contact with the lump's one vertex, so the operation has already said that they are one place. Check that first, since the rule rests on it. Say also what records the case where the lump ends in no vertex but an edge of it crosses the slit.

**1c, two collinear edges out and one chord back.** The chord passes a vertex that no record puts on it. Main refuses the one op that reaches it (`LineWedges`). It may stay a refusal. Find out whether the chord should have been divided there, or whether some record does hold it, and say which on a row of the tracker. What it must not do is answer `JoinDesync` with words that are false.

**How to know that you are done.** Both of the review's rows, taken onto your branch, in every op, both orders and both poses. The review's fuzz, 1722 ops of slit slabs against touching lumps: main and the head give the same answer on every op that main builds. I am asking the reviewer to push it. Widen it once beyond what it has: a slit with a lump's end inside each half, a slit crossed square by a lump's edge, and two slits end to end. State the count.

## 2. Rows (finding 2, taken)

A row that goes red for each: a Zero that does not fold back (its refusal); a folded run on a wall; two edges that run the *same* way between the same two places; an edge left over whose ends are not the chord's; the order of the two records, the tie before the slit. Where the new rule makes a mutant pointless, say so. If no body reaches the wall lane, say what you tried, and plant one.

## 3. Texts (findings 3 and 5, taken)

- The two docs and the refusal's words say only what is true once the rule is in. The refusal names what the kernel knows: that the run's area reads as nothing and that no record says it goes back along its chord.
- The wall's argument holds within ε, not exactly. Write it so, and say what a short ruling with a tilted plane does.

## 4. What cannot run (finding 4, and the note on `SliverLane`)

`FoldedWall` reaches neither `resolve` nor `curve_order`. Shape the type so that the arm does not exist, and `SliverLane` goes with it if they carry one fact. The arm `chord == (to, from)` goes.

## 5. Style

- The walk from `h1` to `h2` with its two desync texts, written in `folds_back`, `folded_order`, `chart_island_winding` and `IslandReading::closed_by`: one helper, in this PR if it is small.
- `ring_run_ccw` and `tie_winding` get names that say what they answer. The citations are swept with them.
- The list in `loop_winding.rs`'s module doc is mended.
- The old names in the two tracker rows are corrected in place.
- A curved edge left over takes the area path: one line on the unit's row, or a row of its own if you can name a body.
- "Does not occur" is a count over suites. Where the body or a doc uses it as the reason for a choice, say instead what happens if it does occur.

## Runs

Your count over `topo` and `sweep` again at the three ε, since the rule is wider: every run that reads Zero, and every definite run, which must still be none. Then the list for the merge: the fast sets of the crates that depend on `topo`, the parity rows with a Boolean in them, the tilted cut, clippy, gates, doc gate. Merge main first: it holds PR 10097, so the parity rows are green there, and only `loft_prism` is red.

Push as its own commits on top of `002fc531f97`, never over it. Then tell me the head. The same reviewer reads it again.
