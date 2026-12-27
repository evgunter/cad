---
id: a-line-sweep-compares-the-middles-of-two-widths
kind: issue
title: The random row that reads a line both ways compares two crossings by their middles, and one of them may be wide
status: open
opened: 2026-12-27
priority: P3
cost: S
---


`read_both` (`crates/geom-brep/tests/a_line_meets_a_screws_wall_in_its_section.rs`)
reads a line against a screw's wall in its flat section and again over every
turn, and asks that each crossing of the second is one of the first. It
compares the middles of the two `advance` enclosures (`found`), to within the
band's outer edge.

One of the two may be wider than that. With `CAD_FUZZ_SEED=0x8d9329753502c46f
CAD_FUZZ_EFFORT=1`, `the_section_reads_what_the_walk_of_every_turn_does` is red
at a band of 1e-9: the walk of every turn holds its one crossing in
[1.148559e-4, 1.149968e-4], 141 nm wide, and the section holds the same one in
[1.14958671486403e-4, 1.14958671486430e-4], inside it, on the same side and in
the same cell. The middles are 32 nm apart against 10 nm. Neither reading is
wrong. It is as red on main at 7ceb7ae9839 with that seed.

The seed is drawn afresh in each run, so the row fails now and then in a run
that has nothing to do with it.

## Done when

The row asks that the two enclosures come within the band of each other, and is
green at that seed. A crossing that the section puts elsewhere is still red.
