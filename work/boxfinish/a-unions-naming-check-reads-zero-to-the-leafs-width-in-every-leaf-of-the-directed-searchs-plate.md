---
id: a-unions-naming-check-reads-zero-to-the-leafs-width-in-every-leaf-of-the-directed-searchs-plate
kind: issue
title: A Union's naming check reads [0, w] at every leaf of the directed search's plate, so its level drive certifies nothing and the row takes 70 s
status: closed
opened: 2026-12-06
closed: 2026-12-06
priority: P2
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

P2 M until M24c says which it is (a wrong refusal over a box is P1 by this track's other rows). Not parked on the read door until then, though it is likely one of the sites that row re-judges.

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

