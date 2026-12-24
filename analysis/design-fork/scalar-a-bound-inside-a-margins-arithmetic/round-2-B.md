DESIGN ROUND 2: a bound inside a margin's arithmetic

(B.) Read at `ecde92b78`, brief at `018dc03c722`. I still hold the six agreed points.

## Position now

**What the arithmetic produces decides where a bound lives.** Where the result is itself a bound (check 4's envelope on a net or fitted lane, a volume's enclosure as reported), the arithmetic is certification arithmetic at `Interval`, each `T` operand read as a bracket, the result an `f64`. Where the result is a margin, the readings stay under `Decide` at the scalar and the bound rides with them: by an allowance where one operation separates them, and otherwise in a value whose only exit is a margin (C's `Held<T>`). A lane with no bound in it is not touched by the rule at all. I moved on D1 (in part), D2, D3 and on how D4's sign is read; I hold D4's store and the envelope as `f64`. That is C's round-1 position on all but details, reached on the arguments below.

## D1. Where check 4 runs: moved to C's split, with one condition on the bracket

- **Moved:** in round 1 I wrote check 4 "once at `Interval`" for every lane. My own rule ("arithmetic with a bound in it") never covered the closed-form lanes: no bound takes part there. Running them at `Interval` only gives up what `Sym` knows, for uniformity, which is not a property the rule asks for. They compute at `T` and store the bracket's upper end.
- **Is there a lane where a bound takes part and an identity still decides something? No, as a verdict.** A margin with a bound in it is never zero as a polynomial, and the envelope's verdict is "in band", read over the box. What an identity can still do there is narrow the read: `d = |stored − twin|`.
- **A's reason is real for one spelling and gone for the other; settled by reading.** `Bounds::ends` on `Sym<T>` is `self.own_number().ends()` (`sym.rs`): the numeric channel's enclosure, which does not cancel, so `d` over a box reads about twice the box's width and not zero. `CertifiedEnclosure::door_bracket` on `Sym` is `read::bracket(self.node(), over)`, the E12 read door, which reads the expression. So a net lane's `T` operands (`d`, the chart's scalars, the `v` reach) must enter the `Interval` arithmetic **through the read door**, not through `ends`. Then `d` cancels as it does at `T`.
- **What is left of A's reason after that:** cancellation *between* two `T` operands of one formula. In the net lanes' terms (`r − incidence − d`, `(v_reach + d)·|sin α|/(ρ_lo − d)`, `drift·(v_reach + incidence + d)`) no two `T` operands cancel against each other; each meets a bound first. So nothing, by reading. Nobody has run `Sym`; a run of the net rows at `Sym<Interval>` over a box, read door against `ends`, would confirm it.

## D2. A bound among several readings: moved from brackets to C's `Held<T>`

Two arguments moved me, neither of them a count of votes:

1. **My form decides a margin from brackets.** DL5.1 (README): "a sign is decided by `Decide`, and by no bracket, at every scalar". Forming `x·(1 − Θ²/2) − |w⊥|·Θ − …` at `Interval` and handing its lower end to `Margin::bound_levered` keeps the letter (a `Decide` call is made) and not the substance: the readings `x`, `|w⊥|` have left the scalar before the decision. It also asks for `Bounds` in code that today only decides.
2. **It puts a seam where none belongs.** With one operation between reading and bound, the reading keeps its expression (an allowance). With two, under my form, it is read by bracket. A site that gains a term would change lanes, and at `Sym` could change verdicts. Under `Held` the allowance is the short spelling of the general form, with the extra knowledge of when a refusal is final.

On the four tests asked:

| | A: bare `T::Value` + `under_bounds()` | B: brackets, then `bound_levered` | C: `Held<T>` |
|---|---|---|---|
| Forgetting the mark compiles | yes | no mark to forget; `Margin::bound*` is an `Allowance`, never final | no |
| A bound-formed number can reach a `T` where `Value = Self` | yes, a gate stops it | no | no |
| Lost at `Sym` over a box | nothing | cancellation between readings (for `carry`: `kept(r.x, r.off, ..)` pairs, `r.arm.least(s.arm)`); the same loss the `Interval` lane always has | nothing |
| Ideas in `predicate.rs` | open `from_bound`, a mark, a gate | none new | one type, sealed like `Allowance` |

- **Is A's mark the same final state as C's type, less the guarantee?** Yes. Both are `T::Value` arithmetic over `from_bound` nodes, decided as never final. What A buys is that code generic over `Real` (`Meters`, the nets) runs unchanged on the value. That mattered for check 4, which all three now take elsewhere. In group E the arithmetic is a handful of operations, and I read `carry` to check: sums, a `max`, a `least`, a product. `Held` needs those and not `Real`.
- **Does B lose a verdict the others keep?** Possibly, at `Sym` over a box only, where two readings cancel. Not measured, and I no longer need it measured to prefer C.
- **One thing I would hold C to:** `HeldBound` stays minted inside `predicate.rs` (by `Allowance::apply` and by `Held::bound`), so `from_bound` keeps its seal and no gate is needed. And `Held` margins are never final (the third checked fact is the reason: only a difference in band at every smaller bound is final, and `Held` cannot know its shape), so an allowance door is used wherever one fits.

## D3. `least_turn`'s arm: moved to `Lever<f64>`

The sum has no customer. I took the sphere-radius caller from the lever row, which is stale. My other reason was that producers choose at run time (`chart_curvature_arm`: a radius at `T` on an analytic chart, an `f64` on a spline chart). That customer is real but is not `least_turn`'s, and under D2 it is served by `Lever<Held<T>>` (`Held::read` or `Held::bound`). So `Arm<T>` is withdrawn. `least_turn`, `least_turn_selected` and `turned_onto` take `Lever<f64>`; the session box is an `f64` constant; the pole is `Margin::levered_at`, the conditioning `Margin::sign_of(reach.at::<T>() * chord).less(2·arm)`.

## D4. The volume's store: held; how the sign is read: moved to C

- **Store, held:** `closed` at `T` beside `quadrature: Option<Interval>`. A's argument I weighed: `volume: T` and the pad are already there and "a measured number with its half-width beside it" is honest. It does not carry, for three reasons. The midpoint still enters `T` through `from_computed`, which the page would have to name as a fourth caller: new ratified text for a number that need not exist. At `Sym` that midpoint is an opaque unknown, so a quadrature body's volume reads nothing over a box, where `closed` plus an `Interval` reads. And `volume_pad == 0.0` stays as the test of a structural fact (A keeps the branch on purpose); `Option` is that fact.
- **What each reader does in the second form:**
  - `read_sign`: matches on `quadrature` in place of comparing a pad with zero. `None` is `SignReading::Exact(closed)`.
  - the claim's round (`own`): `lane.lift(closed) + quadrature` in place of lifting two reconstructed `T` ends and re-bracketing them.
  - the walk's width reads: the quadrature's width, an `f64`, in place of a `T` subtraction that returns twice the pad.
  - fold over faces: two sums in place of a sum and a pad sum; no `mid_pad`, so no width lost to rounding up twice.
  - **What the first form makes easier:** one number to report, and any reader that wants "the volume" as a `T` without asking whether it is one. That reader is the thing `VolumeEnclosure`'s doc forbids ("an arbitrary point of it").
- **Sign, moved to C:** I had the sign read off `lane.lift(closed) + quadrature`. By D2's first argument that is a bracket deciding. C's `Margin::sign_of(closed).less(∓end)` keeps `closed` under `Decide`, is an existing door, and knows finality.
- **Type of the ends:** there are no ends in a decision (the allowance carries them). For the report and the claim's reading, `Interval`, held against C's two `f64`s: `quad_lane::mid_pad`'s doc records that a refused enclosure's two ends "are ordinary numbers" and the refusal lives in the decoration, so two `f64` fields would bring the `NaN` convention back. Against A's `T::Value`: at `Sym` it holds an expression plus a bound node, which is `Held` with an exit.

## D5. The words, and what is asked of Ev

DL5.2, first row, second column:

> stays a bound: it never becomes a `T`. What is computed from a bound is a bound. Where that result is kept, it is an `f64`; where it is decided, the margin carries it. *Today's means:* a kept result is formed rounded outward, each `T` operand read as its enclosure over the box; a margin carries one bound as its allowance, and a bound met by several readings in a value whose only exit is a margin, whose refusal a smaller box may settle.

Under the section on constants: "A number that no member of the box moves is a constant and not a bound: the run's rounding reach enters by its own type's door."

"A place": the sentence "A margin's bound is formed at its decision (`Real::from_bound`)" becomes "A margin's bound is formed in what only its decision reads (`Real::from_bound`)". No other change there.

**Which it is: (b), one question.** The kept-result half is (a): the ratified row, DL5.1 and PR 10086 already decide it. The margin half decides something: *may a bound be combined with numbers read at the scalar before the decision, in a value that can only be decided on and never read back?* Yes builds `Held`. On no, group E falls back to my round-1 form (brackets, then `Margin::bound_levered`), which needs no new text, and whose cost is the row "lost at `Sym`" above.

## What I ran

Nothing built. Read: `Bounds for Sym` and `CertifiedEnclosure::door_bracket` (`sym.rs`), which settles D1's cancellation; `WedgeWalk::carry` (`edge_wedge.rs`) for the operations group E needs. Not run and still worth it: the net rows at `Sym<Interval>` over a box with operands read by the read door.
