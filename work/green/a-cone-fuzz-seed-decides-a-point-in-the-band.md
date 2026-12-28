---
id: a-cone-fuzz-seed-decides-a-point-in-the-band
kind: issue
title: At one seed cone_fuzz decides a point that stands in the band's gap off the cone
status: open
priority: P2
cost: E
opened: 2026-12-27
---

`topo`'s `boolean::cone_fuzz::the_consumers_paths_never_contradict_the_exact_oracle`
(`crates/topo/src/boolean/cone_fuzz.rs`) draws its cones at random and fails at the seed `0x00000b060a65b692`,
effort 1, on plain main at e89bcab3980
([run](https://github.com/evgunter/cad/actions/runs/52040399787)), at its own 1e-6 pass:

> ε 1e-6, cone 11, offset 3e-7 (escalate 1.5e-6), offset probe 11
> [-0.6878182182302592, -0.24250005769756539, -0.4675020563582949]: the cone reads Out, exactly Out, flipped by a
> 8.484e-7 m deviation: decided in band

The published row says the same of that probe. **Both answers agree with the exact oracle.** What the test
objects to is that they were given at all: a move of 8.5e-7 m, less than the band's, would flip them.

**Not looked at**: whether a reading decides on a margin that it should have escalated, or the test's own
`in_band` counts a deviation that the readers do not owe.

It is not the drawn cone that bounds no one material, which other seeds of the same test fail on:
`work/splitdoor/the-cone-fuzz-draws-a-cone-bounding-no-one-material-at-a-seed.md`.

**First step**: replay the seed and compare the margin that the cone's reading decided on with the deviation
that the oracle reports.

**Closes when** the seed passes, by whichever of the two was wrong.
