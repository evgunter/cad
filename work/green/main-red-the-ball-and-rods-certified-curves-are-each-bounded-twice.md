---
id: main-red-the-ball-and-rods-certified-curves-are-each-bounded-twice
kind: issue
title: main red at 1e-9: the unit ball and the rod's union bounds each certified curve's speed twice
status: open
opened: 2026-12-27
priority: P2
cost: M
---

`sweep`'s
`a_ball_and_rod_boolean_reads_what_its_doors_keep::the_unit_ball_and_the_rod_read_what_their_doors_keep`
(slow set) fails on main `221dbb2a461` (release profile, a local run, ε 1e-9, `--exact`) at `:120`:

    certified: SpanCuts { spans: 3984, again: 1992 }

The row asks for `again: 0`: the gate reads each of the result's spline edges
at `Interval` as the one curve the edge holds, so that no knot span is cut
twice. Here exactly half are cut again, as if each certified curve were bounded
twice from the start.

- **Alone and in a full run alike**, so it is not another test's work.
- **Not read:** which reader holds a second copy of the curve, when it turned
  red, the other two ε, and the `test` profile that CI builds.
- **Found by** IMPORTGATE while placing PR 11639's reds. That PR's head gives
  the same counts.

**A cure** has the second reader use the first's bound. Raising the pin would
only hide the work.
