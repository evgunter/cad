---
id: the-conic-norms-halving-spins-to-its-cap-on-pieces-that-cannot-shrink
kind: issue
title: geom's conic norm halves to MOST_HALVINGS on pieces that can no longer shrink, so a sound but looser bound costs the whole cap; and two of its tightness and work paths have no row
status: open
opened: 2026-12-14
priority: P3
cost: E
---

Found by `conic/poly-sweep` (PR 9165) and its review. No answer is wrong:
every reading the cap stops is still a sound bound, and no refusal was
seen. The cost is work, and on one row a looser lower bound than the
truth allows.

## The halving cap

`geom`'s `curves/conic/polynomial/norm.rs` halves the piece holding the
worst end until that end stands within the reading's own rounding, capped
at `MOST_HALVINGS` (192). It was instrumented on PR 9165's head
`8d39bfbf8c` over sweep's default suite. The run stopped at 2,485 of 5,164
tests, so these counts are a floor. 95 refine calls in 17 tests reached
the cap, and no call short of it spent more than 135:

- **81 segment readings** (`Stop::Rounding`), in the `band_*` rows, at f64
  and at Interval alike: `band_concave_bar`, `band_dihedral_cups`,
  `band_one_cycle_members`, `band_planar_consume`,
  `band_planar_oblique_fillet` and `band_ruled_cap_ring`.
  - The worst piece is halved to a single parameter (span width 0), while
    point − bound stays a few 1e-17 above `rounding`. For example: point
    1.10769515458674e-2, rounding 3.6e-17.
  - `Segment::read`'s point value is formed as a 3-D point at coordinate
    scale (`Segment::from`), and that rounding is not in `rounding`.
- **3 calls on the least side of a circle about the section's centre**
  (`a_circle_about_the_sections_centre_reads_its_depth_exactly`). `‖h‖` is
  constant, so every piece loses `‖h‖·w²/2` alike, and about 200 pieces
  would each need about 25 halvings.
  - The least read is 0.94971 against 0.95: sound, 2.9e-4 loose. The row
    asserts only the depth, so nothing holds the least.
- **5 calls on the poison row**, where a NaN never stands within its
  rounding.
- **1 call on a fuzz sample**: 4.301199e-9 against a bound of 4.301197e-9,
  at a rounding of 3.4e-22, a collapsed piece as in the segment readings.

## What is owed

The lane drafted a fix and cargo-checked it, but no test of it ran:
- a piece that can no longer halve ends the halving;
- any NaN reading ends it;
- the least side takes the turn's lower bound as a floor, returned with
  `max()`, and stops once the floor stands within its rounding plus the
  squares' noise over `‖h‖`.
Also owed: the segment's point rounding carried into `rounding`, and a row
that asserts the least side on the concentric circle.

## Two paths with no row (review notes N16 and N17)

- **N16.** A segment's point value is read from one regime, which is
  tightness only, because the point only feeds the stop test. The row that
  would hold it: a segment whose reach straddles an end, asserted at
  rounding slack.
- **N17.** `enough` is ignored. That costs work only: ignoring it can only
  halve more, never loosen. The row that would hold it: a halving-count
  assert on the concentric-circle row.
