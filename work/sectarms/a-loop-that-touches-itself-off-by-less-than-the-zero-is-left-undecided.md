---
id: a-loop-that-touches-itself-off-by-less-than-the-zero-is-left-undecided
kind: issue
title: A loop that touches itself along a run is left undecided where its corners stand less than the zero off and each end of the run is read by half
status: open
opened: 2026-12-30
priority: P2
cost: M
---

Found by the second review of PR 12231. Check 9's self-meeting arm reads the two
ends of a run together (`crates/topo/src/loop_crossing.rs`, `Squeezed`): each
says whether void may stand between the two passes, and whether face may. Where
the corners stand less than the zero off, one end may show the void and leave the
face in band, and the other the other way about. No two ends then agree on
anything, and the loop is `LoopSelfMeetingUndecided` on the margin that was in
band.

Before the ends were read together each needed one of the two alone, so these
loops passed, and so did loops that cross. The review's random loops with
corners up to 0.48 zeros off at 1e-9: 4 of 5000 are left undecided that passed.

The pose is `a_run_with_each_end_half_read_is_undecided`
(`crates/topo/src/loop_crossing_rows.rs`), nine corners up to 0.3 zeros off.

## Done when

An end in band is settled by what the run itself shows, such as which side of
one edge the other's far part lies on, or a line here says why no reading can.
The row above then passes the loop.
