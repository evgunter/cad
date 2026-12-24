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
