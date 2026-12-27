---
id: a-union-with-its-own-operand-again-refuses-a-partner-along-the-face
kind: issue
title: A union taken again with one of its own operands refuses PartnerAlongFace
status: open
opened: 2026-12-26
priority: P1
cost: M
---

**Found** in the comparison of PR 11263 with main, on `ring_hunt corners 171`
(the review's generator, on `review/ring-goes-with-its-partner`), at `f64`,
default ε.

**The document**: `lump`, seven small prisms on one grid united one at a time,
some touching the last along an edge or at a corner; `plate`, a block less two
such cells; and `x = lump ∪ plate`, which builds (V 15.264529, 20 faces). Then
each of `x` with `lump`, all three operations both ways round, refuses
`PartnerAlongFace`: a vertex of `x` whose partner stands along a face of the
one plane both have there. `lump` is inside `x`, so the answers are `x`,
`lump`, nothing and `plate ∖ lump`.

**Main cannot be asked.** It refuses `EdgeInFace` at the plate's first cell, so
its later steps are of another plate, and with that one they build. PRs 11156,
11167 and 11263 build the cell. Whether the refusal follows the order of an
earlier join, as
`a-difference-taken-in-another-order-meets-its-own-operand-as-a-coincident-shell`
does, is not read.

**Done when** the six operations build, or the refusal is shown to be owed.
