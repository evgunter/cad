# What was decided: a certified bound that has to take part in arithmetic at the scalar

Three designers, four rounds, agreed (2026-12-24). The reports are beside this file; where a report and this page differ, this page holds. Nothing in it changes what a ratified text decides, so nothing was asked of Ev. It rests on DL5.2's first row (`crates/geom-core/README.md`), on DESIGN `[scalars]` with PR 8421's clause 3 (over a parameter box a lane computes at the pair, `Sym<Interval>`), on `[tolerance.recourse]` (iv), and on PR 9181 (a detail in ratified text is the current means). **Each PR that re-words the page names these four in its body, with what moved.**

**The principle.** What is computed from a bound is a bound. It is decided, on the side that it can show, or kept as an `f64`. It never becomes a `T`.

**The means.**

1. **A decision on a bare bound holds two ends of one quantity.** `Margin::bound` and `bound_of` go. In their place are doors of one term: `at_most(x)`, for a *magnitude*, whose ends are `(0, x)` and which can answer `Zero`; `at_least(x)`, whose ends are `(x, unbounded)` and which can answer `Positive`; `between(lo, hi)`; and a reading less both ends (for the volume). The answer is the sign on which both ends agree. Where they do not, it is one undecided, splittable escalation over the ends, never final, made *inside* the decision under the site's own name, so that no stray sign is on the record. A passing row records one verdict, as today. `k_stats::straddle` stays for two bounds that are already decided under names of their own.
2. **"Is a miss shown?" is another question.** Limb 1's floor (`MissMeter`), and what reads like it, asks that. Its `Zero` means "not shown" and must not escalate. It gets an answer type of its own, shown or not shown, that no caller can read as a sign (`ZeroAsPositive` in `reach.rs` is the precedent).
3. **`Held<T>`**, where a bound meets more than one reading. It is arithmetic over `T::Value` (`+ − × ÷ max min abs powi sqrt`, by a small trait that `Real` implies), and a reading enters it without its tangent. It records whether a bound went in, and arithmetic ORs that. It leaves as a margin, final by the ordinary rule where no bound went in and never final where one did; or as an `f64` end, read through the read door. There is no way back to a `T`. It rounds as its scalar does: outward at `Interval` and the pair, to nearest at `f64`. `HeldBound` is minted only inside `predicate.rs`.
4. **The run's rounding reach is a constant**, with a typed door (`RoundingReach::at::<T>()`), and no bound. `least_turn`, `least_turn_selected` and `turned_onto` take `Lever<f64>`: the pole is `Margin::levered_at(chord, arm)`, the conditioning `Margin::sign_of(reach.at::<T>() * chord).less(2.0 * arm.length())`.
5. **`PcurveCertificate::envelope` is an `f64` on every lane**, formed at the run's scalar, in `Held` where a hull bound takes part. The number stored is the end that was decided. An envelope passes or is open; it never fails.
6. **A volume is `closed: T` beside `quadrature: Option<Interval>`.** No midpoint enters `T`. The sign is decided once, `closed` against both ends of the quadrature. A report's ends are `Option<Ends>`: `None` where the enclosure is refused.

**DL5.2, first row, second column, when all of it is built:**

> stays a bound, and so does what is computed from it: it is decided, or kept as an `f64`, and never becomes a `T`. It answers only on the side that it bounds: an upper bound past the band shows nothing. *Today's means:* a margin carries one as its allowance, or in `Held<T>` where it meets several readings; a kept one is that value's end, read through the read door

A unit re-words only as much of it as is true once that unit lands.

**Four units.** 1: the two ends of a bound (points 1 and 2, and the envelope's verdict). 2: `Held`, the reach and the arms (3 and 4). 3: check 4's envelope (5), after 1 and 2. 4: the volume (6), after 1.

## Correction to point 4 (2026-12-25, the orchestrator)

PR 10934's review showed that `Margin::levered_at(chord, arm)` over a box claims "not opposed" at the longest member's arm, where a shorter member is `Opposed`. The principle above already decides it: a reading times a bound is a bound, and answers only on the side that it bounds. So the arm has two ends. "Opposed" is shown at the longest, "not opposed" at the shortest, and between them the read is undecided. The other uses of `levered_at` are gone through for the same.
