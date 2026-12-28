---
id: a-bore-and-its-full-turn-mate-do-not-unite-since-10991
kind: issue
title: A bore and its full-turn mate no longer unite: an arc is left Unplaced since a tie is read no farther than both sheets run (PR 10991)
status: open
opened: 2026-12-26
priority: P0
cost: M
---


A collar and the shaft that fills its bore, flush over a full turn, refuse
their union with `LineMaterialUnread { why: Unplaced }` at ε 1e-9. They
built before.

**Bisected**, each side from its own binary: green on `ae439362674`, red on
the merge `7fea6952022` (PR 10991, "a tie is read at the corner's reach").
These rows of `sweep`'s slow set turned with it:

- `rest_mate_every_op::full_turn_bore_unions_are_the_closed_form`
  (r 0.5, length 1, azimuth 0, turned 1.1 about (1, 2, 3));
- `full_turn_bore_mate::a_bore_split_on_its_own_carrier_unions_off_the_seam_at_every_span`
  (azimuth 60°, turned 0.7 about x through (1/4, -1/2, 1/8));
- `a_section_a_few_eps_wide_is_cut::the_pieces_of_a_corner_12_eps_wide_hold`
  ("Corner, 12 eps wide: a flush Boolean refuses"). Whether the cause is the
  same is not traced.

By reading, and not traced: a reference is now read no farther than both tied
sheets run, and here no other sheet answers for one arc, so it stays without
a side. A SECTARMS lane traces which arc, and builds the cure if ATTEMPTS has
nobody free for it. The rows were not run at 1e-6 or 1.37e-12.

Done when the three rows are green at the three ε.
