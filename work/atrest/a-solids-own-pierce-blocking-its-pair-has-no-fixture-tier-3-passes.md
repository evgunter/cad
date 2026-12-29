---
id: a-solids-own-pierce-blocking-its-pair-has-no-fixture-tier-3-passes
kind: issue
title: The census arm where one solid's own edge pierces block its pair has no fixture tier 3 passes: its only one, a cavity crossing its wall, is now check 10's
status: open
opened: 2026-11-09
priority: P3
cost: M
---


Filed by `onecopy/shell-winding`.

## What

`topo::all contact5_gate_and_beam::a_solid_whose_cavity_crosses_its_wall_blocks_its_pair` was the only fixture for the census arm in which one solid's own edge pierces (`UnrecordedContact` `EdgeFacePierce`) block its pair with another solid. It made the census refuse that pair as `CROSSING` ("another finding reports one part's boundary crossing itself") and read no decided overlap beside the refusal. The fixture is a plate with a cavity poking out through its wall.

Check 10 used to read a shell at its first decisive witness. It now reads every witness (`stands::witness_insides_everywhere`), and refuses that body at tier 3 with `ShellWinding`, so `validate_pseudomanifold` never reaches the census on it. The test is re-pointed to the tier-3 refusal (`a_solid_whose_cavity_crosses_its_wall_is_refused_by_check_10_in_either_order`).

**Since that change, a crossing between two shells of one solid trips check 10 wherever a shell's own witness, one of its vertices or edges, winds wrong.** It does not where no place that the check reads is across: a round cavity that pokes out through its block's flat side passes tier 3 (`a-round-cavity-poking-through-its-blocks-side-passes-the-gate`). The cavity's two end arcs cross that side, so beside a second solid the body may be the fixture owed below. Not tried.

The `CROSSING` refusal itself is still asserted elsewhere, by `a_doubled_line_does_not_revert`'s coincident-wedges host (`crates/topo/tests/a_doubled_line_does_not_revert.rs`). What has no fixture is the pierce shape: one solid's own edge-face pierces, no placement read beside them.

## Owed

A fixture that tier 3 passes but whose census sees the solid's boundary crossing itself by an edge-face pierce. The likeliest is a single shell whose boundary crosses itself, which no tier-3 check reads (the embedding certificate is not built). It rests against a second solid, and the census should refuse the pair as `CROSSING` with no decided overlap.

## Evidence: a split built one shell crossing itself and the gate passed it (2026-12-22)

Found by `bypiece/split-of-overlapping-assemble` (PR 9739), which fixed
both splits; this row's owed fixture is the shell they built: one shell
crossing itself that tier 3 passes, which a census beside a second
solid could then read. Both are planar, valid overlapping `⊔`s, through
the document:

- A tube 4 × 4 × 4 with a 2 × 2 bore `⊔` a rod 3 × 3 × 2 from z 1 that
  fills the bore and reaches into the wall, split across z = 2. On main
  `2a127ebccad` each side built **one solid of one 16-face shell crossing
  itself** (the rod's section had taken the tube's bore as a ring),
  volume right (33), and the f64 and Interval gates both passed it.
- The block 4 × 4 × 4 less a blind pocket 1 × 1 from z 2 `⊔` a rod
  1 × 2 × 2 through the pocket's floor, split by the plane x + z = 3.5
  (`fixture::plane_on_frame` through (1.5, 2, 2), normal (1, 0, 1)). At
  PR 9739's first head `c1ae8c4e` side 0 built **one solid of one
  18-face shell**, 39.5 (the block's slit ringed into the rod's
  section), and `finished()` passed it at f64.

Both are now the fixtures
`a_split_of_a_rod_filling_a_tubes_bore_keeps_each_section_its_own` and
`a_split_through_a_pockets_floor_edge_inside_a_rod_keeps_the_slit_its_own`
in `crates/editor-core/tests/ops_over_an_overlapping_assemble.rs`, which
build two solids a side. To reproduce the shell the gate passes, revert
`section_loops::may_hold` to `Ok(true)`: no tier-3 check reads a shell
whose faces cross each other (no embedding certificate is built).
