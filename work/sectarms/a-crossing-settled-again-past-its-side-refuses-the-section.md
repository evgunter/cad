---
id: a-crossing-settled-again-past-its-side-refuses-the-section
kind: issue
title: Two long walls that cross refuse SeedOffDomain: their crossing, settled again, stands 7e-12 m past the side it is on
status: closed
opened: 2026-12-28
closed: 2026-12-29
priority: P0
cost: E
---

Two spline walls 20 m long and a metre wide, crossing along their length at
1.1 rad, refuse their section `SsiError::SeedOffDomain { margin: −7.2e-12 }`
at ε 1e-9, in all five placements tried. They read one branch before PR 11605
(33a3f5633c1; its first parent reads it, by bisection).

A crossing of the boundary pass stands on a wall's side and is kept to ε. The
march settles its seed again before its first step. Since PR 11605 a settle
also asks its state's place, so it corrects a crossing that it used to leave,
and the state can land past the side by a part of ε. The exit then reads it as
outside the domain (`RectExit::seed`, `crates/geom-brep/src/ssi/march.rs`).

At 1.37e-12 a tube crossed by another, 100 times the size
(`tube0-0.6-1.57x1e2` of PR 11574's review), refuses the same way in one
placement of five, 1.9e-14 m outside, since PR 11815. `main-red-two-node-rows-settle-their-seed-outside-the-domain-at-the-least-epsilon`
(GREEN) reads as the same thing at 1e-14 m.

That tube's other four placements are lost at 1.37e-12 by something else, PR
11224 (2db5e2c2fe7): `RefinementExhausted` at 20,000 samples, `Stalled`.

## Done when

A seed inside the domain and within ε of the locus, whose settled state is
outside, is marched from where it stands, with the long pair as a row.

2026-12-29: done, in `march` (`crates/geom-brep/src/ssi/march.rs`). The long
pair reads in both orders and five placements
(`pair_section::spline_pair::turned_rows::long_thin_walls_section_from_end_to_end`).
The tube's four other placements are
`a-tube-crossed-by-another-at-a-hundred-metres-refines-past-its-samples-at-the-least-epsilon`
(SECT).
