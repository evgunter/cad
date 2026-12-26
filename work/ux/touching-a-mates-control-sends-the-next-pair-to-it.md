---
id: touching-a-mates-control-sends-the-next-pair-to-it
kind: issue
title: After a mate's sense or offset is touched, the next two picks re-seat that mate instead of adding a pair
status: closed
opened: 2026-12-25
priority: P2
cost: E
closed: 2026-12-26
pr: 11297
branch: msolve/a-second-pair-makes-the-mate-finer
---


## What

In the placement editor a mate row that a person touches is focused, and
stays so once its change has landed (`PlacementEditor::landed`,
`kept_focus`: a row that was loaded keeps its focus). So a person who rests
a block, presses `flush`, and then picks the next two faces re-seats the
first mate, and does not add a pair to it. The prompt says "Picks fill mate
1", in the panel's quiet line, and nothing on the picture does. `add a mate`
is the way past it, and nothing offers it there.

Since a second pair of picks makes the mate finer, picking two more faces is
the ordinary next step, and this is what stops it.

## Done when

- Touching a control of a complete mate does not take the next pair of picks,
  or the picture and the prompt make it plain that it will.
- Re-seating a mate by clicking it first works as it does.

## Closed (2026-12-26)

PR 11297. A mate that holds all it reads is lit when its sense or its offset
is worked, and the next picks start another pair. A click on its name, its
kind or its picks makes it the one that picks fill. The rule is the placement
editor's mate rows' alone.
