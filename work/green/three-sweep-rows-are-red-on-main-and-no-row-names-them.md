---
id: three-sweep-rows-are-red-on-main-and-no-row-names-them
kind: issue
title: sweep: a pin on a cube's edge, a bend at a micron and a block over a plate's top are red on main and no row names them
status: open
opened: 2026-12-26
priority: P2
cost: E
---

Three rows of `sweep`'s `all` binary fail on main at `8ac85a28f`, run at the
default ε (1e-9). None is named in a file under `work/`. No merge is bisected.

- `a_pins_gate_decides_over_a_box::a_pin_that_meets_a_cubes_edge_inside_the_box_is_left_undecided`
  (`crates/sweep/tests/a_pins_gate_decides_over_a_box.rs:138`): the row wants
  `topo::SeparatingRead::Gap` left undecided, and it was decided.
- `a_tube_over_a_box_leaves_no_reading_undecided::a_bend_decides_at_sym_at_a_micron`
  (`crates/sweep/tests/a_tube_over_a_box_leaves_no_reading_undecided.rs:91`):
  `Sym<Interval>, major ± 1e-6: the finish refuses NotFinished`, a
  `VolumeUncomputable` whose `geom_brep::ChartLoopRead::JunctionClosed` reads
  [0, 1.1336107077858382e-6] against the band 1e-9 / 1e-8.
- `cross_solid_apart::a_block_over_a_plates_top_still_refuses`
  (`crates/sweep/tests/cross_solid_apart.rs:940`): `across the arm, the base`
  answers an `UnrecordedContact` of a `ConformalPatch`, margin 0, at "their
  shared region".

Reproduce:

```
cargo nextest run -p sweep --test all --ignore-default-filter -E 'test(a_pin_that_meets_a_cubes_edge_inside_the_box) | test(a_bend_decides_at_sym_at_a_micron) | test(a_block_over_a_plates_top_still_refuses)'
```
