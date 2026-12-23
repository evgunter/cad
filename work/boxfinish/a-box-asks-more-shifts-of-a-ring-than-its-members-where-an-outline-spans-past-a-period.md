---
id: a-box-asks-more-shifts-of-a-ring-than-its-members-where-an-outline-spans-past-a-period
kind: issue
title: The ring rule asks a box more shifts than its members where the outline is longer than a period, so the leaf's record parts from its point's
status: open
priority: P2
cost: M
opened: 2026-12-23
---

Found by the review of PR 10041; red there and at its base.

`place_ring` (`crates/topo/src/pcurves_rings.rs`) takes the candidates of
each closed channel from the `floor` and `ceil` of brackets, so that they
hold every member's. Where the outline is longer than a period and one
end of its reach passes a whole period from the ring inside the box, a
member asks fewer shifts than the box does. Each shift is a question on
the record (`ring_place_side`), so the leaf's record parts from its
point's and the leaf refuses as parted, though the deck is one.

- **Measured by the reviewer**, on a torus: a strip `2π + 0.5` long, its
  far end moving by `1e-3`: a member asks 9 shifts where the box asks 12.
  A strip within a period asks alike.
- **Pinned**, ignored while red:
  `pcurves::rings::record_rows::a_box_asks_the_shifts_its_members_ask`.

No body is known to reach it: the merge's role pass is the one caller at
a box scalar, on a sphere or a spindle sheet.

**Ask.** Leave a shift that only some members try off the record where it
reads out, or read the ring's point against the reach as one question
before the shifts are.
