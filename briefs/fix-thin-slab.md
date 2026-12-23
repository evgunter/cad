# Fix pass: a straight edge is read as it runs (PR 10095)

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`), then the PR's body and comments, then the review: `analysis/reviewer-compare/embed/PR-10095-R1.md` on the branch `analysis/reviewer-compare/embed-1222`. Read no other file there. The reviewer's probe is on `embed/thin-slab-spends-review-260a45`. **Branch:** `embed/thin-slab-spends`, at `321364fe4d`. Its author (`session_018u3gVKCieSfZCgR3cTAHUB`) is still running tests on that head and pushes nothing more; you are its only writer. Fetch before each push all the same.

It mends two rows that are red on main, so it lands as soon as you report. The review found the kernel change sound. What it asks for is rows, and one shape.

**Take:**
1. **The curved arm** (MINOR 2). A row that goes red when a curved piece is held as its chord. No body reached it, so hold `part_gap` itself: an arc that bulges towards a plane's cell, its gap against the closed form. If no such reading can matter to a verdict, say why in the row.
2. **The second end** (MINOR 3). A row with an edge that is not parallel to the face, whose nearest end is the second, red under "one end alone" at `f64` and `Interval`.
3. **The Turned pose** (MINOR 4). Its slant pairs asked alone, at the scalars and the eps where the probe found them `Embedded`.
4. **The bracket** (style, starred). `reads` holds a `BandGap`'s `separation` to the slab's closed-form distance. Look at the other slab and part rows for the same match, as the review says.
5. **The sentinel** (style): two equal entries tell a curved piece from a straight one. Hold what a piece is in a type (a straight piece by its two ends, any other by its enclosure), so that one support is read once. Look with it at `Piece` beside `Stretch`: if one can hold the other, do that, and if not, say why not. `Hull::Net` gets one maker. A point's middle is not `geom::mid_param`'s.
6. **Text**: the module header says how a piece is held; "hull" has one meaning in the file; `Slab::slant`'s doc says what is, and not what was.
7. **`STALL_CUTS`' premise** (style, starred). The author's lane is measuring the longest paying idle run again on the body that the closed row names. Take its number, or measure it yourself if it has none, and write the sentence for the bodies it holds for.
8. **NOTE 4**: a cap and end wall at half a band take 114 to 119 s. Time one of the four on the merge base. If main is as slow, file a P2 row with the number (search `work/embed/` first). If this branch made it slow, tell me.

**Not yours:** the prism (its row stays open), the timings in `.config/nextest.toml`.

**The PR body is mine.** Tell me what is untrue in it at the end.

**Checks on your final head**, with `origin/main` merged once: the slab's rows and every `clearance::part_distance` row at the three eps; the `ci` profile of `topo` and `sweep`; the rosters of the crates that you touch by name (`recourse_roster`, a slow-set row); clippy, fmt, the gates, `work.py lint`; the reviewer's six mutants and the author's two against your rows. For a slow row that is red, `briefs/main-red-1223.md` has main's.

**Report** as `THIN SLAB FIXED <head>`: each item, the checks with counts, the mutant table, and what is untrue in the PR body. If you are past 90 minutes, push what is done and say what is left.
