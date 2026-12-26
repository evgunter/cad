---
id: two-cylinders-past-1e153-metres-answer-the-wrong-section
kind: issue
title: Two crossing cylinders of radii past about 3e153 m answer a section with components missing, where squares overflow
status: open
opened: 2026-12-24
priority: P3
cost: E
---


`pair_section` of two crossing cylinders, posed directly and scaled, gives
one section at 1e100 m and another from about 3e153 m: two components
become one or none, with no refusal (about a quarter of 500 random poses
at 1.3e154, all the rest the same or refused). The
discriminants' squares overflow there, so margins are infinite, hence
definite.

It is far past the stored-extent bound, which a run's bodies are asked at
the door, so only a caller of `pair_section` itself reaches it. The sphere
× torus pose refuses the same shape through a size read
(`TorusPoseRefusal::CoreDistance`), which is the fix's pattern.

The review of `oneround/world-differences` compared poses scaled between
1e140 and 1e155 m with their own answers at 1e100 m, and found more. Which
of these are wrong is not settled: the poses are within rounding of a
tangency at that scale.

- 32 crossing cylinders and 9 sphere × torus poses answer differently
  where a rounding charge used to refuse them, 9 and 1 of them at 1e153 m.
- 23 coaxial sphere × torus poses at 1e154 m and 17 at 1e155 m answer
  differently past the size read above. The charge did not stop them
  either.
