# Fix pass: `embedcorner/spline-corner`, PR 11539

Terms: `briefs/fix-common-1226.md`. Report to read: `review/spline-corner.md` on `origin/embedcorner/review-spline-corner`
(commit `eb571ce301`). Reviewed head `8a10c2c178`.

TAKEN:
- **MINOR 1 (the `gone` guard is load-bearing on the fold path and no row reds it).** Add the reviewer's fixture
  (its source is in the report) as a row that reds when `gone` is dropped on the fold path; correct the two docs that
  say the column advance and `gone` defend each other. If the fixture closes
  `work/embedchart/a-corner-curves-return-into-r-is-guarded-twice-and-reached-by-no-row.md`'s "To close", say so in the
  PR body (EMBEDCHART's row: do not edit it).
- **MINOR 3 (the sweep body rows cannot red on this change).** Make the bite's check name the exact pair and exit it
  refuses at in each pose, not any `SharedCell::Edge(_)`; say plainly in the module doc that these body rows pin
  main's verdicts and that the unit rows pin the reading.
- **NOTE 1**: correct claim 1 and claim 7's wording in the PR body (`present_curved_as` returns on the first axis
  that reads, so the fold-back can replace a presentation main made on the second axis); say whether any measured
  body reaches that case.
- **NOTE 2**: extend claim 4's argument to a clip strictly past the vertex's column (by `η > 0`), in the code's doc.
- **NOTE 3**: say in the PR body why this mend, of the row's four, is the one that stops the class.
- **Style**: merge the two near-copy fold-back clip blocks into one, fix the two stale comments, and replace the
  `Option<bool>` mode knob with a named enum; drop the wasted `Column` decision in fold mode. Walking `O` once per
  cell instead of twice: take it only if it is a small change.

ARGUED DOWN: NOTE 4 (the narrowings are disclosed defences; nothing more). MINOR 2 (the band of EMBEDSMOOTH's
reflex-corner row) is the orchestrator's, not yours.
