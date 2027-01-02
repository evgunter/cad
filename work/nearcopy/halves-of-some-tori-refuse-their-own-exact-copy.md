---
id: halves-of-some-tori-refuse-their-own-exact-copy
kind: issue
title: Halves of a thin torus and of a nearly spindle one refuse every operation against their exact copy
status: open
opened: 2027-01-02
priority: P1
cost: M
---

A half of a torus cut by a plane through its hole, met with its exact copy or with one moved 0.5 ε, refuses union,
intersection and both differences: `ShellWitnessExhausted`, 12 witnesses on the boundary and none in band, no line and
no pair named. Found by PR 12141 (2026-12-29) and kept until now in the closed row
`a-ball-and-its-copy-moved-within-the-band-exhaust-their-shell-witness-since-pr-11872`, whose cure (PR 11988) leaves
it as it was.

**Measured** at the head of PR 11988, ε 1e-9, the torus about `y` cut at `x = d`, both halves:

- radii 1.02 and 1 (nearly a spindle), `d` 0.01 and 0.019;
- radii 2 and 0.05 (thin), `d` 1.94.

At radii 2 and 1, `d` 0.5, all four operations build.

Main refused all of them earlier, at the two copies of the cut edge, before PR 12141. At `Interval` the half of the torus
of radii 2 and 1 at `d` 0.5 refuses so too against its copy moved 0.5 ε along `y` (PR 12141's reading, not read again).

Which question leaves the shell with no side and no partner has not been traced.

**Done when** each half and its exact copy give the half, the half, nothing and nothing.
