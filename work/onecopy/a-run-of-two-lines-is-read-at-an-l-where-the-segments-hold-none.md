---
id: a-run-of-two-lines-is-read-at-an-l-where-the-segments-hold-none
kind: issue
title: Two lines that meet at an L read as a run at one fuzz seed, and the row that forbids it goes red
status: open
opened: 2026-12-29
---


`every_reading_of_two_lines_holds_of_the_segments`
(`crates/geom-brep/src/curve_pair/lines_beside_rows.rs:733`) draws its seed
at random. At `CAD_FUZZ_SEED=0x5e480127c95d0d4d CAD_FUZZ_EFFORT=1` it fails
on main at every ε:

    no run there: an L, ε 1e-9, K 2.1: Run(Same) of Measured {
      apart: 8.44e-10, beside: 2.315e-9, offsets: [9.36e-10, 1.029e-9], … }

The two segments overlap for `2.31ε`, past the least length of a run at
`K = 2.1`. At one end of the overlap they are `1.029ε` apart, so by the row's
own rule (within `ε` at both ends) they share no run. The reading says that
they do.

Either the reading gives a run up to 3% past the zero band there, or the row
holds it closer than the reading claims. An unrelated pull request's hosted
run found it, so any run of the fast set can go red on it.
