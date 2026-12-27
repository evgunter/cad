---
id: main-red-a-shared-runs-members-disagree-with-the-box
kind: issue
title: main-red: a box says that two boundaries share no run where every member of it says that they do
status: closed
opened: 2026-12-26
priority: P1
cost: M
closed: 2026-12-27
---


`census::ladder_question_rows::two_boundaries_that_share_a_run_record_what_every_member_records`
(`crates/topo/src/census/ladder_question_rows.rs:233`, slow set) fails at its
final assertion, `holds_beside("shared_edge_run", 600)`, with one case `parted`,
one `beside` and one `wrong`, where all three should be 0. The draw is seeded, so
the failure is the same each time.

- **Seen** in the slow-set jobs of PR 11746 (run 52022849756, on main
  `3d0747f69d2`) and PR 11734 (run 52028354975, on main `9822de372da`).
- **Not theirs.** Both PRs' runs before it passed the row (52020492347 and
  52020420382, on main about `44413e61c1b`), and neither changed Rust of its own
  in between, only what it merged from main.
- **So main broke it between `44413e61c1b` and `3d0747f69d2`.** PR 11713 is the
  likely one, not confirmed: it changed how a stored direction is made a unit
  vector, and the row builds its lines and circles from such directions. PRs
  11177 and 11753 merged in the same span.

In the `wrong` case the box answers that the two boundaries share a run, and a
member of the box answers that they do not:

```
[[Straight([[(0, -3e-8, -1), (0, 3e-10, 1)], [(0.5, -0.001, -1), (0, -0.001, -1)]])],
 [Straight([[(-0.5, 0, -1), (0, -0, 1)], [(0, 3e-10, 1), (0, -0, 1)]])]] ±9e-11
at -9e-11: false (RunShared, Negative) / the box: Some(true) (RunShared, Positive)
```

**The words above are the wrong way round (BOXFINISH, 2026-12-27).** The row
prints the box first: the *box* says "no run" and the *member* says "run".

**The box is the one that is wrong.** The two lines lean by 0.002, overlap by
30 ε, and stand 0.3 ε apart or less all along the overlap. By C5 that is a run
(`EdgePairPose::Overlap` past the band, `EdgePairPose::Offset` zero at both
ends). Every member read says so, the witness among them.

**Why.** Over ± 0.09 ε the offset at one end of the overlap encloses 0 to
1.24 ε, across the band's zero. `curve_pair::pose` holds that reading open and
lets the tilt answer, and the tilt says a crossing. The two do meet, so
`curve_pair::meet` is right that they do, but its answer names no run, and
nothing says that a run was left open. `pose::run_left_open` exists to say it,
and its doc asks each caller that acts on "no run" over a box to ask it.
`census::shared_edge_run` does not. It takes `Interior::overlap` as `false`,
and records `RunShared: Negative` with no escalation.

**PR 11713 uncovered it and did not make it.** On its merge `57c015e2e1b` the
box answers "no run" to this pose; on that merge's first parent `144e0bd7a6c`
the meeting refuses the box, which splits. The same draw of 200,000 poses finds
637 such false answers on the parent and 472 after. At ± 0.06 ε the box says
"run", so one split is enough.

**How far it reaches.** Over 400,000 drawn pairs of lines, 190,432 boxes said
"no run": 926 of them falsely, and those are exactly the 926 at which
`run_left_open` holds something open. In none did the witness agree with the
box, so no false certificate was found: the leaf parts from its witness. That
is by draw and not by proof. A parted leaf is refused for good.

**Other readers of the same `false`** (`Interior::overlap` over a box, by
reading, none tried): `lines_meeting`, `pair_curved_edge_edge`, `edges_meet`,
`edges_are_one_path`, `share_a_run`, `curved_overlap`. PR 11208's branch at
`adf3fe060f7` leaves `shared_edge_run` as it is and has the same 472.

**The cure is on the branch `boxfinish/a-bound-is-read-at-its-number`**, which
closes this fault under another name
(`work/onecopy/a-meeting-over-a-box-decides-no-run-where-a-member-shares-one.md`):
the pose asks itself whether a member may run, before it answers that two lines
cross or offers no point. At `e5a37d661cb` the pose above is refused over ± 0.09 ε, and the
400,000 draws give no box that answers against a member, where main gives 926.
The boxes refused go from 205,708 to 206,453, and those that say "run" from
3,860 to 4,041.

**Production reaches the question over a box, so this was P1.** `flush_at_rest`
(`census.rs`) asks `shared_edge_run` of two aligned faces on one carrier, and the
document's product check calls it at every scalar
(`crates/editor-core/src/product.rs`). A wrong *yes* takes the pair on to
the area readings, and a wrong *no* drops it. No document that reaches the case
is known.
