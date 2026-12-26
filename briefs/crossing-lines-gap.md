# Two crossing lines' gap is read as a distance, and not over their sine

You are the implementer. **Read first, in full** (again, if you were compacted): `CLAUDE.md`, `docs/prompts/implementer-discipline.md`, `docs/prompts/ci-and-merging.md`. This brief has only what is particular to the unit. No commit carries a Co-Authored-By trailer, and no report names a model.

**The rows:** `work/oneround/two-crossing-cylinders-gap-rounds-over-their-axes-sine.md` (P1), and `work/oneround/a-quotient-by-a-decided-sine-rounds-past-the-floor-on-the-definite-arm.md` (P2), of which only the ray's half is left. Branch `oneround/crossing-lines-gap`, from the newest `origin/main`.

## The setting

At `f64` nothing holds, combines or decides a rounding bound (Ev, PR 8299). Rounding is accounted for by the admission rule (`crates/geom-core/README.md`, "Float rounding"), and that covers a short chain and no quotient by a sine that may be small. Two readers still take the gap between two lines as `w·n̂`, with `n̂` the cross of their directions over its length, so the gap's rounding is divided by the sine:

- `Reach::common_perpendicular` (`crates/geom-brep/src/extent.rs`), read by `CylinderCylinderPose::decide` with no charge. It answers `CcDecision::CrossingNest` on the wrong side in 74 of 29,996 poses at a sine of 1e-6.
- `census::ee_lines_closest` (`crates/topo/src/census.rs`), kept for the ray's edge pass alone (`line_passes`), with two charges.

## What to find

One reading of two crossing lines' gap, and of what each caller needs beside it, whose rounding does not grow as the lines near parallel. A closest distance is stationary at the place where it is reached, so the gap itself is better conditioned than the place or the normal that it is read through. `census::crossing_run` already reads two edges by distances and without this quotient (`censusread/small-sine`, 2026-12-25), so look first at whether the one form serves all three, and where it would live. If they need different things, say what differs.

Then: the family row `crossing_gap` (`crates/geom-brep/src/admission_family_rows.rs`) is held and no longer only printed, the ray's two charges go with their markers and their rows in `scripts/gates/bare-rounding-sites.tsv`, and both rows close.

## What to watch

- **What else is read off the perpendicular.** `CommonPerpendicular` gives its foot, normal and sine too, to the ruled side's discriminant and slope and to the reaches. A better gap beside an unchanged foot can leave two readings of one pose that disagree. List the readers, and say which value each one acts on.
- **Near parallel.** The parallel arm is decided first, at the band. Say what is read just past it, where the lines are decided to cross and their foot stands far outside the piece.
- **Answers that move.** Compare main and your head by an exact oracle, in the session box, at 1e-9, 1e-6 and `test_utils::least_eps()`, down to the smallest admitted sine, and a few ε about each threshold. The ray's own figures are in the P2 row: 8,589 and 16,221 of about 31,000 passes unplaced today, none wrong. A wrong side at an admitted ε is a defect. A body that main builds and you refuse comes to me before it lands.
- **Neighbours.** SECTARMS and CENSUSREAD work in these files today (`python3 scripts/work.py territory --base origin/main` on your branch). Leave a note on the log of each whose reading you change.

## Done

**Tier: single, full**, by one reviewer. Rows at the three ε, the fast sets of geom-brep and topo at the default ε, the slow rows of cylinder pairs and of `solid_contain`, clippy, gates and `python3 scripts/check-gate-features.py --members`. Do not build slow runs with `--all-features`. Freeze as soon as the fast sets are green, and let the slow rows run on beside the review. Then send me the head, what moved, and a PR body, with the draft PR open.

Send me the form that you choose in at most 20 lines before you convert the readers.
