# Unit: a number the code chose, or found, enters as what it is

Parent row (P1): `work/scalar/from-computed-claims-a-zero-tangent-at-a-dual.md`; its end state is Ev's (PR 9223), that no scalar is handed a tangent of zero that is not so. Its children close it. This unit takes three:

- `places-held-at-t-re-enter-through-from-computed`
- `a-place-read-inside-a-reading-held-at-t-needs-the-reading-on-the-value-channel`
- `project-seed-evaluates-at-computed-places-under-a-bound-that-admits-a-dual`

Read them whole, their notes of 2026-12-20 above all, and `crates/geom-core/README.md`, "Numbers in and out of a scalar" (DL5.1 to DL5.3). Common brief: `briefs/implementer-common.md`. Branch `scalar/a-place-enters-as-a-place` from `origin/main`.

## What is owed

A **place** is an `f64` that the code picked in order to evaluate something there: a sample, a cell's corner. A **found** number is one that a search arrived at, read at and never stored: an iterate, a foot. Neither moves with the model, and neither may be held as a scalar whose tangent someone could then read. The sites, by their marks (21 on main):

    git grep -nE "owed\((places-held|a-place-read|project-seed)" -- crates

Each mark goes, and what stands in its place is one of these:

1. **The evaluator takes the `f64`** (`geom/src/places.rs`, `eval_at` and its like), after the geometry's `value_view()` where a dual can reach the site.
2. **The whole reading moves to the value channel**, and what leaves it is a selection: a sign, a parity, an index. `topo/src/ring_path/spline_wall.rs` is the pattern. This is what the second row asks for its sites: not the call moves, but the reading that holds it.
3. **Found**, at the private step of an evaluator that the gate names (`scripts/gates/from-computed-sites.sh`, `FROM_COMPUTED_FOUND_STEPS`), under a bound that no dual meets.

The rows sort most of the sites into chosen and found. Check each against its callers before you believe it: **who reads what was evaluated there, and can any of it be stored, or be read with its tangent?** `pair_held`'s iterate is stored by one walk, as the row says. Such a site is no place, and belongs to the door for solved values: say so on its row, with the reader, and leave it.

**A place's reader answers for one more thing**: its decision is the same wherever the place had been (DL5.2). Write that at the site in a line, or find that it is not so and tell me.

**`project_seed`.** Its bound admits a dual that no production caller hands it (the one caller is `project`, at `CertifiedBounds`). `[unrepresentable]` says that a bound is not widened to every scalar the body compiles at. A doctest and its prose say that the width is meant. Find who wrote that (`git log --all -S`). If Ev did not, narrow the bound, move the doctest to the other side, and close the row. If Ev did, leave it and tell me.

## What may move

- **At `f64`: nothing, to the bit.** Show it on the suites, and beside main on the sites' own inputs.
- **At `Sym`** a chosen place becomes a node that a read takes at its number, where it was an unknown: identities that did not prove may prove now. Count what moves in the symbolic suites and the goldens, and say of each whether it is right.
- **At a dual**, a row for each group: the tangent that a reader gets against a difference quotient, or a compile-fail row that a dual cannot get there.
- A verdict that moves anywhere is a stop: tell me first.

## Other lanes

- **PR 10797** (in its fix pass) touches `pair_section/ruling.rs`, `edge_nurbs.rs`, `pcurve_cache.rs`, `real.rs` and the gate's lists. **PR 10835** rewrites parts of `sweep/src/blend/reach.rs`. Take your sites in `ruling.rs` and `reach.rs` last, on a main that has them.
- **PR 10833** touches `pair_section.rs` at other places.
- Not in this unit: a bound that takes part in arithmetic at `T` (`lever-arms`, `projected-hull`, `volume-bracket`). It is being designed.

Two PRs are fine, and better if one group is ready long before the other: the geometry's evaluators first, then the readings that move whole. Say in the body, for each mark, what it was and what it is now. Say on each row what is left of it. Letter M, tier SINGLE.
