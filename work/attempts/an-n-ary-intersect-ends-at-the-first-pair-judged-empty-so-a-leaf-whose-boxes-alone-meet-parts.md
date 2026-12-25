---
id: an-n-ary-intersect-ends-at-the-first-pair-judged-empty-so-a-leaf-whose-boxes-alone-meet-parts
kind: issue
title: An n-ary intersect ends at the first pair it judges empty, so a leaf whose boxes alone hand on two members apart leaves another record
status: open
opened: 2026-12-24
priority: P2
---

Found by a review of PR 10503. `nary.rs` judges each pair of members whose
hulls meet before the fold. A union's or a subtract's judgement of two members
apart is clear, and the fold goes on without it. An intersect's is
`BooleanResult::Empty`, and the run ends there, as empty.

Over a leaf whose boxes hand on such a pair and whose witness's do not, the
leaf ends at the judgement and the witness at a fold step. Both are empty. The
records differ, so the leaf is refused.

**Red row**: `editor-core`'s
`review_10503_poses_interval::an_intersect_whose_first_two_members_stand_apart_holds_its_record`
(ignored, on this row).

**Why it was not cured there**: `Empty` does not say why. Two members that
touch are empty as well, and that pair stands. So the judgement has to say
that its two members are apart, or the fold has to go on past an empty one,
which moves the stage at which an `f64` run says it ended.
