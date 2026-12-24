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
at 1.3e154, none at 1e153, all the rest the same or refused). The
discriminants' squares overflow there, so margins are infinite, hence
definite.

It is far past the stored-extent bound, which a run's bodies are asked at
the door, so only a caller of `pair_section` itself reaches it. The sphere
× torus pose refuses the same shape through a size read
(`TorusPoseRefusal::Size`), which is the fix's pattern.
