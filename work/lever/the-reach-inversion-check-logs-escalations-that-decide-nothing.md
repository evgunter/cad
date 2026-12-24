---
id: the-reach-inversion-check-logs-escalations-that-decide-nothing
kind: issue
title: geom-brep: checked_above's undecided reach_inversion readings land in the escalation log though they decide nothing
status: closed
opened: 2026-12-01
closed: 2026-12-24
priority: P4
cost: E
---


## What

`geom_brep::checked_above` (`crates/geom-brep/src/reach.rs:191`) checks that a
bound from above read off the faces' covers is not short of the bound from
below. It decides `reach_inversion` through `decide_reported`
(`crates/geom-brep/src/reach.rs:196`). A definite Negative drops the bound
from above and is counted; anything else keeps it, an undecided reading
included.

So an undecided reading changes nothing the caller returns, but it is
recorded in the escalation log like any refusal's cause. On the
contact-edge corpus at 1e-9 that is 19 escalations (measured on PR 7262,
head `0b4b328a92`):
- `contact_edge_must_carry`: 7;
- `review_contact_edge_must_carry_r1_probes`: 4;
- `review_contact_edge_must_carry_r2_probes`: 8.

None of the 19 is an inversion.

Two kinds of reader look at that log:
- a refusal's recourse picks a culprit among the escalations;
- the memo-hit asserts compare two runs' logs.

The first may name a check that refused nothing. `k_stats::unlogged`
(`crates/geom-core/src/k_stats.rs:776`) keeps a reading out of the log,
but it needs a ledger row in `docs/predicate-dimension-audit.md` that
argues why.

## Fix shape

Decide whether the backstop's reading belongs in the log. If it does not,
read it through `check_unlogged` under a new ledger row, or as a plain
comparison of the two lengths against the band's width with no sign.

## Done when

An undecided `reach_inversion` reading appears in no escalation log, or
a ledger row argues why it should.

## 2026-12-04: `checked_above` is gone, and three successors had the same shape

PR 7262's fix pass removed `checked_above` and its `reach_inversion`
reading. The pair's delta review found the defect minted again, three
times (reviewer r1 D3, demonstrated; reviewer r2 N3, by inspection):

1. `ReachBounds::above` decides `reach_fold_binds`
   (`crates/geom-brep/src/reach.rs`) to learn whether the fold's cap is the
   reach. Anything but a Positive reads the cover and takes the nearer of
   the two bounds from above.
2. `cover::holds_points` decides `cover_holds_point`
   (`crates/topo/src/cover.rs`). Anything but a Positive keeps the cover.
3. `cover::sphere_window` reads a lifted cover
   (`props::image_with_tips`, the boundary's material sign, the chart
   trim). Where it reads no window, the face's cover is the sphere's whole
   cover, looser and true.

An undecided reading at any of the three decides nothing, yet it landed in
the escalation log. r1's tally on the fix head: 8 `reach_fold_binds` and
4 `cover_holds_point` escalations, all in
`splitting::finish::smooth_arm_rows::a_refused_pairing_ends_as_the_pairing_decision`.

**Done at the three sites, on PR 7262.** Each runs its read in a detached
frame and splices it back with `k_stats::splice_superseded`. The verdicts
are kept, and only the escalations the outcome did not rest on are
dropped. `sphere_window` keeps its whole log where it reads a window.
That is the door `splice_superseded` was made for: "an escalation the op
went on to overrule", whose superseding the caller argues at its own
site. Each site argues it in a comment. No ledger row is needed, since
these readings are not taken outside the log, and their verdicts stay
in it.

The row stays open: the class (a check whose undecided reading decides
nothing, decided through `decide_reported`) has no gate, and these three
were found by review. Done when a gate or a census holds it, or a ruling
says review is the guard.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).

- 2026-12-23 (`boxes/one-chart-window`): the third successor is gone.
  `cover::sphere_window` is deleted, and the window that replaced it
  decides nothing at a band.

## Closed (2026-12-24, tracker clean-up): fixed

`checked_above` and its reading are gone, PR 7262 superseded the escalation at each of its successors, and `sphere_window`, the third, is deleted. The row stayed open only for a gate on the class, which nobody has specified in the three weeks since; a new instance is a finding of its own.
