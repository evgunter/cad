---
id: a-loft-refuses-every-boolean-with-its-own-copy
kind: issue
title: A loft refuses union, intersect and subtract with its own copy, ShellWitnessExhausted after fourteen seconds
status: open
opened: 2026-12-29
priority: P1
cost: M
---


`A ∪ A`, `A ∩ A` and `A ∖ A` of a loft and the same loft built again refuse
`ShellWitnessExhausted`, `on_boundary` 18 and `in_band` 4, on two lofts tried:
squares of half-width 1, 1.3 and 1 at `z` 0, 0.5 and 1 (13 to 14 s in release),
and a lofted cylinder of radius 1, 4 long (13 to 14 s at opt level 1). Measured
2026-12-29 at ε 1e-9 on PR 11582, which changes nothing on this path.

The witness that stays open reads a point of the shell 7.5 ε from a spline face
(1.3 ε on the cylinder), in band, where the point is on it: the ladder of
candidates has no other left. A box and its copy answer.

`work/nearcopy/a-pair-of-spline-faces-that-only-touch-is-taken-for-one-that-covers.md`
names the same refusal for a lofted cylinder, for another question.

**Priority.** P1: a part placed on its own copy is a mistake a user makes and
wants told of, and it takes a quarter of a minute to say nothing.

**Done when** both lofts answer: the loft, the loft, and nothing.
