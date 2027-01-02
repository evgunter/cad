---
id: a-steep-wall-whose-strips-do-not-settle-reads-two-hundred-times-wider
kind: issue
title: A wall of weights constant along v whose strips do not settle takes the two-way grid, and reads two hundred times wider for the same budget
status: open
opened: 2027-01-02
priority: P2
cost: M
---


Found by QUAD, 2027-01-02, measuring main before and after the week of
2026-12-26 for PR 11533. Two builds of one probe at one optimisation level, main
`f8952f50a13` (2026-12-26) and main of 2027-01-02 with PR 11666.

**The body** is the disc segment of
`crates/topo/tests/a_spline_walls_volume_holds_at_every_degree.rs`,
`segment(&wall((5, 1), [1.0, 200.0, 0.01]))`: its weights stand still along `v`
and spread over a thousandfold along `u`. Asked `V ≤ 0.9·V₀` at ε 1e-9, which
neither decides, so each spends its budget on the flux:

| budget | width of the volume, before | after | time, before | after |
|---|---|---|---|---|
| 4 M | 1.1e-7 m³ | 1.2e-6 | 3.9 s | 4.1 s |
| 16 M | 1.2e-9 | 4.8e-6 | 15 s | 26 s |
| 64 M | 1.1e-10 | 2.1e-8 | 50 s | 103 s |

**Why, by reading.** Such a wall had an arm exact in `v`, whose rounds cut `u`
alone. Commit `9cb6f23da7c` took it away: a cell is read by its strips (`Strips`,
`crates/geom-brep/src/props/quad/rational.rs`), and where their series does not
settle the cell takes the grid's rounds, which cut both ways. Past degree 4 the
high-order rule declines it too. That it is the strips that decline here was not
run.

**What it costs.** A claim at the volume of this wall, and of the (11, 1) one of
the same weights, was told what it would hold at within a question's constant
and now ends undecided, whatever is done about areas. A spread like that is a
steep wall, and not one that a loft makes.

**Done when** a cell whose strips do not settle refines along `u` alone, or its
strips are cut until they do, and the table's last row is back.
