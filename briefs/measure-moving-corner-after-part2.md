# Re-measure the moving V-notch and the round hole on main

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`). A measurement: no kernel change lands.

**Branch:** `embed/moving-corner-remeasure`, cut from `origin/main`.

Rows:
- `work/embed/a-moving-two-line-corners-cone-frame-reads-its-coordinates-as-separate-enclosures.md` (P1, a design question);
- `work/embed/a-round-hole-over-a-document-box-spends-the-pair-budget-on-the-departure-at-its-notch-corners.md` (P1).

Both were measured before the moving corner's part 2 (PR 9706) merged. It changed how a two-line corner is spelled and what decides its offset. The first row's numbers were also taken with a test-only switch (`CAD_ORDER_ZERO`) that cleared a read which stopped those asks first. Designers will be given the first row's numbers, so they have to be true of main as it is, with no switch.

## Measure

Harnesses: `embed/moving-corner-scope-measure` @ `c0ecaaeb46`, `moving-corner-measure/` (its `README.md`, `results.tsv`, `instrument5.patch`, and `round-hole/`). They were written against an older head, so re-apply them by hand.

1. **The V-notch family**: the 18 asks of the first row (three tips; leaves `[0.45, 0.55]`, `[0.4, 0.6]` and their halves), on main, no switch. For each: the verdict, splits, time, the first pair that refuses, the split kinds, and which reading returns. Then narrow each family that refuses (halve about its middle) to the widest that embeds. The width at which it turns, against the body's sizes, is the number the designers need most.
2. **The round hole**: all 20 asks of the second row on main, the same columns. 13 and 19 were never measured, nor were 5, 7, 8, 10, 14 and 16 since part 2.
3. **What stops each refusal**, traced on a few cells: does the same reading stop the V-notch and the round hole? For one refusing cell of each cause, give the cell, the corner's enclosure, what the frame reads and what each member reads at the family's ends and middle. Say whether the width is a real spread over the members or a lost correlation, with the numbers.
4. **Members alone**: each refusing leaf read at its two end members and its middle as point bodies. All should embed. Any that does not is a finding.
5. Who asks such a family in production: which callers of the embedding question pose a box over a moving two-line corner (documents, the solver's leaves, `editor-core`), and how wide those boxes are in the suite and the demos. Read it from the code and one instrumented run; do not infer it.

State facts. Do not propose a fix or lean to one: what you write becomes the designers' statement of the problem.

Commit the harness on the branch (patches and scripts under `moving-corner-remeasure/`, nothing under `crates/`), with a `README.md` holding the tables. Update both rows' text with a dated section, and correct whatever part 2 made untrue. The branch's diff against main, `moving-corner-remeasure/` aside, is those two rows.

Keep each run about a minute long where you can, and run independent asks at once within the cores.

Marker: `MOVING CORNER REMEASURED <head>`.
