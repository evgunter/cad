# Second re-check: gate-standing (PR 8269) at `31444dd0d8`

This is R1's check of the lane's answer to
`review/gate-standing-recheck.md` (`7aa266b05d`). The new commits are
`3268045f68` (the admissions) and `31444dd0d8` (a germ seed). Only the
two items asked are checked; the diff from `ba441de8ba` was glanced at.

## Verdict: MERGEABLE

No blocker remains. There are two non-blocking misses: the tie entry,
and the cleavetail log. A third note: the PR body carries no response to
this re-check.

## 1. The blocker: FIXED, sure

- **The three stale admissions are gone** from
  `crates/editor-core/tests/refusal_concision_chains.rs`: `FILED`
  (`Split/Finish/Merge`, `merge_coplanar_faces`), `ADMISSIONS`
  (`Split/Finish/Merge`, `EdgeKey(null)`) and `FILED_NO_RECOURSE`
  (`Split/Finish/Merge`). The diff removes only those, and no other
  admission cites the cleavetail row at the head.
- **Run locally on the head:** every `refusal_concision*` row in
  `editor-core::all`, **18 passed, 0 failed**. That includes
  `refusal_concision_chains::every_admission_admits_a_row_it_is_needed_for`,
  `…::every_node_refusal_renders_within_the_budget` and
  `refusal_concision_at_rest::every_at_rest_finding_renders_to_the_standard`.
- **The full suite: I did not finish it locally.** Its corpus rows take
  minutes each (one took 414 s), and the session's worker restarted
  mid-run.
  - The hosted run on this head is green: `closure tests (outside the
    gate)` (job `148677742113`) and `test (app)` (`148678840484`).
- **`work/cleavetail/split-finish-arms-the-weld-renders-fall-short-of-the-shape-guard.md`:**
  annotated, not closed, which is right. Its `Merge` half is recorded as
  fixed by PR 8269 and its `ResultEscalated` half stays open, and no
  admission still cites it.
  - `work/topo/merge-coplanar-refusals-open-with-a-stage-label.md` is
    annotated likewise, with its four open arms named.
- **Not done: the touch is not logged on `work/cleavetail/log.md`.**
  That file is unchanged from `ba441de8ba` to `31444dd0d8`. Non-blocking;
  it is a line to add.
- **Other reds:** hosted `test (kernel)` (`148678840424`) shows only
  `bisector_nodes::the_near_node_poses_at_the_witness_band` and
  `square_search`, both main's.

## 2. The minor: NOT ADDRESSED, sure (DEMONSTRATED)

- `ROW_TWO_WITH_A_LEVER` still names `"TiedVertexUnread"`
  (`crates/topo/src/finish.rs:2457`), the whole family.
  - `finish.rs` and `test_support_samples.rs` are untouched since
    `ba441de8ba`.
- **Mutant, re-run on this head:** `ValidationError::refusal`'s tie arm
  rewritten to `match cause.refusal() { Ok(Refusal::InBand) =>
  Ok(Refusal::Limit), s => s }`. This forces the poisoned tie (words: the
  move and the unreadable note) back to `Limit`.
  - **All 7 `finish::standing_tests` pass**, so the mutant survives.
  - The same mutation on `SliverDihedral` reds the row (shown at
    `ba441de8ba`).
- It stays MINOR. Today's standing is right; the guard cannot see it go
  wrong for ties.

## The diff, glanced

Nothing else moved: the three admission deletions, two row annotations,
and one germ seed added to
`work/germ/the-square-wall-fuzzer-finds-a-strip-crossing-at-a-tubes-top-read-tangent.md`.

**MERGEABLE.** No blockers. Open and non-blocking: the family-wide tie
entry (mutant survives), the missing `work/cleavetail/log.md` line, and
the PR body has no "R1 re-check (`7aa266b05d`)" section.
