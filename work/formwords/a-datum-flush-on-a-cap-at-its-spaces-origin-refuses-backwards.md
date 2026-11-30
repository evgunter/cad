---
id: a-datum-flush-on-a-cap-at-its-spaces-origin-refuses-backwards
kind: issue
title: A datum flush on a face through its space's origin (New plane on a part's bottom face) refuses Backwards at both senses
status: open
opened: 2026-11-30
priority: P1
design: false
---


Measured by a designer on origin/main `0fc90cc19a`. A datum is plane-mated by
`MateTool` flush on `boss_on_block`'s copy, at its Start cap (z = 0) with no
offset. It refuses `MateFault::Backwards` at both senses, and its recourse
names the orientation already written (`orient == write`). The same datum with
a 0.005 offset lands, and so does one flush on the End cap. So New plane on the
bottom face of a part at the origin, the commonest datum there is, fails.

The cause is the one in `a-datum-mated-on-a-datum-at-zero-levers-its-pole-over-nothing`:
- the datum's arm is 0 (`arm_of`, crates/editor-core/src/mate/solve.rs);
- `Margin::levered(chord, 0)` reads Zero (`least_turn_minted`, crates/geom-core/src/linalg/rigid_motion.rs);
- so the result is `Opposed`, then `Backwards`.

The design answer is the `[ev]` PR that adds "a datum decides nothing alone" to
`[placement.datums]`. First, write a red row beside
`datum_review_a::a_datum_mates_on_a_datum_at_zero_by_every_kind`.
