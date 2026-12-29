---
id: main-red-a-section-edge-imports-in-either-sense-at-1e-6
kind: issue
title: main red: a_section_edge_imports_in_either_sense holds its volume to 1e-6 of itself, which a question asked at 1024 eps does not at 1e-6
status: open
opened: 2026-12-24
priority: P2
---

Red on main at 69ea619ec1 at ε 1e-6 (the slow set), 2026-12-24, and green at
1e-9 and 1e-12.
`crates/step-import/tests/a_section_edge_printed_against_its_build_is_carried_on_it_run_back.rs`
asks its volume at `pinned_resolution`, 1024 ε, and asserts
`pad <= 1e-6 * want`: at 1e-6 it reads 11.826005 mm³ with a pad of 0.0022, and
wants 1.2e-5. The volume is inside its bracket. The row wants its question
asked at a resolution of its own (`topo::test_support::volume_at`).

## 2026-12-29: red at 1e-9 as well

The row passes at 1e-9 at 0395ab8a0e8 and fails at 2db5e2c2fe7, the merge of
PR 11224. Outside the drum, the arc printed along the azimuth: volume
11.826008150936472 mm³ against 11.82600838732815, within its pad of
1.269e-5 mm³. The pad is over the bar of 4e-6, which is 4 mm² of ε.
