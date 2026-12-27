---
id: where-a-corner-is-cut-anew-is-read-off-middles-so-a-box-can-cut-it-elsewhere-than-its-nominal
kind: issue
title: Where a doubted corner is cut anew is read off middles, so a box can cut it elsewhere than its nominal and part with nothing open
status: open
opened: 2026-12-27
priority: P2
cost: M
---


By reading, beside the cure of
`main-red-an-edge-face-search-over-a-wide-box-reads-an-edge-enter-where-its-nominal-does-not`. No pose
was looked for.

Whether a corner's cut is in doubt is asked of the values (`Around::doubts`,
`crates/topo/src/star/place.rs`). What follows is read off the middles of enclosures, and leaves
nothing on the record:

- **Which of two gaps as wide as each other takes the new cut** (`widest`, the first of the widest). A
  straight corner beside a face square to it leaves two gaps of a quarter turn each, so the pick is by
  rounding at the nominal, and by the middles' own error over a box. The two cuts are a quarter turn
  apart.
- **Which other corners are cut again with a doubted one** (`Star::cut_again`): those whose plane lies
  along its plane to under the band's escalation (`Beside::lies_along`), read on middles. Over a wide
  box the middles of two copies of one plane can stand further apart than that. In the row above such
  an error was up to 4.4e-5.
- **Whether each new cut reads clear** (`dividers`), without which the corner keeps the walk's.

All three are reached only where a cut is in band at every member, so the box has to hold a pose whose
members are each in doubt. There a box that cuts elsewhere than its nominal reads other directions, and
the leaf is refused as parted and never split.

**Closes when** a box cuts such a corner where its nominal does, or a row shows that none can be reached.
