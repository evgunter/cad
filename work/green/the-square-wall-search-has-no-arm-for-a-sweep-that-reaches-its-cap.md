---
id: the-square-wall-search-has-no-arm-for-a-sweep-that-reaches-its-cap
kind: issue
title: square_search::the_square_wall_arm_agrees_with_the_traced_section calls a capped refusal a mismatch: the gap sweep's Spent has no arm there
status: open
opened: 2026-12-25
priority: P3
cost: E
---

## Finding

Red on main 5b59335ed9 at `CAD_FUZZ_SEED=0x72aac2cb82308542`, effort 1, the
default ε: two mismatches at one pose, "the swapped order disagrees" and "not
classified". Both orders answer the same thing, `Section::Spent`: the critical
gap's sweep read its 16,384 cells (`GAP_CELLS`,
`crates/geom-brep/src/pair_section/gap.rs`).

The pose is a pipe of the tube's own radius (0.1369) laid along the core
circle's tangent (R 0.1704), its axis 5.3e-9 off the core. That is between ε
and Kε, so the walls all but share a tube circle.

`swapped_agrees` and `mismatches`
(`crates/topo/src/boolean/section_cert/square_search.rs`) have no arm for
`Spent`, so the search calls a typed refusal a mismatch. Not a wrong section.

**The cure** is an arm: two capped orders agree, and a capped answer is a
refusal, which the search counts. Whether the sweep should come to its floor
or a tangency there, short of its cap, is not looked at.

Not `main-red-the-square-wall-arm-search-mismatches-the-traced-section-at-a-seed.md`
(closed), which was a tube circle's top.
