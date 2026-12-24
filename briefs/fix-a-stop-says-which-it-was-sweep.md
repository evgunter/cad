# Fix pass: PR 10835, a stop says which it was, `sweep` and `editor-core`

One review, of the frozen head `07e343eb46d`: APPROVE-WITH-FIXES, no MAJOR, 4 MINOR, 1 NOTE, 7 style. No answer moved, and the cap is a cap. Whole: `briefs/reports/review-pr-10835.md`. Its two rows are on `scalar/review-stop-says-sweep`, both red at the head. All points are taken but where it says otherwise.

**The rule for a search that ends at both was too short in my brief.** It is: the floor where what stands at it refuses whatever the rest would say, else the cap; the test is what more work could change. PR 10833 writes it down where the two words are defined; have your sites follow it.

## The second search (`leads_to_floor`)

It stays. The first walk goes breadth first and never gets down to `escalate`, so without it every wall that crosses a band would be told as the kernel's limit. What is wrong is its cost, and what its docs promise.

**1. Its cost.** The sort reads a piece's middle twice per comparison: 100,000 reads where the docs say 1,024. Each middle is read once and kept. The docs and the body then state the count as it is: one read for each piece left, and at most `FLOOR_READS` pieces after that, with the two middles of a piece it halves. The review's row comes over. Say what a refusal costs then, against the base, for the island and for a chamfer whose crossing is measured.
The search is asked only where its word is told, if that is a small change: not for `Ask::Whether`, and not where the crossing reading then says a measured crossing. If it is not small, leave it and give the number.
**Look at the tour again**: you saw the klein tour's row run seven minutes against 62 to 94 s. That may be this.

**2. A floor can be told as the cap**, and not only at exact contact: the word changes back and forth as a ball goes deeper into the band (9 µm cap, 7 µm floor, 3 µm cap). Reading more does not mend it, and I do not want a better search in this PR. The public docs say it: `BlendError::ReachSpent`, the README's table, the tag's doc. The kernel's count ran out, no reading showed that more would be in vain, and it may be. `FaceClearance`'s side is the one that is proved. The review's second row is dropped; in its place one at 1 mm (floor) and one at a depth that reads the cap, which says in its doc that this is a miss and not a rule. Take out "a wall that crosses or touches the band has one under it" wherever it reads as a promise.
A tracker line for what would mend it, P3: a point of the face's surface where the reach is surely not clear proves that no cell holding it is ever certified, at any depth. The cells' middles stand off the surface, so they hardly ever are such points; their feet on it would be.

**One reading of a piece, not two** (the style point that matters most). Each walk and its look for a floor read a cell through one closure, defined once and handed to both, `inside_bound` and the sheet's walk included. Then they cannot drift.

## The rest

**3.** An in-band `ReachSpent` leaves `band_reach` at once, so a later face at its floor is not asked, and the word depends on the order of the faces. Taking it through `Unclear` could let a request build, which is an answer moved: not here. The docs of the variant and of `Unclear` say it, and the tracker row gets a line.

**4.** `told` keeps the open mark of any edge, even where the least depth came from an edge that is settled. By the rule above: a settled edge that refuses is what refuses. `prism_inside` stops at the first edge that fails, so it cannot know of a later floor; leave it, and say so. The review's addendum (at the end of its file) goes through your sites by that rule and finds the others right; it also tells a ring or curved edge, whose floor refuses, from a straight line, whose floor does not refuse by itself. Put that distinction in the doc.

**5.** Lines that no row holds. Write rows for the ones that change a word on a body you have: `either` dropping the second walk's cap, `told` not recording one, the other band's call site. For the rest (the grid checks, the poisoned key, the three collectors) one line in the body and one on the tracker row.

**6.** The body names the change of tag from `"escalated"` to `"reach_spent"` for the in-band case.

## Style

- `Least`: `floor` and `spent` beside a `Counter`, and a `Stop` built only to be turned back. One field that says how the walk stands, if it comes out shorter.
- `prism_inside`'s result: a named outcome for the nested `Result`, if it reads better at the call.
- `Stop::Floor` for "not the shape this reading takes" and "no core": nothing was searched. Either its doc covers these, or they get an arm.
- The arm of `budget()` in `pncad-py/src/py/range.rs` that nothing reaches goes, and the viewer's with it, unless the type still allows it. Then the type is what to mend, if that is a line or two.
- "Measured: 40 refusals … all 40 say the floor": out of the docs. It is a count that nothing takes again, and it hides point 2.
- The line that was not wrapped.

## Then

Merge main once (PR 10765 is in; 10833 is in its own fix pass, and a conflict with it is textual). Run what can tell you something: clippy of the workspace with every feature, the gates, the doc gate, the fast sets of `sweep` and of whichever other crates' code moved, the klein tour's row. Report the head, how each point ended, what is red and what has not run. I read the delta and merge on that. The parent row stays open.
