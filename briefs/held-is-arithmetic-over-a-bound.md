# Unit: arithmetic over a bound is held, and never a `T`

Row: `work/scalar/lever-arms-read-as-f64-bounds-still-enter-lever-t.md`, a child in all but its frontmatter of the P1 `from-computed-claims-a-zero-tangent-at-a-dual`. Design: `briefs/fork-bound/decision.md`, points 3 and 4, and the reports beside it (`round-1-C.md` proposed the type; `round-2-*.md`, D2 and D3; `round-3-C.md`, E2 on `ReachBounds`). Common brief: `briefs/implementer-common.md`. Branch `scalar/held-is-arithmetic-over-a-bound` from `origin/main`. Letter M, tier SINGLE.

**Build** `Held<T>` in `geom-core`'s `predicate.rs`, sealed as `Allowance` is, and `RoundingReach`; move `least_turn`, `least_turn_selected` and `turned_onto` to `Lever<f64>`. Then the sites:

- `editor-core/src/mate/value.rs` `Chart::read`, `geom_core::RigidMotion::least_turn_minted`, and `arc_fillet_trims`' reach;
- `editor-core/src/coincide/replay.rs` `swept_along`: `Margin::levered_at` over an `f64` lever;
- `geom-brep`: `chart_arm_over`, `chart_curvature_arm` and what folds them (`ReachBounds`), `within_band`'s arm at `Sym`, `face_turn` with `WedgeWalk::carry`, the seam's arm gate, the sector charge (`CutOnRay`);
- `geom_brep::extent`'s `ExtentBall::from` an `f64` box, if it is a bound at all: a box's middle that the code chose is a place, and its radius is the bound.

Find the rest by the marks that name the row (`git grep -n "owed(lever-arms" -- crates`), and any `from_computed` or `from_f64` of an arm with no mark. The row's text is older than the code in places: say where.

**The question to put to every site:** does a bound go in, how many readings does it meet before the decision, and does a tangent leave? One reading and one bound is an allowance that exists today, and no `Held`.

**The seal.** Show by compile-fail rows that a `Held` gives no `T`, also where `T::Value = T` (`f64`, `Interval`), and that a margin cannot be made of its number by hand. A row for finality: a `Held` with no bound in it, in band at a point, ends final as it does today; one with a bound does not; and an all-analytic wedge ends exactly as on main.

## What may move

- **At `f64`: nothing, to the bit**, where today's arithmetic is the same operations in the same order. Show it on the sites' own inputs beside main.
- **At `Sym`**: an arm that was an opaque unknown is a node that a read takes at its number, so a margin that could not be read over a box may be. Count what moves in the symbolic suites and the goldens, and say of each whether it is right.
- **At a dual**: a bound has no tangent, and no reader gets one from it. Say who read one before.
- A refusal marked final that rested on a bound is open now. A verdict that moves any other way is a stop: tell me first.

The page (`crates/geom-core/README.md`, DL5.2): the first row's *Today's means* takes `Held<T>`, and the constant's section one sentence on the rounding reach.

## Other lanes

The unit `a-bound-answers-the-side-it-bounds` (branch of that name) changes `Margin::bound` and the `Term`s in `predicate.rs` at the same time. Whoever is second merges. Not here: `PcurveCertificate::envelope` and `pcurve_cache/projected.rs` (unit 3, which needs your type: tell me when it stands and I start that unit on it), and the volume (unit 4). PR 10835 has just changed `sweep/src/blend/reach.rs`; PR 10875 touches places in `geom-brep` and `topo`.
