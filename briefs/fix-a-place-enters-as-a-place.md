# Fix pass: a number that the code chose enters as what it is (PR 10875)

The review of `a63c9823f86`. Its verdict rests on two reds that your head `7d0e6e64f13` has mended already (findings 1 and 2, and 9 with them); **the design holds, and no wrong answer was found that the change brings in**. Whole: `briefs/reports/review-pr-10875.md`. Rows: `scalar/review-place-p` @ `edc54e00d5`.

1. **A decision does move at a dual** (finding 3), and for the better: a segment that slides along itself through a ball's centre refused `AtTheAxis` on main and now answers with rate 0, and off the exact centre main read rates up to 1. Take the row `a_segment_sliding_through_a_balls_centre_keeps_its_least`, which also holds the frozen root that nothing else does. Say it in the body under "What moves", with the reader (`measure.rs`, `AXIS_EDGE`), and take back "no decision at any scalar".
2. **`at_a_point` at a dual** (finding 4). Along the axis the gap's rate is the distance's; across it the distance has no derivative there, and what comes out is the rate of the parameter that was chosen. Nothing can be right there, so the doc and the row must not say that it is: say which motion carries, that across the axis the rate is the choice's and nobody may rest on it, and who reads the gap (they decide on its value). Take the review's row beside yours. If you find a reader that hands the rate on, that is a P2 row.
3. **Rows** (finding 5): the curve's jet that mints two unknowns where one place is read twice (`ders_beside_at`), as the sweep's and the Newton jets' rows count theirs. The four steps that only the gate holds are held enough.
4. **Docs** (finding 6): `projection_policy.rs:39-46`, `places.rs:128`. The two layout slips of the style lane's Q8.
5. **The body** (findings 7 and 8): the dual row, the `f64` comparison as it ended, and the table's last column. What the sites support is that another place never gives the *opposite* answer; it can leave a point unread or cost a foot.
6. Your own correction, that no body stores `pair_held`'s iterate since PR 10129.

**Left as it is:** the small steps with a name each (Q1). The gate names every one on purpose, and a shared one would let any file mint a place.

`project_seed`'s row: I close it with the merge. Main is to be merged in before the last push; PR 10901 renamed `topo::LoopWinding` to `ChartWinding`. The six slow reds are main's, on GREEN's row.
