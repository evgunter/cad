---
id: an-ops-made-cells-are-read-once-against-the-other-pieces
kind: unit
title: A shell, a split and a blend of an assembly read the cells they made once against the other pieces: a touch is recorded, an overlap from added material is a finding
status: closed
opened: 2026-12-25
priority: P1
cost: H
parent: an-op-over-an-assembly-answers-only-for-what-it-made
branch: bypiece/made-cells
closed: 2026-12-26
pr: 11151
---

Pieces (B) and (D) of
`an-op-over-an-assembly-answers-only-for-what-it-made`, which holds the
ruling (Ev, PR 7068, decision 3), the facts read on 2026-12-06 and the
probes. The rule is `docs/DESIGN.md` `[topology.tiers]` ("An op answers
only for what it made").

## What is missing

The shell, the split and the blend take an assembly whole. Each carries
the records it was handed, and nothing reads the cells the door made
against the pieces beside them:

- a split or a shell that leaves two pieces touching along cells it made
  records no touch;
- a fillet whose added material reaches the neighbouring piece refuses
  `FaceClearance`, since there is no way for a blend to report a finding
  (`work/bypiece/a-fillet-reaching-a-neighbouring-piece-refuses-its-face-clearance.md`
  waits on that).

## Done when

- One reader says of each door's result which cells the door made and
  which operand solid each result solid descends from.
- Each of the three doors reads its made cells once against the other
  pieces. A touch is the door's own record, citing the door. An overlap
  that was there in the operand says nothing new. An overlap from
  material the door added is a new interference finding at that door,
  and no refusal.
- No carried pair is read again.
- What is not read yet (curved touches, `TouchUnread::Curved`) stays
  typed and is marked *Not yet* beside the rule.

The Boolean and the editor's distribution are not in this unit: they
wait on how the kernel's Boolean answers for overlapping solids
(`a-boolean-of-a-body-whose-solids-overlap-refuses`).

## Review

Dual, letter H: it adds a findings channel and a reader that later doors
will stand on, and a missed touch is silent.
