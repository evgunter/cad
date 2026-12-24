DESIGN ROUND 4: a bound inside a margin's arithmetic

(A.) By reading only; nothing run. I still hold what is settled, with one condition on how D4's sign is recorded (F3).

**F1. The final form: held.** (`likely`)
- **It makes nothing on the `f64` lane worse than today.** A net lane's envelope is formed at the run's scalar now and would be formed there by the same operations, so it rounds as it does now. The field's doc already says it is "not a sup above every rounding". The fitted lane's envelope stays limb 2's outward-rounded `f64`.
- C's point is a true limit of the `f64` lane, but it is the present state and not a cost of `Held`. If it is to be cured, it is for all lanes at once, the closed-form ones too, and C's interim leaves those as they are. What the interim buys is outward rounding on the net lanes' tail alone, in arithmetic that clause 3 has replaced later.

**F2. The flag: held.** `ReachBounds` is the caller B asked for. One fold takes readings on analytic faces and a bound on a spline face. The shared trait B proposes for check 4 does not help there, because which kind an arm is depends on the face at run time. Without the flag, every in-band wedge between analytic faces loses its finality. (`likely`)

**F3. In the margin's door: held on where, moved on how.** (`sure` that `Margin::bound` must go, `likely` on the rest)
- **The mark answers inside the decision.** `Margin::at_most(x)` and `at_least(x)` carry a term, as `HullBound` and `Allowance` do. The sealed `sign_of` in `predicate.rs` turns a sign on the wrong side into an undecided, splittable result *before* the funnel records anything. Its margin is the enclosure a straddle would carry: `[0, x]`, or `[x, f64::MAX]`. My addendum had the door call `k_stats::straddle`; that leaves the misleading `Positive` on the record beside the escalation, and this does not.
- **Can a new site still get a definite sign from a lone upper bound?** Not here: `Margin::bound` and `bound_of` go away, and the site must name its side. With C's helper they stay, and a site that does not know of the helper repeats the fault. That is what decides it for me. The helper's reading of a one-sided bound as a pair is right, and is what the terms implement.
- **A site that holds both ends** writes one margin with both: `Margin::between(lo, hi)`, or `Margin::sign_of(closed).plus_between(q_lo, q_hi)` for the volume. It answers the sign that both ends show, and otherwise is undecided over their hull. This is C's withdrawn term, and I would restore it.
- **What a passing row records:** one verdict, as today, for all three doors. This is my condition on D4. Two separate `less` decisions record two verdicts at a leaf, while the witness's re-derivation records one, and `own_sum`'s doc asks for one verdict per check at every scalar.
- **Limb 1's floor** keeps its own door (`MissMeter`). Its question is "is a miss shown", so its `Zero` is a true answer to that question. Through `at_least` it would escalate on every good edge. Its doc should say that this `Zero` shows no coincidence.
- **Existing callers:** retiring `Margin::bound` means visiting all of them. If this unit should stay small, it adds the doors and uses them for the envelope and the volume, and the row for the other callers removes `Margin::bound`. The final state is the one without it.
