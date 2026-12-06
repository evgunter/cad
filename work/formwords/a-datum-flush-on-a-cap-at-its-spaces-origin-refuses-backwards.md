---
id: a-datum-flush-on-a-cap-at-its-spaces-origin-refuses-backwards
kind: issue
title: A datum flush on a face through its space's origin (New plane on a part's bottom face) refuses Backwards at both senses
status: closed
opened: 2026-11-30
priority: P1
closed: 2026-11-30
branch: formwords/datum-carriage
pr: 7922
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

## Closed

2026-11-30, on `formwords/datum-carriage`. A datum mints its turn deciding
only its pole over the session box (`Chart::selected_of` under
`datum_selection_pole`), and its value keeps the chart undecided beside its
frame (`mate::DatumFrame`) for each reader to decide where it uses the turn.
The datum flush on the start cap at `z = 0` lands at both senses
(`datum_review_a::a_datum_flush_on_a_cap_through_its_spaces_origin_lands_at_each_sense`),
and a cube rested on its `xy` plane and a boss drawn on its frame build
(`datum_carriage::a_datum_flush_on_a_cap_at_the_origin_carries_its_readers`).
