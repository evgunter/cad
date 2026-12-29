---
id: main-red-a-corner-with-a-round-rim-builds-no-case-at-one-seed
kind: issue
title: Main red (slow set): a corner with a round rim builds none of its nine cases at one seed
status: open
opened: 2026-12-29
priority: P3
cost: E
---


`a_corner_with_a_round_rim`
(`crates/sweep/tests/a_reach_holds_every_point_its_blend_changes.rs`) is red at
ε 1e-9 with seed `0x00f96e7c0c5fa25e`, on main at e577db2b494 as on PR 12084's
branch: all nine cases that it draws answer `UnbuiltEnd`, so it has asserted
nothing. This is a floor on a sampled sweep, which
`docs/prompts/implementer-discipline.md` (section 8) says not to mix with a
varying seed.

**Owed:** a case that builds, written as a fixture, and the sweep left to
search. If nine refusals in nine is more than bad luck, say why.
