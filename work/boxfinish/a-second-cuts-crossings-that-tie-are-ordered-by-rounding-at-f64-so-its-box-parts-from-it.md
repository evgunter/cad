---
id: a-second-cuts-crossings-that-tie-are-ordered-by-rounding-at-f64-so-its-box-parts-from-it
kind: issue
title: A second cut's crossings that tie along the cut are ordered by rounding at f64 and as a tie over a box, so the box's record parts from the nominal's
status: closed
opened: 2026-12-24
priority: P1
cost: M
closed: 2026-12-24
pr: 10682
branch: boxfinish/a-second-cuts-ties-are-ties
---

Found by the certification draws (`probe/leaf-draws` on
`boxfinish/probe-section-line-leaf-draws` at 622e7de6d9, never merge): 1,600
random splits, unions and subtracts of prisms over a box, judged by the
drive's own rule. On main d87b462692, eps 1e-9, 1,355 succeed over the box
and 1,282 of those certify. This row is 23 of the other 73. A draw is named
`<seed> #<index>`.

**What happens.** `SplitOrderRead::OrderU`
(`crates/topo/src/splitting/order.rs`, `lex_cmp_as`) orders two crossings of
the second cut that share their first in-plane coordinate in truth. Over the
box the difference is the zero form: the reader proves the tie and orders
them by the second coordinate. At `f64` it is rounding, 5.6e-17 to 1.4e-14 in
the 23, and the exact band takes its sign. So the record parts at a Zero
against a sign, and the leaf is refused at once: no smaller box helps.

**The box is right.** `f64`'s sign says nothing of the geometry, and in 13 of
the 23 it puts the two crossings the other way round. The module's docs know
these ties (the `det(n, m, r) = 0` circles) and say that the box refuses
them; at `Sym<Interval>` it proves them instead, and then parts.

**Pose, the narrowest box: 4 #24.** A prism on the quadrilateral of the draw,
slid along x by +-1.2e-6, split by one plane, and its lower piece split by a
second. The parting is the second split's second `OrderU`: -1.1e-16 at `f64`,
a proved Zero over the box, then `OrderV` 0.859.

**Who meets it:** a body cut twice. 23 of the draws that split a piece again.

**What may cure it:** the order asks a tie as a tie at both scalars. Two
crossings whose first coordinates agree by construction (one face's section
parallel to the frame's second axis) should not be compared by rounding.
`work/hone/interval-oblique-join-frame-ties-on-its-own-circles.md` is the
same tie at `Interval`, where it escalates.

**Done** when 4 #24 certifies.

## Closed by PR 10682

The order is gone, so nothing compares the two crossings: each face's
crossings are paired along that face's own section, and pairs that lie on
two loops are joined first. On `probe/leaf-draws`' 1,600 models, eps 1e-9,
1,377 succeed over the box and 1,319 certify. All 23 of this row certify,
4 #24 with them, and none that main certifies is lost. The same defect at
`f64` alone is `crates/sweep/tests/a_split_reads_which_piece_of_a_ring_holds_the_outer_loop.rs`.
