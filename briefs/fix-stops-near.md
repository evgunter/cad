# Fix pass: PR 10325, a piece of a rest is measured only against the stops near it

The rules are `briefs/_common-1222.md`. **Branch:** `embed/a-piece-reads-the-stops-near-it`, from its head c3d069be162. You are its only writer. The review is `briefs/stops-near-review-report.md`, and its probes are on `embed/a-piece-reads-the-stops-near-it-review-26485`. The PR's body is on GitHub (`gh api repos/evgunter/cad/pulls/10325 --jq .body`).

**It holds up PR 10220, so be quick**: the whole of it is meant for an hour or two, and a point that grows past that is a row and a sentence to me. Another lane builds on this branch (`embed/a-part-is-read-by-its-feet-once`, in `part_distance.rs`): keep to `cell_region.rs` and the texts, and leave `by_feet`, `StopsBy` and `will_fit` alone.

Every finding is taken, but where a line here says otherwise.

1. **MINOR 1, with styles 3 and 4: the order in which things are asked.** The look at the vertices runs before the caller's own distance, and overrules it. Make the order plain in the code: for each stop, the caller's distance, then the ball, then the run, and any quick give-up only after the first of them. Prefer the simplest form that holds the times: the review finds that no row needs the first look, so see whether it still earns its place at all now that the ball is there. If it goes, say what it saved. A row for the finding: the review's `stops_probe_first_look_and_apart`, at wide bounds.
2. **MINOR 4: a straight piece beside circles and ellipses.** Measure it once at opt level 1, as the review's probe does it: a plane face with 60 round holes, stops already started. If the ball costs more than a tenth over main there, ask a cheaper test first for a conic, or put the ball where it pays. If it does not, give the figures in the PR body. No new constant that a verdict rests on.
3. **MINOR 5: a row that needs a run to cut.** One set that clears only after some cuts, red under "no cut ever". And the small row for the early exit: a stop that cannot clear is given up after a counted few cuts, not at the budget.
4. **Claim 3 and style 2: the comment over the exit.** Say what is proved and what is not: it can never clear wrongly; for wide enclosures a nearer pair found later might have a greater low, and then a clear is given up, never a side. The author has a comment and text for two rows ready, held back until now: `local-scripts/stops-near-note.patch` on `embed/a-piece-reads-the-stops-near-it-scratch` at 2ce196ec6a. Take of it what the review leaves true. If keeping the greater of the lows in the run would make the exit exact at no cost, tell me, and do not build it here.
5. **MINOR 2, 3, the NOTES, and styles 5, 6**: the texts. "No answer moved on the sets compared; the ball may clear what a run's budget did not." The K report's sentence about the four populations, the `CellRegionRead` docs, the module header, `Reach::runs`, `Ball`. The audit's clause is said once.
6. **Style 1: one body for a ball against a stop.** `Ball::clear_of_edge` and `clear_of_point` beside `clear_of_stop`: make them one, if `injective::Local::of` can ask it with a stop at the band. The third shape, `boolean/face_reading.rs`'s `ball_clear_at`, is a row at P2 if it is the same question, and not work here.
7. Add `pr: 10325` to the unit's tracker row.

**Then** merge `origin/main` once, and run on that head: `ci` of `topo` and `sweep`, clippy, fmt, the gates, `work.py lint`, and the 85 slow rows of `topo` that bear on it. The comparison of old and new over the rows and the tour is run again only if point 1 or 2 changes what clears.

**Report** as `STOPS NEAR FIXED <head>`: each finding with what was done, the figures of point 2, the runs, and the PR body's changed paragraphs.
