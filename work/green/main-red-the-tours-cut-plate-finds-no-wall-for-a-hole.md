---
id: main-red-the-tours-cut-plate-finds-no-wall-for-a-hole
kind: issue
title: Main red: the tour's cut plate finds no cylindrical wall for its first hole, so the tour's lanes are not compared
status: closed
opened: 2026-12-25
closed: 2026-12-26
priority: P2
cost: M
---

`demos/tour/tests/lanes_at_the_nominal.rs`,
`the_tours_driven_witnesses_record_alike_at_the_nominal`, panics on main `419a6238219` before it compares
anything: `demos/tour/src/plate.rs`'s `author` asks for each hole's cylindrical face by its name's pattern
("each hole has a cylindrical wall"), and on the cut plate the answer is empty for the first hole it asks.

- The document evaluates there: the node asked (the cut that bores the holes) has no error. The plain
  plate's two holes, asked the same way in the study and in its plate, are found.
- So `cut_plate` cannot be written at all, and whatever else reads it is red or unread too.
- Seen by the row run alone, local, default ε. Last seen green in the nightly run 51731502766, on
  `977a256b551` (2026-12-25). The merges between the two are not bisected.
- Found verifying PR 11199, whose branch panics at the same place. With the cut plate left out, the tour's
  other documents (the study, its plate, the chain) record alike there.

**Done** when the cut plate is written and its lanes compared, with the merge that emptied the selection
named.

## Cured, 2026-12-26

**The merge is `5cced93e659`, PR 10961** (a cut passes on the names of the body that it cuts), found by a
bisection of main's merges between `977a256b551` and `419a6238219` with `the_cut_plate_is_its_product`.
The kernel does what that PR set out to do. The demo still spelled the first hole's wall through both cuts,
and the second cut adds nothing to its name now. `author` asks for it through the first cut alone.

With it, `the_cut_plate_is_its_product`, `the_plate_verdicts_hold_their_bits` and
`the_tours_driven_witnesses_record_alike_at_the_nominal` pass, and the cut plate's lanes are compared again.
