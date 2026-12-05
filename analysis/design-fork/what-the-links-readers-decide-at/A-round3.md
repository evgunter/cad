## For Ev

**Position.** The agreed final state stands. On the three open points: (1) a sentence is owed, but not the one proposed; (2) the link's unit can land first with no one-bound seam, by a small change to one variant; (3) `cone_classes`' `On` is a label, and the recommendation does not depend on it.

**1. Ratified text: a sentence, in different words (likely).**

- *Is there a decision whose datum and lever are read at different points?* Yes. Each departure's direction and reach are read at its own vertex, so within one departure there is none. But a cone's sectors stand on their own apices, up to the tie from the cone's point `p` (`Cone::tie`; the Boolean's `Partner.at`; the census's corners, horns and lobes on tied keys). Every reading of one sector's ray against a direction out of another apex, or against a plane through `p`, compares data read at two points.
- *Do the existing sentences license the slack?* Not in words. They say "two directions out of one point" and "provided the datum and its lever are read at the same one". The tree licenses it in code, twice, by two rules. `geom_brep::EdgeReach::placed_at` widens the reach's bounds by the distance `g` between the two points (the triangle inequality) and has every decision carry `g` once. `link::metric::Reading::tied` charges twice the tie and does not widen the lever. The first landed with the departure unit under the text as it stands.
- *Why not the proposed sentence.* "Twice that tie" writes one site's constant into the contract and contradicts `placed_at`, which charges the distance once. It also says nothing of the lever, which moves too.
- *The sentence I would add*, after the one ending "holds its region, not a lever.": "A lever read at one point serves a verdict read from another once its bounds are widened by the distance between the two, and a datum read at the first is sound at the second only where the reading charges that distance, in metres."
- The link then uses `placed_at` for each reach, and its slack is a bound on that distance: one rule in the tree, not two. Twice the tie remains a valid charge (it is never less than the distance).
- This is text that binds; it waits for you. The unit does not wait on it: `placed_at` is the precedent it builds on.

**2. The line against part B (likely).**

- *Is a one-bound seam sound for a Zero the Boolean acts on?* For what is built, yes: no build acts on a cone's Zero (round 2's list; point 3 below). By the README, no: a Zero read at a bound from below is on the wrong side, and the door would be handed an "exact" reach that is not. It is also exactly today's reading of a curved bound, so it is no step backwards.
- *An order sound at every step.* `star::Departure::support` is where `BoundSupport::Conic` is minted, and it holds the edge's reach at both bounds at that moment. Let `Conic` carry that reach (in place of, or beside, `extent`) in the link's unit. Then `sectors::fans`, `line_fans` and the two query sites hand the cone both bounds from the first day, and no seam is opened. A line's chord is exact already; a bisector takes its sector's arm.
- Part B's readers (`bound_side`, the witness) go on reading the bound from below off the same variant until part B converts them. `BoolSector`'s fields and its roughly 300 fixture sites do not move; about 25 lines name `Conic` (a count by grep, patterns and tests included).
- So: the link's unit first, with that one variant widened. Part B's record need not land first and need not move here.

**3. `vtxfac::cone_classes`' `SideCode::On` is a label (sure).**

- `cone_classes` has two callers, both in `boolean/mod.rs`. Each pushes its rows to `piece_classes`, which makes `EdgePieceClass` rows for `BooleanReduction::edge_classes`, then `BooleanNaming::edge_classes`. Nothing else reads them. `mod.rs` says so: "these rows are a measurement of their own … not a record of what it decided".
- `insert.rs` does not read them. Its `SideCode::On` matches (`across`, `on_bound`, `flankers_of`) read sector-pair records (`PairRecord`'s codes from `sectors::pair_search`); its `run_side` comes from a pierce, where `On` is an invariant error.
- The one reader that acts is editor-core's naming: `class != Out` becomes "in the closed body", a named edge's sense at a vertex.
- *Does the recommendation depend on it?* No. Per-decision levers in the Boolean rest on three things that stand without it. The cone cannot be read at one lever, because `reads_given` takes plane sides from the bound-side reading at each bound's own reach. The tree reads a Zero far (`rest::judge`'s doc, and the README's "from above"). And the least lever refuses or relabels pairs a short edge has no part in. The label is a fourth, smaller reason: under the least lever it would call a piece "in" that is outside along its own run.

**Confidence.** Point 3: sure. Points 1 and 2: likely.

## For the orchestrator

- **We agree for reasons that differ at one point, and it does not contradict.** The other report's change of mind leaned on `cone_classes`' `On` being built on by `insert`. It is not. Its test (a Zero is read at the upper bound of the region it is used over) still decides for per-decision levers, on the naming label and on the README's rule; and my reason through `reads_given` is independent of it.
- **A correction to my round 2.** I wrote that under the least lever a new `On` in `recl` becomes an unglued-corner refusal. The other report is right that `On(k)` there needs the bound-side reading's own Zero: where a side was given, the cone's plane Zero defers to it. A new `On` from the cone alone arises only where no side was given, and a new `Boundary` (a place read on a bound) refuses as `LineUnread::Along`.
- **Point 1, what I did not settle.** Whether `Reading::tied`'s twice-the-tie is needed beyond the distance once (its doc derives it from the draw-in to the ray's real point, which a direction cone no longer has). The unit should re-derive the charge for directions and say which it uses. Part B's row already notes that the gap bounds the tangent rays and not a curved edge; my sentence inherits that limit, and that row owns it.
- **Point 2, what I did not check.** That every bound the Boolean's cones read was minted through `Departure::support`. `boolean/insert.rs` and `fate.rs` build `BoolSector`s with `BoundSupport::Extent` and `straight_bisector` (reaches with no edge behind them); those take the lever they are given, as exact. If any production site builds a `Conic` by another route, it needs the reach there too.
- **For the unit's text.** Its acceptance line "no site of the link reads one bound" then holds of both cones at landing. The item file should name the `Conic` change as this unit's and strike it from part B's list of what `Departure::support` hands out.
