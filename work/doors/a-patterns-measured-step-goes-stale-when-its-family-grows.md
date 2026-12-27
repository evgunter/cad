---
id: a-patterns-measured-step-goes-stale-when-its-family-grows
kind: issue
title: "A pattern of a family writes its measured spacing as a number, so its copies overlap unsaid once the family grows"
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Found by the review of PR 11186; the first case is main's too.

The pattern tool measures how far a copy must move to clear the family, and
writes that as a number.

- *A larger count.* A row of three boxes, 20 mm wide and 50 mm apart, is
  patterned along itself: 0.1512 m is written. The row's count typed to 4 needs
  0.2137 m. The copies overlap by about 19 mm (by arithmetic), and the product
  gathers without a word.
- *An end member that comes back.* With member 0 or 2 cut away whole, 0.0887 m
  is written. Once the cut is deleted, 0.1512 m is needed: an overlap of 9 mm.

A number that a person typed ought to stay. This one the tool chose. Either the
step follows the family, or the product says that copies of one pattern overlap.

The probes are on `analysis/doors/pattern-of-any-family-probes` (`fxprobe` in
`crates/viewer/tests/pattern_of_a_pattern.rs`), which is not for main.
