# Review brief: a kept crossing is placed along a leg with its reach (PR 9241)

Read `briefs/reviewer-common.md` on this branch first, in full: it binds you.

## The frozen head and base

- **PR 9241**, branch `scalar/a-kept-crossing-is-placed-with-its-reach`.
- **Frozen head:** `7c3afa6da6623c906ce55b15f2affe0c48f98ea5`. Review that commit, whatever the branch does later.
- **Base:** PR 9176's head, `7a3fd5cdae858d12661f3fd5f11b1c9ef6bee834` (`scalar/a-legs-section-side-reads-every-candidate`). The diff is `git diff 7a3fd5cdae8...7c3afa6da66`.

## Read

- The unit's row: `work/scalar/a-kept-crossings-place-along-a-leg-is-read-at-the-candidate-alone.md`, at the frozen head, with its dated measurement section.
- The implementer brief: `briefs/a-kept-crossing-is-placed-with-its-reach.md` on this branch. It states the final state three designers agreed on. Its "Still open" section has since been settled: every straddle is `RayFault::InBand`, the reach carries no kind, and there is no reach cap.
- The PR body, and the implementer's report on the PR.
- Ratified text:
  - DL5.2's allowance route in `crates/geom-core/README.md` ("carries the check's bound as an allowance");
  - `RayFault`'s doc in `crates/topo/src/ray_walk.rs`;
  - DESIGN `[failure.taxonomy]`.

## Claims to falsify

1. **One value, no candidate-alone door.** `CoMeeting` holds the point and its reach as one value (`Reached<V>`), and the point leaves only through `into_parts`. Every reader after `OnSurface::meet` reads the reach with the point:
   - `landings`, `offer`, `Leg::place` (the start);
   - the end, `off_leg`, the in-band window's middle;
   - `Crossings` order and `closest`, and the section side.

   Find a reader that reads the point alone, including through `Place::point()`, `Place::value()`, a closure, or a re-export.
2. **The reach is sound.** `on_surface::reach_of` gives an upper bound, in metres, on the edge's length over the door's proved bracket. It gives `None` (zero) only for a closed-form root and an edge's own end, and never for a searched root. Find a searched root that gets `None`, or a reach shorter than the arc it stands for, at `f64` or `Interval`.
3. **The signed door.** `geom_core::solved::decide_reaching_signed(row, v, reach, band)` decides `v − a` and `v + a`. Agreement, both `Zero` included, is the answer; any other pair is `Unreached::Straddle`, through `k_stats::straddle`, kept apart from `Unreached::InBand`. Find:
   - a pair of readings that agree while the sign changes inside the reach;
   - a case where `Zero` against a sign is read as a decision;
   - a refusal class that is wrong.
4. **The section side's margins are 1-Lipschitz in the point.** That is the premise for using the reach as each margin's allowance: a distance, a dot product, a height. Find a margin whose slope in the point can exceed 1 (a non-unit direction, a scaled frame, a squared distance). A demonstrated case is MAJOR.
5. **A place along a leg is an interval** (`Spread`):
   - along a ruling, the image is the reach itself;
   - round a circle it is bounded by `R·a/(R − a)`, and refused as a straddle where the reach is not short of `R`;
   - a whole-turn circle's interval that wraps the start does not decide the start.

   Falsify the bound or the wrap.
6. **Order.** `offer` pushes spans (`Crossings::push_reaching`), and `closest` certifies the closest crossing on spans with both reaches as the allowance. Overlapping spans straddle, and a tie grazes. Find an order decided across overlapping spans.
7. **One site each.** Every straddle is filed through `region::straddle` as `RayFault::InBand`, and the reach is made in `on_surface::reach_of` alone. Find a second site.
8. **The closest hit's face side needs no reach.** Its sign is the residual's slope sign across the leg's plane, which the door proves one-signed over the bracket. A plane tangent to the surface (a torus crest) grazes first. Falsify either.
9. **The leg's end is read once**, by `Leg::place` alone. Find the second reading.
10. **`CrossingUnread` and `SplineCrossingUnread` keep only genuine limits.** Their producers are the composite's `sup_speed`, and the end rule's `Reads::Neither`. Check that each producer is a limit no tolerance moves.
11. **What moved is what the body says.**
    - 9176's rows change class.
    - `far_spline` reads in band where the model's answer is "short".
    - The `Interval` crossings are read again.
    - No row moved silently.

    Run the touched crates' fast sets. Run the slow sets of the touched files at ε 1e-9, and their 1e-6 and 1e-12 rows.
12. **The mutants pin each reader.** The body names a mutant per reader (start, end, `off_leg`, window, order, section side), and each turns a named row red. Re-run at least three, and look for a guarantee no mutant covers.
13. **The deviations.**
    - The reach is `T::Value` / `Option<T>`, not `f64`, so that no compound bound is needed. Check that it adds no bound and reads the same.
    - The window's reach is its chord, argued at `window_middle` because a band-wide piece turns less than a third of a turn. Falsify the argument.
14. **CI.** On the head, `lint` reds only on `no-extra-real-bounds` at `geom-brep/src/within_band.rs` (`impl<T: Real + ScalarLanes>`). That red is the base's: 9176's head fails the same gate, and 9147's current head spells the impl without `Real`.
    - The two gate-side edits are right: `argmin-folds.sh` learns `decide_reaching_signed(`, and `recourse_roster.rs` names `sym/scalar.rs: sign_within`.
    - Check the hosted runs' step conclusions for the head, not job names.
15. **The sweep is whole.** The body's sweep for candidate-alone readers, and its second pass at the blind spot, missed nothing. Run your own, shaped differently.

## Notes

- Coupled work: PR 9147 (the composite's brackets), PR 9176 (the base), PR 9200 (the door, `solved.rs`), PR 9203 (the feet), and `[ev]` PR 9181 (a searched root at `f64`, still with Ev). Read them only as far as this PR meets them.
- Your private paths are named in your prompt. Use them for your target, scratch and any branch you push.
