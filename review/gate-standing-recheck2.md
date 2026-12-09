# Second re-check: gate-standing (PR 8269) at `98e3dc0234`

This is R1's check of the lane's answer to
`review/gate-standing-recheck.md` (`7aa266b05d`). It replaces this file's
earlier version, which was written at `31444dd0d8`; the head has since
moved. The commits since `ba441de8ba` are:

- `3268045f68`: the admissions;
- `31444dd0d8`: a germ seed;
- `98e3dc0234`: the tie samples named by cause, and the cleavetail row
  closed.

## Verdict: MERGEABLE

No blocker remains, and both asked items are done.

## 1. The blocker: FIXED, sure

- **The three stale admissions are gone** from
  `crates/editor-core/tests/refusal_concision_chains.rs`: `FILED` and
  `ADMISSIONS` for `Split/Finish/Merge`, and its `FILED_NO_RECOURSE`
  entry.
- **Run locally on `98e3dc0234`:** every `refusal_concision*` row in
  `editor-core::all`, **18 passed, 0 failed**. That includes both chain
  rows and the at-rest row.
- **The full `editor-core::all`: not finished locally.** Its corpus rows
  take minutes each (one took 414 s), and the session's worker restarted
  mid-run.
  - On `31444dd0d8`, whose editor-core and topo sources match this head
    but for the sample renames, hosted `closure tests` and `test (app)`
    were green, and `test (kernel)` showed only the known reds.
  - On `98e3dc0234` the hosted run was still in progress when I wrote
    this.
- **Closing
  `work/cleavetail/split-finish-arms-the-weld-renders-fall-short-of-the-shape-guard.md`
  is right**, and it hides nothing.
  - **`Merge` half:** fixed by this PR's re-wording.
  - **`ResultEscalated` half:** no longer the sentence the row describes.
    Main's `8d48cdac95` (onehome) re-shaped `SplitFinishError::ResultEscalated`
    to carry a `CensusEscalation`, in place of the aimed ray's
    `ShellRole` with two face keys. The same commit removed its
    `OVER_BUDGET` ceiling (90) and its key admissions.
  - The census row still renders it, at
    `refusal_concision_chains.rs:3195`, on margin 3e-10. That is the
    tolerance-offering form the row said "is measured nowhere".
  - Measured on the head: **35 words**, no keys, ending in its recourse.
    The quote: "on the above side of the plane, whether two parts of
    the body touch is undecided: margin 3e-10 lies within the zero band
    (±1e-9). Recourse: move the geometry".
  - No admission or `OVER_BUDGET` entry cites the row.
- **The touch is logged** on `work/cleavetail/log.md` (the 2026-12-09
  entry).

## 2. The minor: FIXED, sure (DEMONSTRATED)

- The tie samples are named by cause:
  `TiedVertexUnread/{Unread, CurveAlike, Narrow(Zero), Narrow(InBand),
  MarginDiag}`.
- `ROW_TWO_WITH_A_LEVER` names only `TiedVertexUnread/CurveAlike` and
  `TiedVertexUnread/Narrow(Zero)` (`crates/topo/src/finish.rs:2457`,
  `:2461`).
- No other crate keys on the old sample names (`git grep`).
- **My mutant, run on this head:** the poisoned tie arm forced back to
  `Limit`. **`a_finding_stands_as_its_ending_reads` reds**, with 2
  disagreements, both `TiedVertexUnread/MarginDiag Some(Lever)
  Ok(Limit)`. The sample is reached twice; the lane reported 1.
- Unmutated, `finish::standing_tests` and `boolean::standing_rows` pass
  (12/12).

## The diff, glanced

Since `31444dd0d8`, nothing moved beyond the two items: `finish.rs` (the
list entries), `test_support_samples.rs` (sample names only), the
cleavetail row and its log.

**MERGEABLE.** No blockers.
