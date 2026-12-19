# U9 span-projection: delta read (PR 9599)

You reviewed PR 9599 at the frozen head `23b3c470`. Your report is `oneround/review-span-projection-5d6cc33c` @ `c24261cab7`, `review/PR-9599/report.md`. Fix pass 1 is now in at head **`2b3ac4a87bcead1c2bcebbfe4835c4275937fa96`**, with origin/main merged in.

Read the diff `23b3c470..2b3ac4a87` (set main's merge aside with `git diff 23b3c470...` against the merge-base, or read the first-parent commits) and the PR body as it now stands. Re-read the PR thread too: there are no comments from Ev since your review, and the two untagged comments are the lane's main-red notes. Discipline as before (`docs/prompts/reviewer-style-lane.md`). Foreground rule: never arm waiters; launch anything that outlives a 600 s call `setsid`-detached and poll it. Keep your private target directory.

## What was ruled, and what to check

- **M1 — taken.** The floor row draws ends over the whole ±1000 m box, with the far end binned by reach up to the 3464 m diagonal, against PR 9580's 32·u·D. The PR merges after 9580. Check the row's shape, and that the exact dyadic error is asserted (the lane reports 0.542 of main's floor at the diagonal) with the Interval spread (2.048) beside it, not as the bound. Check S3 and S9.
- **M2 — taken.** Profile's collinear arm keeps main's reading and accounting. Main's ranges and the three witnesses are restored, and the "inside the session box" wording is gone. Check this against main byte for byte where the body says so, and that profile's rows run at main's ranges.
- **M3 — RE-RULED after your review, from "accept the class" to remove it.** At ε_min the lane found the class starting at 506 m (the binade of a's length), with 1963–59373 escalations per 100 000 out to the diagonal. At 1e-12 it found 13–69 per 100 000 past 2048 m. That is wider than an accepted class should be, so the ruling became **(b): one stored point reads one coordinate.**
  - `Span` holds `far = (p1−p0)·û`, with `at() = (0, far)`.
  - Every end is read as `t(p) = (p − a0)·û`, a's far end included: the extent, collinear ends, gap, cuts, edge_vertex_at and the midpoint clip.
  - `len` stays only where it is a length: the wedge arm, pierce t·len, ee_lines_closest's shared-key reaches, and segment_fuzz's fraction·len.
  - New pin row: `spans_touching_at_one_coordinate_read_a_touch`, 300 m → 3400 m with a bin past 2048 m, at ε_min and 1e-12.

  Check that **every** end site reads t(·) and that no site reads a norm where it compares against a projected end. Check each kept `len` use and say whether it really is a length. Make the pin row go red under a mutant that puts `len` back for a's far end.
- **One verdict moved, ruled go:** `an_overlap_in_band_is_read_in_band` → `an_overlap_in_band_reads_the_bands_zero`. It is a ~1.2 km pair with a real overlap in (ε, Kε], at the same bits. It now reads the band's Zero where it escalated, which is main's reading and a move within the band. Confirm it is the only verdict that moved, at default ε, 1e-6 and 1e-12, and that its `#[test]` attribute is present (the lane dropped it once).
- **m1, m2 — taken.** The census row that kills your mutant 10, and pierce rows with a negative lever that kill mutants 7 and 8 by name. Run those mutants.
- **m3 — taken.** Rows whose ranges were cut draw to the diagonal; any row whose subject lies outside the box keeps main's range.
- **m4 — taken.** Main's association order `((P + n1) + n2) + n3` at both `bare-rounding: re-pose` sites.
- **m5, S5** (the tracker row's owed list), **n1, n2** and **S1, S2, S7** are as in fix brief `span-projection-fix-1.md` @ `d34a8e4d15`. Note that S2 (fold `Span.at` into `len`) is overtaken by M3 (b).

**Not yours to chase:** the hosted reds `enclosure_mints` and `offer_rows::every_withdrawn_tolerance_stays_withdrawn` are main's. So is the 1e-6 seed red `geom-brep curve_face::composite::window_rows::random_near_passes_…`; the lane reports the same seed fails on main `0f447bee6` and filed it under sectarms. Spot-check that last claim if it is cheap.

## Report

Commit `review/PR-9599/delta-report.md` to your review branch and push. Give a verdict (APPROVE / APPROVE-WITH-FIXES / NOT-MERGEABLE-AS-IS) and findings graded MAJOR/MINOR/NOTE/style, each with file:line and a demonstration. Then send me one message with the branch, sha and verdict, and stop.
