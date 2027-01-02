---
id: the-walk-beside-an-elliptic-wall-leaves-a-window-unread-fourteen-eps-off
kind: issue
title: The walk beside an elliptic wall leaves a window unread that stands 14 ε off it, which its fuzz row is red on
status: open
opened: 2027-01-02
priority: P2
cost: M
---

`curve_face::conic_elliptic_rows::a_round_span_is_apart_where_it_is_past_the_escalation`
(`crates/geom-brep/src/curve_face/conic_elliptic_rows.rs`) is red at ε 1e-6 under
`CAD_FUZZ_SEED=0x2b9d4`, at case 888, the one seed of about forty drawn there:

    case 888, [0.07313858009757357, 0.07313858009757357], off by 0.512 ε: Walked:
    unread 0.000014296976989575599 off

The wall is round, of radius 0.073, stored as an elliptic one. The span comes within
half an `ε` of it, so the walk reads it (`cross`), and it leaves a stretch of the span
unread. The row holds each such stretch to come within `1.05 Kε` of the wall, by 65
samples of it, and this one comes no nearer than 14.3 `ε`. The seed gives the same
numbers with the reading of a span clear of the wall as it was before its ends were
asked, so that change is no part of it.

Not traced. Either the walk refuses a stretch that it could read as clear, or the 65
samples step over the nearest point of a long stretch, and the row is at fault.

**How often, and how far.** PR 12537's review drew 132 seeds at 1e-6, and 7 were red so:
0x106, 0x111, 0x306, 0x309, 0x326, 0x352 and 0x353, with stretches 10.6 to 21.4 `ε` off
(0x309, case 750, is the farthest). Twelve seeds at each of the other two ε passed.

**It is a refusal and no wrong answer.** `cross` returns an error that names each
stretch it left unread, beside the meetings that it found, so no caller takes the
stretch for clear. What is wrong is that a clear stretch refuses.

The row holds a stretch to `4 Kε` until this is mended, so that it is not red at
random.

## Done when

Each of these seeds passes with the row's bound back at `1.05 Kε`, by the walk or by the
row's own measure, and the cause is in the row's doc if it is the row's.
