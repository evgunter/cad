---
id: main-red-a-section-edges-wedge-imports-with-three-times-its-pad-at-1e-9
kind: issue
title: main red at 1e-9: an imported section edge's wedge has three times the volume pad that its row allows
status: open
opened: 2026-12-29
---

`a_section_edge_printed_against_its_build_is_carried_on_it_run_back::a_section_edge_imports_in_either_sense`
(`crates/step-import/tests/a_section_edge_printed_against_its_build_is_carried_on_it_run_back.rs`,
slow set) fails on main at the default ε:

    outside the drum, the arc printed along the azimuth: volume 11.826008150936472 mm³
    against 11.82600838732815, pad 0.00001269222181161169 mm³ over 0.000004

The volume is inside its pad. The pad is 3.2 times the bar (`PAD_AREA`, four
mm² to the run's ε), where the constant's comment reads at most 2.2.

It passed in the nightly of 2026-12-28 (`2d867c8eb8`, run 52231440220) and
failed in that of 2026-12-29 (`ea04d42367`, run 52457101177). `6ef5490e93c`,
built and run alone, gives the figures above. One merge between the two
nightlies to look at first is PR 11224 (`2db5e2c2fe7`), under which a fitted
section curve holds only the spans that its branch needs: this wedge's arc is
fitted so. That is a guess from its title, and nothing was bisected.

`main-red-a-section-edge-imports-in-either-sense-at-1e-6` is the same test at
1e-6, from before the bar followed ε.
