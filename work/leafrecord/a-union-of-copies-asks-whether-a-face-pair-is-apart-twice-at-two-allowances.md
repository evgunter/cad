---
id: a-union-of-copies-asks-whether-a-face-pair-is-apart-twice-at-two-allowances
kind: issue
title: A union of copies asks whether two faces are apart twice, less two allowances
status: open
opened: 2026-12-27
priority: P2
cost: M
---

**Found by reading, not run.** A union of rigid copies asks whether two faces are apart at two places, by one reader
at the bottom (`separating::apart`) and less two allowances:

| who asks | through | less |
|---|---|---|
| `Separation::apart`, of each pair of copies (`crates/topo/src/separation.rs`) | `census::faces_stand_apart`, which reads on past the directions, in depth and in plane | 2ε a face, for a plane, a cylinder, a sphere and a torus |
| the section walk, of a pair of copies that the first did not certify (`boolean::ops::walk_pairs`) | `separating::unparted` | the sweep's pad |

So a pair of faces that the first shows apart may be asked again and not be shown apart. That costs a reading and no
answer: the walk then reads the pair whole. One question has one reader, and what it allows for is the question's own
(DESIGN `[verdicts.apart]`).

`work/ciw/a-separation-test-allows-only-for-its-own-error.md` moves the walk's allowance in its step 5, which may
close this one. What that step does not say is whether the walk then reads `faces_stand_apart`, or keeps the
directions alone.

**Closes when** the two ask one reader at one allowance, or this row says why the walk's is its own; with a union of
copies that shows a pair asked twice.
