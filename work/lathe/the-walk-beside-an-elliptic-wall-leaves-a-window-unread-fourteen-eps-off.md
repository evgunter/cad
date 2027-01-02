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

## Done when

The seed passes, by the walk or by the row's own measure, and the cause is in the
row's doc if it is the row's.
