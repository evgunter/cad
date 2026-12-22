---
id: a-unions-naming-check-reads-zero-to-the-leafs-width-in-every-leaf-of-the-directed-searchs-plate
kind: issue
title: A Union's naming check reads [0, w] at every leaf of the directed search's plate, so its level drive certifies nothing and the row takes 70 s
status: closed
opened: 2026-12-06
closed: 2026-12-06
priority: P1
cost: M
---


Found by M24b (probe lane 4, 2026-12-06; `probe/M24-REPORT.md` on `boxfinish/probe-4` at `cc1b448416`).

## What

`docm9`'s `the_directed_search_proves_ground_on_the_plate_the_level_drive_cannot` (slow set) passes, on main and with the box arm off, and takes 71.0 s and 68.9 s. Its level drive runs 51 replays and certifies nothing (0 certified, 26 refused): the Union (node 64) refuses in every replay with

```
Naming(Escalated { Indeterminate { Enclosure [0, w] }, "name_frag_on_member_edge" })
```

where w is the leaf's width, after a finish of about 420 ms (M24a: 20.9 s of the row with the arm on, 12.9 s of it finish; the body differs per leaf, only the refusal repeats). No `work/` row named the predicate.

## Why it is filed

An enclosure `[0, c·w]` that shrinks with the leaf and never leaves zero is the shape ERROR-DESIGN E12 names for an identity read twice: a margin that is zero at every member and that the value cannot see is zero. If that is what this is, the level drive refuses a plate it should certify, and the test's premise ("the level drive cannot") records the defect. If the margin really ranges over `[0, w]` (a fragment that does reach the member edge at one end of the box), the refusal is right and what is left is the cost: 51 finishes to learn one fact.

**M24c** asks which: the margin's expression, what `f64` reads at the nominal and at a corner, whether the symbolic tier is asked and what it answers, and what the read door answers if its branch builds.

## Price

P1 M, parked on the read door (M24c below: a wrong refusal over a box, which the door answers). Filed at P2 until M24c said which it was.

## M24c (2026-12-06): an identity read twice, and the read door decides it

`probe/briefs/M24c-report.md` on `boxfinish/briefs`.

- The margin is `emit_union`'s `|p - q|`, a union vertex against a member edge's end. `f64` reads exactly 0.0 at the nominal and at all six corner members taken: it is zero at every member, not a quantity ranging over `[0, w]`.
- Its form is `1/4·sqrt(1 + 8x + 8x·sin(-atan2(y, 0)) + 16x² + 16x²·sin(-atan2(y, 0)) + sin(-atan2(y, 0)))·sqrt(2)` with `y = 1/16 + x/2 + x²` and x the axis. It is identically zero once `atan2(y > 0, 0)` folds to π/2, and the tier does not fold it: asked, it climbs, proves nothing and leaves the decision undecided. A sibling decision with the same enclosure has form 0 and is proved.
- On the read door's branch (`b23c54871c`) the decision is `Zero`, the level drive certifies its one leaf in 0.89 s, and the test then fails its own premise ("the level drive certified 1 of 1 leaves under the cap, so the cap separates nothing").

So the refusal is wrong over a box (P1), the read door is what answers it, and the row is parked there. The door's PR re-cuts the test onto a plate the level drive really cannot certify, or says what the directed search is for once this one certifies; the lane was told. Not filed on its own: the tier's missing fold of `atan2(y, 0)` at a proved-positive y, and a direction that reaches a naming check through an angle and its sine (both read in this one form only).

Signed: (BOXFINISH orchestrator)

## Closed (2026-12-06, `boxfinish/read-door`)

The read door decides the Union's `name_frag_on_member_edge` margin
`Zero` over the leaf (its expression is zero at every member; the
tier does not fold it through `atan2(y > 0, 0)`; the door reads its
expression inside the band), so the level drive certifies the
plate's `[0, 32ε]` seed in one leaf. `docm9_range`'s row is re-cut to
that fact (`the_directed_search_and_the_level_drive_prove_the_plates_seed_alike`);
the row it showed, the search reaching ground the level drive cannot,
has no document now:
`the-directed-search-has-no-document-where-it-proves-what-the-level-drive-cannot`.

