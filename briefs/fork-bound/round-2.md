# Round 2: a bound inside a margin's arithmetic

You are one of three designers, A, B and C, who each answered `briefs/designer-a-bound-inside-a-margins-arithmetic.md` without seeing the others. The three reports are beside this file: `round-1-A.md`, `round-1-B.md`, `round-1-C.md` (branch `scalar/briefs`, folder `briefs/fork-bound`). Read the other two in full, then answer below. `docs/prompts/designer.md` still holds: weigh final states only.

**Change your position on an argument, not to meet the others, and not because two hold one view.** If you keep it, say which argument of theirs you looked at and why it does not carry. If a question can be settled by a small measurement or by reading the code, settle it so.

## What all three say, so it needs no more words

1. A bound never becomes a `T`.
2. The run's rounding reach is a constant, with a typed door of its own (`least_turn_minted`, `arc_fillet_trims`).
3. `PcurveCertificate::envelope` is an `f64` on every lane.
4. `swept_along` is `Margin::levered_at` over an `f64` lever.
5. PRs 10110 and 10159 removed the obstacle that the volume's row names; no reader of the ends needs them at `T`.
6. No false tangent is read today. What the lifts cost today is answers at `Sym` over a box, and refusals told as final that a split would settle.

Say so only if you no longer hold one of these.

## Facts checked on main since (`crates/`, 22:40Z)

- **No production caller of `least_turn` or `least_turn_selected` passes an arm read at `T`.** `mate/value.rs`'s `read_as` lifts the bundle's `f64`; `mate/turn.rs` (two calls) and `sweep`'s `skin.rs` pass `Lever::session_box()`. `RigidMotion::turned_onto` has no caller outside `geom-core`'s own tests. (`curves/conic.rs` and `on_surface.rs` call `geom::frame`'s function of the same name, which takes no arm.)
- `HeldBound` is minted by `Allowance::apply` alone, so `from_bound` has one caller today.
- `Allowance::no_smaller_bound_decides` calls a refusal final only for a difference (`Less`, `LessFloored`) that is in band at every bound from zero up. A scaled margin and a bound alone are never final.

## Where you differ

**D1. Where check 4's arithmetic runs.** A: at `T: Certifies`, a bound entering by `from_bound`. B: all of it at `Interval`, each `T` operand by its bracket. C: the net and fitted lanes at `Interval`, the closed-form lanes at `T`, where their total can be zero by identity at `Sym`. A's reason against `Interval` is that `d = |stored − twin|` cancels at `Sym` over a box. C measured the net lanes at `f64` and `Interval` and moved no verdict; nobody ran `Sym`. *Is there a lane where a bound takes part and an identity at `Sym` still decides something?* If none, what is left of A's reason once C's split is made? If some, name it.

**D2. A bound among several readings at `T` in one margin** (`chart_arm_over`, `chart_curvature_arm`, `within_band`'s arms, `face_turn` with `WedgeWalk::carry`). A: bare `T::Value`, decided through a margin marked `under_bounds()`. B: brackets at `Interval`, then `Margin::bound_levered`. C: `Held<T>`, a wrapper over `T::Value` whose only exit is a margin that is never final. Weigh the three on: whether forgetting the mark compiles; whether a number formed from a bound can reach a `T` at a scalar where `Value = Self`; what each loses at `Sym` over a box, where the readings at `T` may cancel against each other; and how many ideas a reader of `predicate.rs` has to hold. Is A's mark on a bare value the same final state as C's type, less the guarantee, or does it buy something? Does B's lose any verdict that the other two keep?

**D3. `least_turn`'s arm.** A: `Lever<f64>`. B and C: a sum of an arm read at `T` and a bound. Given the first fact above, does the sum have a customer? If you still want it, name the caller.

**D4. The volume's store.** A: `volume: T` and `volume_pad: f64` stay, the ends are `T::Value`, and a quadrature's midpoint still enters `T` through `from_computed`, as a fourth caller that the page would name. B and C: the closed-form faces' sum at `T` beside the quadrature faces' enclosure (`Option<Interval>`), so no midpoint enters `T`, and `volume: T` is a number only where it is one. What does each reader do in the second form that the first makes easier? And of what type are the ends: `Interval` (B), `f64` (C) or `T::Value` (A)?

**D5. The words, and what is asked of Ev.** Write the shortest text for DL5.2 (and "A place", if you want it) that says the principle and marks the means as today's. Then say which of these it is: (a) it restates what the ratified row and Ev's words already decide, and binds nothing new; (b) it decides something, which you name in one sentence as a question with a yes or no.

## Your report

Lead with your position now, as one paragraph that stands by itself, and for each of D1 to D5: your answer, whether it moved, and the argument that moved it or held it. Then what you ran, if anything. At most 90 lines. Send it whole to `@parent` with `send_message`, headed `DESIGN ROUND 2: a bound inside a margin's arithmetic`. Push nothing, open no PR, read nothing under `analysis/`, and name no model.
