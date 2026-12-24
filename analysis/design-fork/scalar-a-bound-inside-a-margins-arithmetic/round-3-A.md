DESIGN ROUND 3: a bound inside a margin's arithmetic

(A.) Read at `729711c14`; nothing run, since no answer turned on it. The settled points hold, with one amendment under E1.

## E1. Where the net lanes of check 4 compute: moved, to C. Build the final form now. (`likely`)

**Fact 1 decides it.** `d`, the radii and `v_reach` are values over a parameter box, and handing them to `Interval` is the conversion that clause 3 withholds. I had argued the split from "no verdict is lost", which is the sort into lanes that clause 3 rejects. The net arithmetic therefore runs at the run's scalar in `Held<T>`, in one body with the closed-form lanes. The fitted lane has no such arithmetic: its envelope is limb 2's `f64`, and it only decides and stores it.

- **Fact 2's interim is for a lane that is not generic yet.** Check 4's arithmetic is generic today; only the hull (`projected_hull`) is not. So the interim belongs to the hull's lift, and arrives with the bracket unit that the parked row waits on.
- **What the parked row finds later.** With `Held` built now, the envelope's body stands: the row changes how `f_sup`, `rho_lo` and `z` are made, and at most whether each enters by `Held::bound` or `Held::read`. With `Interval` built now, that arithmetic, its operands' lift and its tests are thrown away. `Interval` buys only the use of `Meters` unchanged; `Held` needs `Meters` bounded on the operations it uses.
- **Amendment to D2.** `Held` needs a second exit: its upper or lower end as an `f64`, read through the door, for the stored envelope. That is still a bound and never a `T`. C is right that `certified_hi` would store a different number from the one decided; my round 1 text had that fault.

## E2. Finality: moved, to C's flag. (`likely`)

**It has a caller**, because E1 puts the closed-form lanes through the same body, and their totals hold no lifted bound. An analytic-only reach or `carry` is a second. Marking those never final would split a true in-band case down to the drive's budget. "Never final" is shorter to state, but false of them. The rule in one sentence: a refusal is left open exactly where a bound went in.

## E3. The volume's ends: moved, to `Option<Ends>`

B's objection to bare `f64`s is right: a refused enclosure would report `NaN`, or two plausible numbers. But an `Interval` leaves every reader to remember to ask. `geom_core::Ends` already exists for this: "holding one is holding the proof that the value was asked", two `f64`s and no arithmetic. So the report holds `Option<Ends>` for the volume. Refused, a reader gets `None` in this form, `NaN`s in A's and C's, and ordinary-looking ends with a mark in B's. The stored `quadrature` part stays an `Interval`.

## E4. A bound alone answers one side. (`sure` of the rule, `likely` of the spelling)

**Yes: an upper bound past the band is undecided, never a sign.** An upper bound can show `Zero` (of a magnitude) or `Negative`; a lower bound can show `Positive`. Anything else it reads says nothing about the quantity.

**It lives in the margin's door.** The drive compares the decision's *record*, so a caller that re-words the refusal is too late. `edge_nurbs::upper_bound` shows it: its doc says "an upper bound shows no miss, so it is neither a definite refusal nor an ambiguity of the input", and it answers `KernelLimit`, yet the record still says `Positive`, which `classify_replay` counts as a turn. So `Margin::bound` becomes `Margin::at_most(x)` and `Margin::at_least(x)`, and `Held`'s two margin exits carry the same names. `envelope_verdict` uses `at_most`.

- **The flag of E2 then settles whether to split.** Past the band with a bound in it: open, since a smaller box may tighten the bound. Past the band with none, on the whole enclosure: undecided and final, since no split moves it.
- **A definite refusal of a wrong image is kept**: check 3's sampled residual is a value and not a bound.
- **On the wrong side today** (callers of `Margin::bound` and `bound_of`, by reading). *Upper bounds that can record `Positive`:* `edge_nurbs::upper_bound`; `ssi/certify.rs`'s `hull_limb`, its analytic limb 2, and `chart_domain_limb`; the `hi` of `props/closure.rs`'s junction. *Lower bounds that can record `Zero` or `Negative`:* `hull_sector`'s two channels, which refuse the sector definitely; `face_extent`'s first reading, whose doc admits it; the junction's `lo`. *Harmless:* `measured_miss`, the two `ssi` floors and `spline_trim`'s `Clear`, whose bounds are made only past the band's zero. *Neither:* `read_loop_tube`, whose extents have two ends, each to take its own door.
- **Two sites read a pair of bounds** (the junction, `face_extent`) and must ask the second where the first is undecided, and record one outcome.
- **Beyond this unit:** `x.less(sup)` is one-sided in the same way. I did not list its callers. It wants its own row.
- I agree with fact 4 by the same reading of `classify_replay`: a failed node with a turned record settles and becomes `FlipCrossing`. A row through the drive should be this unit's first red test.

## E5. The words: held at (a), nothing to ask Ev

Row 1, second column:

> stays a bound, and so does what is computed from it: it never becomes a `T`. It is decided, on the one side that it can show, or kept as an `f64`. *Today's means:* a margin carries one as its allowance, or in `Held<T>` where it meets several readings, and a kept bound is read off through the read door

**(a)** (`likely`). The first sentence is the ratified row, and "on the one side" is `[tolerance.recourse]` (iv) applied to a bound. The rest is means. B's question is answered by the row itself: a value that can only be decided on or kept as an `f64` is not a `T`. The PR body should say that the row's wording moved, and cite 7155, 8421 and 9181.

---

DESIGN ROUND 3, addendum (A.), on your two later facts. By reading at `729711c14`; nothing run. E2, E3 and E5 are unchanged.

**E4: the rule stands, and the straddle is its spelling. Two of my sentences were wrong.**

1. I wrote that a caller which re-words a refusal "is too late", since the drive compares the record. That is true only where the caller logs no escalation. `classify_replay` reads the node's escalation log first, and a turn only after it, so a caller that ends in `k_stats::straddle`, as `net_bound_refusal` does, is bisected although `HullSup`'s `Positive` is on the record. `edge_nurbs::upper_bound` alone logs none, so any other caller that ends on its `KernelLimit` without a straddle is still on the wrong side. I did not trace those callers.
2. I wrote that an envelope past the band with no bound in it is "undecided and final". Withdrawn. The upper bound means the quantity lies in `[0, x]`, which straddles the band, and the straddle door already says such an enclosure is never a terminal sliver. E2's flag still governs a refusal in band.

**What I would now build:** `Margin::at_most(x)`, for an upper bound on a magnitude, answers `Zero`, its in-band escalation, or a straddle from 0 to `x`, minted by the existing `k_stats::straddle` under the site's own straddle row. `envelope_verdict` and the upper-bound sites in my E4 list use it, and `net_bound_refusal`'s own closure becomes one call. `at_least(x)` answers `Positive` or escalates; where a site also holds the upper bound, the pair is a straddle, as `straddle`'s doc has it. I still prefer the door to a repair in `envelope_verdict` alone, because several sites have the same fault. But the repair in `envelope_verdict` alone, by the same straddle, is sound and enough for check 4 if you want this unit small.

**E1: unchanged, and simpler.** With `bracket_read` at `Sym` made the door's reading, `Held`'s second exit is just that read, and the stored envelope's end is taken by it. By reading, the same change would give the net hull its tight controls, provided `projected_hull`'s `read_brackets` lift goes through `bracket_read` (not checked). In my round 2 run `d` was formed from those same twin controls and read 4e-16 through the door. If so, the case where the chart's frame moves is cured by that branch, and not by this unit. It does not argue for `Interval` as the interim: clause 3 still withholds that conversion for the arithmetic.
