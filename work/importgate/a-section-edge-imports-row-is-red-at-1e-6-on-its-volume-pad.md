---
id: a-section-edge-imports-row-is-red-at-1e-6-on-its-volume-pad
kind: issue
title: Main red at eps 1e-6: a_section_edge_imports_in_either_sense caps the volume pad at 1e-6 of the volume, and the pad there is 1.8e-4 of it
status: open
opened: 2026-12-24
priority: P1
cost: E
---

Found by ONECOPY's `onecopy/moved-bodies` lane, running `step-import` at every ε. Red on main `0c4668fa6`'s own sources, the row PR 10227 added:

    CAD_TOLERANCE_EPS=1e-6 cargo nextest run -p step-import --ignore-default-filter -E 'test(a_section_edge_imports_in_either_sense)'

> outside the drum, the arc printed along the azimuth: volume 11.82600524646786 mm³ against 11.82600838732815, pad 0.002165490362525456 mm³

The volume is right: it is 3.1e-6 mm³ from the reference and the pad holds that. What fails is `imported`'s `pad <= 1e-6 * want` (`crates/step-import/tests/a_section_edge_printed_against_its_build_is_carried_on_it_run_back.rs`), a cap that does not move with ε. It holds at 1e-9 and 1e-12.

**Owed.** A cap that follows ε, or the reason the pad should be that narrow at 1e-6.
