# Review: chart regions are ordered by the face's sense

Common brief: `briefs/reviewer-common.md`. Tier: single, FULL. PR 11137, frozen head `998990d4a5eb5c628fec988fd3d85d9481c4fad3`, base PR 11121's head `266f793cb0c` (another reviewer has that one: review only the difference). Row: `work/scalar/a-mean-width-or-thickness-is-not-a-distance-margin.md`, unit 5.

## What it does

The chart-region door turned each loop's polygon counterclockwise by the sign of its mean width against ε, so a face a few ε wide refused. Now the face's stored sense orders the outline, and the area only checks that order, against what a movement of the loop by ε can change (`loop_winding::turn::turn_of_polygon`). An outline that runs against its sense refuses: `SenseInverted` on an open surface, `RestOfSurface` on a closed one. An outline too thin to check (`ccw: false`) goes on where the surface is open, and no area is certified of it. On a closed surface it refuses.

## Claims to falsify

1. **No area is ever certified, and no pair ever called apart, on an order that is wrong.** The order is the sense's word alone where `ccw` is false. Follow such a face through `shared_area`: the matches are skipped, the outlines' reading keeps "apart" and the stops, the walk answers on the thin outline's own width, the witness is still asked. Is each of those free of the order? Does "apart" from `outlines_area` need no orientation, on either face? Try thin outlines with a wrong sense, both ways round, and beside, over, inside and across their partner.
2. **A sense is stated against the chart's own normal on every kind and map.** The planes of a glued pair (`CarrierPremise::facing`), the cylinder pair carried by a rotation and a shift, the folded copy, a cone's second nappe, a mirrored body, a body with a negative scale if one can exist. A wrong one now refuses a sound body, where before nothing could.
3. **`CarrierPremise`'s facing is right at each caller.** `confirm_patch`'s `Presence` arm maps `Ruled(SensesAligned)` to `Same` and `Rest(_)` to `Opposite`: are these all the cases, and is each true? A public caller who states it wrongly gets `SenseInverted`, whose words blame the face: is that sentence then false?
4. **The path it names itself**: a thin outline that refuses `Escalated` on the area now starts `area_deduced` in `shared_interior`, which asks `face_interiors_meet`. That answer holds inside the band. Can a pair that only touches now be reported as an overlap, or a finding change?
5. **The record of decisions.** A reading that did not decide is spliced as superseded on an open surface and spliced plainly on a closed one. Is that what the K log's rules ask (`crates/geom-core/README.md`), and does a replay at `Interval` or `Sym` see the same?
6. **What newly refuses and what newly passes.** Run the census over bodies of your own at 1e-9, 1e-6 and 1.37e-12 on both trees: thin caps, slivers, chamfers a few ε wide, a groove, a torus and a sphere with a small patch. Name each mover and say which tree is right.
7. **The fixtures that were "put right"** (senses that contradicted their loops): is each change to a fixture a correction, or does one hide a body that a user can build?

## Style

`docs/prompts/reviewer-style-lane.md`, by path. In particular: `ScaledFace::build`'s match over `turn` and `closed_surface`, which takes seven arms; the `disallowed_methods` expectation and its reason; the prose on *a loop's order*, in the lemmas, that the change made.

## Runs

**You run `topo`'s fast set at this head**, since the lane's machine is on PR 11121's:
`cargo nextest run -p topo --cargo-profile dev --profile ci --no-fail-fast` with `CARGO_INCREMENTAL=0`, `CARGO_BUILD_JOBS=1`, `RUST_MIN_STACK=8388608`. Start it first, in the background, and read the code meanwhile. A red that the base has too is not this PR's: one false red is known, "a held value differs from the one derived again", mended on main and not in this head. Then clippy on `topo`, and the two demos (`demos/tour`, `demos/wild`), since a public signature changed. `sweep`'s fast set is the lane's.
