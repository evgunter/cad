---
id: after-two-arcs-are-left-unread-over-a-box-a-search-spends-seconds-and-settles-nothing
kind: issue
title: Over a wide box, a circle's two halves left unread start a search that takes 8 seconds and settles nothing
status: open
opened: 2026-12-25
priority: P2
cost: M
---

**What.** Where the walk of two edges of one loop refuses, `topo::census::curved::stands_open` asks
`geom_brep::curve_pair::beside::apart_past_ends` whether the two are at least apart past their shared ends. It halves both
spans until each piece is clear or its allowance is spent. Over a box wide enough that the walk refused, it can spend all of
that and still answer nothing, and the check refuses as it would have at once.

**Measured** on the leaf switch's deletion with main `073347959b` merged, at ε = 1e-9: a plate with one hole of radius
`0.25 ± 0.24` m and its extrude, driven with one leaf allowed. The leaf refuses after 8.5 s and 109,422 numeric decisions;
with the box at `± 0.235`, which certifies, it takes 0.6 s. Stopped in a debugger, the stack inside the finish was each time

    loop_self_meetings → meet_unlogged_past → stands_open → apart_past_ends → past_ends → bisect
      → clear_of / point_clear → bisect → read_in_turn → the symbolic read

What the walk refused there was which way the hole's two arcs run, over a quotient of the radius by itself, and that is
gone (`which-way-two-arcs-of-one-circle-run-divides-a-boxed-radius-by-itself`). So this document no longer reaches the
search; any other pair that a wide box leaves unread still does.

**The question.** Whether, over a box, this search can clear a pair at a width where the walk refused it. If it can not, the
leaf should refuse at once and split, which is what settles it: the halves of the box above took 1 s between them.
