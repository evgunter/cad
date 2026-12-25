---
id: main-red-a-held-value-differs-from-the-one-derived-again-in-three-slow-rows
kind: issue
title: main red: a held value differs from the one derived again, in two sweep slow rows and one viewer row
status: open
opened: 2026-12-25
priority: P1
---


Three slow rows panic at `replay_or_derive`'s agreement pin
(`crates/geom-core/src/k_stats.rs:4301`): "a held value differs from the one
derived again".

- `sweep` `blend_recourse_followability::the_reorder_leg_builds_where_the_boolean_serves_the_band`
- `sweep` `verbs_cylcyl_r1_review_probes::every_reachable_crossing_pose_refuses_typed_or_answers_correctly`
- `viewer` (`--features app`) `drive::pattern_member_pick::a_row_of_holes_is_no_part_in_pieces`,
  whose worker thread panics there

**Main has it.** The two `sweep` rows fail alike on main at `7f737785e56`,
run locally at the default ε. The viewer row was seen on PR 11049's hosted
run 51782324560 only, at the same line, and was not run on main.

The pin runs in test builds alone. In a release build the held value is used
as it stands, so **a reader there may get an answer that deriving it would
not give**, which is why this is P1.

**Not bisected.** By reading, PR 10503 (`attempts/pair-walk`, merged
2026-12-25 11:26Z) and PR 10891 (`attempts/ladder-sites`, 08:59Z) are the
merges of that day that touch held readings; ATTEMPTS owns both.

**Done when** the merge that turned them is named, the held value and the
derived one agree, and the three rows are green.

## A fourth row, and one of the two suspects is out (2026-12-25 13:07Z, SCALAR)

- `sweep`
  `a_face_entered_for_its_side_measures_as_the_body_alone::a_hollowed_ends_sphere_face_measures_as_the_body_alone`
  panics at the same pin on main at `661f2375e24`, at ε 1e-9. It takes 17 s,
  so it is the cheapest of the four to bisect with. On PR 11092's branch, where
  it was read, the backtrace ends in `SectionTable::carried`, from
  `join::germ_section`, inside `subtract`.
- That branch was green on it with main at `da1eed6f350`, which holds PR 10891,
  and red with main at `30b71e616c8`. So for this row the merge is one of the
  eight between them: PRs 11012, 11082, **10503**, 11079, 11083, 11089, 11006
  and 11090. PR 10503 is the one that rewrote `section_table.rs` and
  `k_stats.rs`. Not bisected further.
- Not seen before: slow rows that cut a donut with a Boolean fail at the same
  line (three on that branch).
- A fifth, on PR 11058's branch with main at `f4cb5aeb96d`, which holds PR
  10503: `sweep`
  `band_open_mixed_chain_shapes::a_curved_mate_with_a_ring_below_the_strip_blends`.
  That PR touches no held value. Not run on main itself.

## Two causes, and both mended (2026-12-25, ATTEMPTS)

**The merge is PR 10503** (`a2fb414147`; its parent `3db1595ee` is good, by
ATREST's bisection). It moved the section table's holds from plain cells to
`topo`'s `Kept`, whose test builds derive a held value again and compare the two
by text. In both the held value was right, and its text was not one of the
value alone.

1. **The check's own mark** on a locus certificate it has proved once was in the
   text. That is the `sweep` rows, and **PR 11105 mended it**: on main at
   `0a50815d4e` the row of the hollowed end passes with the comparison as it was.
2. **A deferred Zero's number** was. In a deferring session
   (`geom_core::sym::deferred`) a Zero's margin carries its entry's number, to be
   proven when a reader asks. The number is a count over the whole process, and
   not a place in the session's list, so two derivations of one Zero never share
   one. That is the rows of `editor-core`, whose documents are replayed in such a
   session. The check now writes such a margin as what it defers, from the
   session's own entry (`attempts/kept-deferred`).

**No release build read a wrong answer from either.** The mark is of test builds
alone. A deferred number names one entry in the process, so a reader in any other
session finds none and reads the margin as unproven, never as another margin's
proof (`a_margin_discharges_only_in_its_own_session`). The plain cells before the
merge held the same margins, for as long.

**Why no run before the merge showed it.** Each row that reaches either with a
second reader is in the slow set, which the hosted run and the fast sets leave
out, and the merge's diff touched none of them. A fast row poses the second now
(`a_held_zero_whose_proof_is_deferred_is_the_one_derived_again`).

**Left**: `every_reachable_crossing_pose_refuses_typed_or_answers_correctly` was not
seen to end. It ran 80 minutes with no panic, and was stopped: it is slow, and not
red, by
`a-test-build-derives-a-held-section-again-in-every-frame-that-asks`.
