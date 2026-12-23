# Fix pass: a rest along a round surface's own axis (PR 10102)

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`), then the PR's body and comments, then the review: `analysis/reviewer-compare/embed/PR-10102-R1.md` on the branch `analysis/reviewer-compare/embed-1222`. Read no other file there. The reviewer's probes and mutant switches are on `embed/rest-on-the-axis-review-1973a2`. **Branch:** `embed/rest-on-the-axis`, at `16796061149b`: one test row and the tracker row were added after the reviewed head `c903b6d59a`. The new row, `the_half_plane_reading_is_never_past_the_distance_to_the_surfaces_points`, takes its truth off `Surface::eval`, so it may already answer part of S3 and m3; it has not run at 1e-6 or 1e-12, and no mutant has been held to it. You are now the branch's only writer. Fetch before each push all the same.

The review found the bound sound. What it asks for is that each arm earns its place, one home for the closed forms, and words that say what the head does.

**Take:**
1. **Each arm shows its gain, or goes** (m1, S4). With the reading off for a sphere, a cylinder or a ring torus, and with the arcs off for the carriers this unit added, every row stays green, since an older floor reads them. For each: find a stretch or a body where it clears what the older floors do not, or clears it in fewer pieces, and hold that in a row. Where there is none, take the arm out, and say on the page which floor reads that surface along its axis. Judge it on the final code: one formula over every round surface may read simpler than a list with holes. If you keep an arm for that reason alone, the row's doc says so.
2. **One closed form in one place** (S1, S2, S6). `off_meridian`, `carrier_distance.rs` and the rows' `distance` spell the same distances, and `round_frame` lists the variants that `Surface::frame()` lists. Give the distance of (ρ, h) to a round surface's meridian one home and let the others call it. A test's oracle stays apart from it: S3 asks that its truth comes off the chart.
3. **The spindle** (m3). The reading is the distance to the whole circle. Inside an apple's pole and outside a lemon's tip the sheet's nearest point is the pole, which is farther. Either read the sheet's own arc, if that is as short, or say "of its circle, a bound from below" wherever the text now says exact or whole: the row, the tracker row, the module page.
4. **Non-finite** (n4, S5): the two sibling floors treat it alike.
5. **Mutants** (m2): the eight, defined in one table in your report. I put it in the body.
6. **Text**: m4, S7, S8 (no count or list kept by hand where the code says it).

**Look at** n1 and n2 while you run the slow rows: a row that newly spends its budget, or a part that goes to the cells where a run placed it. The reviewer saw neither in 14,069 readings.

**The PR body is mine.** Tell me what is untrue in it at the end.

**Base.** The branch stacks on `embed/rest-feet-run` (PR 10051), which is in its last fix pass. I send you its final head: merge it once, then `origin/main`, and run your checks on that. Do not wait for it with the rest.

**Checks on your final head**: the axis rows and every `part_distance` row at the three eps; the `ci` profile of `geom`, `geom-brep`, `topo` and `sweep`; the rosters of the crates that you touch by name (`recourse_roster`, slow-set rows); the slow rows with a rest on a cone or a spindle, each capped at 20 minutes, against `briefs/main-red-1223.md`; clippy, fmt, the gates, `work.py lint`; the reviewer's 18 mutants against your rows.

**Report** as `AXIS REST FIXED <head>`: each item, the checks with counts, the mutant table, and what is untrue in the PR body.
