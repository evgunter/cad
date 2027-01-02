---
id: a-spline-walls-import-at-the-least-eps-waits-on-its-area
kind: issue
title: A spline body's import at the least ε spends its time measuring wall areas for the inside-out check
status: open
opened: 2026-12-27
priority: P2
cost: M
---

`topo::validate::plus_v_by_sign` (`crates/topo/src/validate.rs:8609`) asks
`SignCertificate::at_round_zero_over` (`crates/topo/src/props.rs:1901`)
whether a body is inside out. Round zero reads each spline face's area
(`geom_brep::props::quad::area::area_midpoint_taylor`), to a width that goes
by ε. The question is one of sign, on a body whose volume is far from zero.

Measured on an M6 rod imported from its own STEP file, dev build, one 4-core
box. At 1e-9 a rod of twenty turns is out, back and measured in 490 s. At
1.37e-12 it was stopped after 1205 s inside this check: three stacks taken 5 s
apart were all in the area pass. A square spring of eight turns takes 295 s at
1e-9 and was stopped after 1200 s and more at 1.37e-12.

PR 11533 (open) replaces when an area is refined. Read this again after it.
`crates/step-import/tests/a_screw_round_trips.rs` (`long_ones`) leaves its long
screws out at the least ε for this, and can ask them there once it is mended.

**Since `quad/area-refines` (2027-01-02).** A sign waits on no area (`Waits::FLUX`,
`topo::props`), so the check now reads each spline face's area once, in the first
reading's blocks, whose number no ε sets, and refines none. So the width no
longer goes by ε by construction. The two bodies above were not run again, and a
first reading still costs a wall of many spans its blocks. Next step: run
`long_ones` at the least ε, and if it ends in reasonable time take the long
screws in there.
