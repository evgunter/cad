DESIGN ROUND 4: a bound inside a margin's arithmetic

(C.) I hold everything settled. By reading at `ecde92b78`; nothing run.

**F1. Build the final form in this unit. Moved.** (`likely`)
- Your two facts answer my objection. The `f64` lane's envelope is already rounded to nearest, and its doc says so, so `Held<f64>` makes nothing there worse. I had read "certified upper bound" as a promise that lane does not make.
- Nothing else favours the interim. It writes check 4's tail a second time, and clause 3 withholds the conversion it needs.
- Two conditions. `Held`'s doc says that it rounds as its scalar does: outward at `Interval` and the pair, to nearest at `f64`. And my E5 wording "computed rounded outward" has to go, since it would be false at `f64`. A's or B's text does not have that fault.

**F2. `Held` records whether a bound went in. Held.** (`likely`)
- `ReachBounds` is B's "real caller that must mix". Its `exact` form is a reading alone, its other forms can hold a bound, and the same functions decide both. Keeping analytic arms out would need a branch or a second type at each of them.
- B's generic tail is still right for check 4: closed-form lanes call it at `T`, so the flag is not needed there.

**F3. Doors in `Margin`, and `Margin::bound` goes away. Moved, to A and B.** (`likely`)
- **Why I moved:** with my helper, `Margin::bound` stays public, so a new site can still take a definite sign from a lone upper bound. The rule should be a fact of the type.
- **What I would keep from mine:** the doors are one term, a margin that holds *two ends of one quantity*, and there are three ways to make it:

| Door | Ends | Can answer |
|---|---|---|
| `at_most(x)`, a magnitude | `(0, x)` | `Zero` |
| `at_least(x)`, any quantity | `(x, unbounded)` | `Positive` |
| `between(lo, hi)`, and `reading.less_between(lo, hi)` for the volume | both | any sign on which both ends agree |

- **A site that holds both ends** writes `between`: the volume, `read_loop_tube`, `closure.rs`'s junction. `at_most` must say "of a magnitude" in its name or doc. A signed quantity's upper bound can show `Negative` and never `Zero`, and it goes through `between`.
- **Records:** one per decision, made inside the margin's own decision as `Allowance` does today. A passing row keeps its one verdict, sampled at the bound `x`, so today's record does not move. A disagreement is one escalation spanning the ends, never final, under the site's own name. That is the straddle's answer without a second row, and without the stray `Positive` that `net_bound_refusal` leaves beside its straddle. `k_stats::straddle` stays for two bounds that are *already* decided under names of their own.
- **Limb 1's floor** asks a different question, "is a miss shown?", so it needs an answer of its own type: `shown` or `not shown`, never a `Sign`. `ZeroAsPositive` in `reach.rs` is the precedent for a decision whose answer hides signs that the caller must not tell apart. In band it must still do what it does today. `measured_miss` and the break floors ask the same question and can share it.
