# PR 9006 (squaring-cross-form): fix list 2, from the delta read

The delta read (`oneround/review-squaring-cross-form-delta-717af7e5` @ ab97184460, `review/PR-9006/delta-1.md`) is MERGEABLE-AFTER: every red from the first review is green, run 48907154855 is green on every job, and nothing that built on main refuses on the head. Read the report whole, then do the following in ONE push to `oneround/squaring-cross-form` (interim commits to `-wip`).

1. **Merge `origin/main`** and re-derive any gate counts the merge touches, rather than hand-merging them.
2. **`real.rs` (the `Witness` doc, about line 209)** still opens "Two contracts read it, and that is the point" while also naming the frame reader. Make the count true, or say the pin covers only the sym contracts.
3. **PR body, Pattern 2:** `cone_search.rs` 300–301 (lever, margin) are scalar readings, not "reference pre-projected then squared by a mint". Move them to the right pattern; the verdict is unchanged.
4. **`bool3_torus_doors.rs` (about line 778):** the belly allowance is narrowed to the crossing fixture but still names a whole predicate there. Narrow it to the value, or justify the grain in the row's text.
5. **The filed row** `work/oneround/a-reference-along-its-axis-is-admitted-at-the-least-band-by-its-own-rounding.md` gets its file:line citations: `entities.rs` 617/661/2772, `recognize.rs` 392/594, `recognize_curve.rs` 653, `adopt.rs` 611, `snap.rs` 896 (re-check each against the merged tree).
6. Optional, if it is one line: `torus_region` prints on every run; print only on failure.

Then report the head and the hosted run (each red attributed: the PR's, or main's with its row), and annotate inherited reds in the PR body. I merge on `gate ok`, or on reds that are all main's and annotated. After it lands, retarget PR 9031 to `main` and merge `origin/main` into `oneround/frame-rotation` once, then idle: 9031's review waits until 2026-12-18.
