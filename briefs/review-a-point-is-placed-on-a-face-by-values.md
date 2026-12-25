# Review: a point is placed on a face by values

Common brief: `briefs/reviewer-common.md`. Tier: single, FULL. PR 11127, frozen head `60d581d0586`, merge base `2101dde5528`. Row: `work/scalar/a-sections-witness-is-placed-on-a-face-at-t-so-it-is-read-again-at-its-angle.md`. Implementer's brief: `briefs/a-point-is-placed-on-a-face-by-values.md`. The rule is DL5.2 and DL5.3 in `crates/geom-core/README.md`.

## What it does

The containment door in `topo` gathers a face from a `Body<T>` and now decides about a point at `T::Value`. The gathering is generic over what it takes (`topo/src/read_as.rs`, `AsStored` and `AsValue`). A section's witness, the guard's witness and a touch's point are places at `T::Value`, and the ruling sweep's `Chosen::on` and `Cell::chosen` are gone. `ScalarLanes` is parted into `ValueLanes` and a blanket `ScalarLanes`.

## Claims to falsify

1. **At a scalar that is its own value nothing changes**: the same decisions, in the same order, with the same names, signs and margins, and the same refusals. This is the claim that matters most, for the door is one of the hottest and most widely used readers. The lane compares the logs of the fast sets. You read for what those sets do not reach: `Interval`, `Probe`, `Sym<f64>`, `Sym<Interval>`, and slow rows (choose the ones that place most points).
2. **At a dual the verdicts and refusals are those of its base**, on every arm: plane, cylinder, cone, sphere, torus, spindle, spline; a point in, out, on an edge, at a vertex, and in the band. Before, a dual decided at `T`: does any arm give another answer now, and which of the two is right?
3. **Nothing that the model takes as a number lost its tangent.** Follow each of the three fields, and what the door hands back (a margin, a foot's `uv`, a held premise), to its last reader. The compiler finds a reader that needed `T`. It does not find one that turns the value back into a `T` by `from_f64`, by a midpoint, or through a seed of the march. That reader would now give a false zero.
4. **`AsStored` stands where the answer is a number, and `AsValue` where it is a selection.** Look for a site with the wrong one of the two, and for a reading that gathers one part at `T` and the other at `T::Value` and compares them.
5. **The premise is still checked.** `check_held` asks only on an analytic surface, and returns early without debug assertions. Was the check a no-op on a spline before, or has a row lost it?
6. **Cost.** `region::boundary`, `carrier_loop` and the surface of a placement: is anything copied at `f64` that was borrowed before? At a dual every placement now copies the values of the face: is a face's region rebuilt for each point where it was held before (`CycleSides`, the census' regions)?
7. **The lanes.** Can a scalar outside `geom-brep` now implement or name what it could not before? The two `compile_fail` rows moved to `ValueLanes`: do they still fail for the stated reason, and is `ScalarLanes` itself held to the same thing?
8. **The new row** (`sweep/tests/a_loop_past_an_open_wedge_is_out_at_a_dual.rs`). Does it go red when a dual's witness is placed elsewhere, or not placed? The row that held `Chosen::on` to the sweep's point is gone: is anything that it held left without a holder?

## Style

`docs/prompts/reviewer-style-lane.md`, by path. In particular: seven pairs of doors now differ by `_as`, `_by_value` or `_decided`. Is each needed, are the names of one kind, and would one of the two do where only one caller is left?

## Runs

The lane has run the fast sets of `topo`, `sweep` and `geom-brep` at this head (all green) and is comparing the logs, timing the door and running the new row at three ε. Do not repeat those. Run what bears on the claims: probes at the scalars and surfaces the sets miss, both trees where an answer could differ (a target directory for each worktree), and mutants. One build at a time, `CARGO_INCREMENTAL=0`, `CARGO_BUILD_JOBS=1` for `topo`'s and `sweep`'s test builds.
