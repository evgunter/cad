# Fix pass: a head's end by a guess (PR 10124)

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`), then the PR's body and comments, then the review: `analysis/reviewer-compare/embed/PR-10124-R1.md` on the branch `analysis/reviewer-compare/embed-1222`. Read no other file there. The reviewer's probes are on `embed/head-by-a-guess-review-dc5557`. **Branch:** `embed/head-by-a-guess`, at `9235b63242`. You are its only writer now.

A certified stretch is still what a head is, and the review found none past the level. What failed is the other side: a head may end too soon.

**Take:**
1. **M1, the class and not the instance.** `run_off` steps by a distance over the speed at one place, and nothing checks the place it gives. So a head can end inside the band, stop by `Leave`, and a rest that was clear is refused. State one invariant (**an end that is no certified reading of the edge's own end stands past the band, by the same window wherever it was found**), give the window one home (S1, S6), and hold every place to it at the one point where a head takes its end, whoever proposed it. Where a proposed place fails it, the head goes on by halving, as the parent did. Then look at every other place that divides a distance by `rate_at` at one point (m1).
2. **Rows** (m1, S9): edges whose speed varies, for the run-off, the leave and the return, from both ends and both scalars, with the end's bar a number that does not move with `SHARE`. The reviewer's 72 run-offs, its angled ones and the rests after them are the measure: no head shorter than the parent's by more than your stated share, and no rest refused that the parent's clears.
3. **What a stop means** (n1, S2). `HeadStop::Floor` covers a head given up past the band and one given up inside it. A reader has to know which. One type for where a reading stopped, or two whose words do not overlap; `embed/rest-ask-wired` reads them (`short_head` treats `Leave` as `Floor`), so say in your report what its reader changes.
4. **Which end is near** (S4): one place turns the edge, and the four functions read forward.
5. **What the guess leaves behind** (c1, S11): the feet that a guess visits are kept, and the certifier reads them. Say at the site why a kept foot's certificate holds whatever start found it, or do not share them.
6. **Text**: S3, S5, S7, S8, S10, S12, S14, S16. A comment that claims what the code does not check goes, and the check comes.
7. **An edge of uneven speed gains little** (c10: 166 pieces against 265). If a short mend is there (the stretch cut by length and not by parameter, say), make it; if not, write it into the unit's P3 row with the figures.
8. **Mutants** (m2): the author's eight and yours, defined in one table in your report, on your final head.

**The PR body is mine.** Tell me what is untrue in it at the end, and what the whole of the change is in one paragraph.

**Base.** The branch stacks on `embed/head-on-any-carrier` (PR 9999), which merges PR 10051 and main today. I name its head when it is there: merge that once and run your checks on it. Do not wait for it with the rest.

**Checks on your final head**: every head and rest row at the three eps, slow ones included; the `ci` profile of `topo` and `sweep`; `recourse_roster` and `certified_endpoint_census` by name (slow-set rows); clippy, fmt, the gates, rustdoc, `work.py lint`. The tour is the wired branch's.

**Report** as `HEAD BY A GUESS FIXED <head>`: each item, the checks with counts, the mutant table, and what is untrue in the PR body. A second reviewer reads the whole unit on that head.
