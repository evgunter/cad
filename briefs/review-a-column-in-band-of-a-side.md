# Review: PR 11028, a column in band of a chart's side is read by the collapse

Read `briefs/reviewer-common.md` first. Full review, size S. Frozen head `a6675c513d3`; compare with its merge base with `origin/main`. It mends three `sweep` rows that PR 10892 turned red.

Other agents share the machine.

## What it does

A seam's column that stands in band of its chart's side is certified by the de Boor collapse at its own value, where the certificate refused (`traversed_column` and the new `collapsed_column` in `crates/geom-brep/src/pcurve_cache.rs`). An undecided certificate of a measured line passes on to the general image, as main has it (`measured_pick` in `crates/topo/src/pcurves/mint.rs`, a comment only).

## Claims to break

1. **The bound is sound** for every value on the domain in band of a side, at `f64` and at `Interval`, on a chart whose first span is short, one with a repeated end knot, and one with separable weights that vary. Compare with a dense sampling of `S(u, ·)` against the carrier.
2. **Nothing off the domain gets through.** A value past the side in band, and one whose enclosure reaches both sides of it (`Interval`, a wide bracket). At a bracket that holds the side: which lane does it take, and is its bound still over the whole bracket?
3. **"It is a lane choice."** Both lanes bound the same thing, so in band either may be taken. Look for a reader for whom they differ: the snap that the side's lane charges is a charge that somebody may read, and a column a band's width inside the side now stands beside a rim whose image ends *on* the side. Follow such a seam to the joint checks of its loop, and to what tells whether a face's column is its chart's side (the closed form of a volume, a seam's dihedral, a glue). Say what a body with such a seam answers now, and what it answered before.
4. **`map_err(|_| in_band)`** drops the collapse's own refusal. Is the one that is kept the more useful of the two for a rational chart whose weights do not separate?
5. **The refusal past the side** names the carrier's incidence and not the side. Is that what a caller can act on?
6. **The rows.** Mutants: always the side's lane in band; the collapse with no domain check; the snap charged in the collapse; a refusal where `measured_pick` passes on. Which rows red?

## Runs

`geom-brep`'s and `topo`'s changed rows, and the three `sweep` rows if the build allows. `CARGO_BUILD_JOBS=1` for `topo`'s and `sweep`'s test builds, `CARGO_INCREMENTAL=0`, one build at a time, a target directory of your own. The author has the fast sets of the three crates at this head; do not run them again.

Verdict, findings by severity with a row each where one can be written, and what you did not run.
