# PR 11028, the fix pass

Report: `briefs/reports/review-pr-11028.md`; its rows on `scalar/review-column-in-band` @ `57d0112e27a`. All findings accepted. **This PR mends a red of ours on main, so it stays small**: 1 is a row, the rest is here.

1. **A column in (½·zero, zero] inside a side** pays its distance twice and is refused. File it, `kind: issue`, P2: the measurements, the red rows' names (they come with its fix, not now), and what the fix must keep:
   - on the domain the collapse is exact, so whether the column is the side matters only for the copy's sake. The collapse goes first there;
   - the copy stays for a chart whose weights do not separate (the collapse refuses those, and a side's row is a copy at any weights), and for a value under the zero past a side;
   - the bits of every row that certifies now, at both scalars: a column that is the side exactly keeps the copy, or the collapse is shown to give the same.
   Here: the A4 row's name and doc, and the PR's text, say which distances they hold ("however near" goes).
2. `.map_err(|_| in_band)` goes: in band inside the domain, the collapse's own refusal is the one that a caller can use. Take the reviewer's row `in_band_of_a_side_weights_that_do_not_separate_are_what_refuses`. Past the side in band it still refuses in band; keep a row that says so.
3. The gate: your `9c4bc19acb6`. Use the mended reads in any row that you take from the reviewer.
4. `docs/predicate-dimension-audit.md:477`: an in-band verdict routes to the collapse too.
5. `iso_boundary_row` from `replace_face.rs`: one line on the row of 1, as a second reader of the same banded question. Both its answers refuse.
6. The doc of `traversed_column`: right about a chart no wider than the band, and shorter than the match that it explains. The body says that the lane runs on the transpose, so rows in band of a `v` side are covered, and that no row tries one. Add one if it is a few lines.

The reviewer's green `sweep` row (27 s) goes in the slow set, or is trimmed under 0.25 s, or stays out: your judgement.

Then merge main, and at that head: type-check of the workspace, clippy, the gates, `geom-brep`'s fast set, **`sweep`'s fast set**. Close `work/green/main-red-closure-yml-is-red-after-pr-10994-merged.md` as you said. Send me the head; I read the delta and merge. No second review.
