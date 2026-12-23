# EMBEDCORNER: lens-1e12 fix pass (implementer brief, 2026-12-23)

Common terms: `briefs/duet-common.md` with the change `briefs/lens-1e12.md` makes (NO Co-Authored-By trailer in
lane commits; name no model). Lane name `lens-1e12-fix`. Work on PR 9811's branch `embedcorner/lens-1e12` from
its head `08dda488c9` (merge `origin/main` in first if it has moved; merge only, never rebase or force).

The review: `review/lens-1e12.md` on `origin/embedcorner/review-lens-1e12` (and its MEASUREMENT ONLY patch beside
it, which reproduces every finding with `LENS_MUT` / `LENS_KM` switches). Read it in full. The orchestrator's
adjudication: every MINOR and NOTE 1, 3, 5 are TAKEN; NOTE 2 is taken by the change to item 2; NOTE 4 is recorded
only; NOTE 6 is the orchestrator's (the branch delete is refused here too).

1. **MINOR 1, the pin reads the enclosure.** Accept the refusal only when the read's enclosure contains zero
   (`lo ≤ 0 ≤ hi`, parsed from the read string, both finite) and `terminal_sliver: false` if that field means the
   kernel read the residual as off the surface (check its meaning in `certify.rs` and say which). Run the review's
   `LENS_KM=off` variant: it must red.
2. **MINOR 2, the pin requires its refusal.** Follow the precedents (`split_section_rings.rs` around :1617 and
   :1678, `tongue_rows/rows.rs` around :1001): at `Interval`, for the turned and mirrored poses, at the CI ladder's
   ε 1e-12 exactly, the split must refuse with the pinned refusal; if it builds or refuses any other way, red with a
   message saying the pinned loss is gone or has changed and naming the CONIC row. Elsewhere the row is as on main
   (`split_ring_path_turn` excused at `Interval`). Replace `ε < 1e-9` by that. Run the review's `LENS_KM=narrow`
   variant: it must red for turned with your message.
3. **NOTE 1:** drop `contains("cause: Indeterminate {")` (it is the struct's type name).
4. **NOTE 3 and MINOR 4, the numbers.** Correct the pin doc, the CONIC row's new lines and the PR body to the
   review's measured figures (a hundred units out: `t₀` 1.12e-13 wide, residuals to ±1.14e-13; mirrored's samples
   to ±2.72e-12, onset near ε 2.7e-12; turned's first refused ±1.178e-12). Name the mirrored pose's second width
   on the split plane `4v1` (`carrier_on_surface_2`, ±1.02e-12 once the wall's narrows) in the pin doc and the
   CONIC row, so the removal condition reads true. Quote no figure you did not measure or that the review did not.
5. **NOTE 5:** the CONIC row's new heading says what the section shows (on the wall, enclosure wide).
6. **MINOR 3, the seam.** Correct the body's territory line to what `python3 scripts/work.py territory --base
   origin/main` prints, and announce the seam: the test file is ciw's and green's, changed test-only by
   EMBEDCORNER, and what changed in it. Record NOTE 4 (ε 5e-13, off the ladder: mirrored refuses `ParamWinding`)
   in the body as known.
7. Check: the row green at ε unset, 1e-6, 1e-12 (and 1e-9 if unset differs) locally; M1 red at 1e-12;
   `LENS_KM=off` and `LENS_KM=narrow` red. Push, poll until `gate ok` concludes, then report: head, `gate ok`, the
   runs, each finding's fix in one line, files changed. Do not merge or comment on GitHub.
