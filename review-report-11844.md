# Review of PR 11844 at 480cf569ce

**Verdict: APPROVE-WITH-FIXES** (one MINOR, a missing test). No false sign and no lost body found.

## Findings

- **MINOR** `crates/geom-brep/src/ssi/boundary.rs:418` (`partial_grid`): no
  row holds which way the grid runs. With the two counts swapped (`k` along
  the strip, 8 across) every fast geom-brep row that finished stays green:
  the count row's strip beside `u = 0` keeps its sign and its count, and the
  sign row is rescued by the square grid. That is the PR's whole gain.
  Assert `partial_grid`'s pair on a `u` strip and on a `v` strip, or `row`
  signed where the swapped grid is not. (Fault `RV_MUT=f2`.)
- **NOTE** `boundary.rs`, `a_thin_strips_partial_has_the_sign_of_the_finer_grid`:
  a hull that skips its last piece along `u` (unsound, `f6`) turns only the
  count row red, as the containment check asks only that two enclosures meet.
- **NOTE** `side_region` reads both partials of a strip and uses the one
  across. The other often has no sign and now costs the coarse grid and the
  square one. Older than the PR; reading only the one used would save more.

## Checks

- Pass outcomes on the PR's grid against main's, one binary, 360 random
  walls beside sphere, cylinder, cone and torus, weights 0.1 to 10, slopes
  with a zero at the strip's end, osculating shares, ε 1e-9, 1e-6, 1.37e-12;
  240 of them with the locus about ε from the side: no outcome differs, no
  sign is lost, no reading is off its point slopes.
- Largest offset at which a side region is still found: 31 walls, new over
  old 0.9974 to 1. At 1e-9 the run was cut off after 7 walls.
- Slow rows of topo and sweep that name a spline, loft or wall, opt 0: 599
  run, 567 pass, 12 red, 20 cut off by a time limit. All 12 are red on
  main's grid too.

## Style

- Q7, likely: `CURVED_PARTIAL_PIECES` says "the longer side", and it is the
  side with the larger share of the domain, not the longer one.
