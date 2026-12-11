---
id: a-corner-curves-return-into-r-is-guarded-twice-and-reached-by-no-row
kind: issue
title: A corner's other edge coming back into R after leaving it is refused by walk_from_vertex's gone and, for a curve beside a curve, by leaves_curve's column advance; no row reaches the return, and dropping both leaves every row green
status: open
opened: 2026-12-03
priority: P3
cost: E
---


## Finding

Found by EMBEDCHART's node-corner fix pass (PR 8052), running the
reviewers' surviving mutants after `leaves_line` and `leaves_curve`
were given one piece walk (`walk_from_vertex`, `crates/topo/src/injective.rs`).

Three guards keep a corner's other edge, read leaving the vertex,
from being read where it comes back into `R` after leaving it:

- `walk_from_vertex`'s `gone` (both readers): a piece meeting `R`
  after one that missed it refuses;
- `leaves_curve`'s column advance (a curve beside a curve): one strict
  sign over the run, so having left the columns, which are `R`'s
  extent on that axis, the edge does not come back into them;
- the height's own rate, which keeps the edge on the face's side only
  while it is in the columns.

Mutants, on the 331 corner rows of `topo`'s presentation suite and
`corners_of_two_conics_are_read_as_their_loops_at_random` at seeds
`0x181edd7b2c5eee4f`, `0x1028a234c56bf30d`, `0x9e3779b97f4a7c15`:
`gone` dropped, green; the advance dropped (or not read at all),
green; **both dropped, green**. So no row reaches a return.

Why none does: a conic other edge that leaves `R` and comes back
into it moving onto the face's side, without passing the vertex again
(its loop is simple), ends inside `R` (a vertex the corner's reach
refuses, `only`) or crosses another edge. That is an argument over
conics. A chart curve that is no conic's image (a projected or spline
row, a helix on a cylinder within one copy) is not covered by it, and
there the guards are what stands.

To close: a fixture whose other edge leaves `R` through a column end,
turns, and re-enters `R` below the curve continued moving up, ending
outside `R` (a projected row, or a spline image), red with `gone` and
the advance both dropped; or an argument that covers every row kind.


## The fuzz draw changed under this row's seeds (2026-12-05)

From ONEROUND's system-libm unit (PR 8258). `test_utils::fuzz::Rng::log_uniform`
reads `libm::pow(10, range(libm::log10(lo), libm::log10(hi)))` from that PR
on, where it read std's `powf`/`log10` (the system libm); about one draw in
ten changes in its last bit, so a recorded seed can draw another input than
it did. Each seed this row records was replayed with the row's test on main
at `f7619cccd` (before) and on PR 8258's fix head (after), at the default ε,
1e-6 and 1e-12 (a test that sets its own band reads it at every row), on
glibc 2.39; red/green before → after, and whether the output is the same:

- `corners_of_two_conics_are_read_as_their_loops_at_random`, `CAD_FUZZ_SEED=0x181edd7b2c5eee4f` (effort 1): default: green → green, 1e-6: green → green, 1e-12: green → green.
- `corners_of_two_conics_are_read_as_their_loops_at_random`, `CAD_FUZZ_SEED=0x1028a234c56bf30d` (effort 1): default: green → green, 1e-6: green → green, 1e-12: green → green.
- `corners_of_two_conics_are_read_as_their_loops_at_random`, `CAD_FUZZ_SEED=0x9e3779b97f4a7c15` (effort 1): default: green → green (output differs), 1e-6: green → green (output differs), 1e-12: green → green (output differs).

No seed of this row draws a different input that is red: every red above has the same text on both sides, so its recorded input stands as written.
