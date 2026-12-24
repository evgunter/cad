# Unit: check 4's envelope is a bound, stored as the end that was decided

Row: `work/scalar/projected-hull-bounds-are-operands-of-t-arithmetic.md`, a child of the P1 `from-computed-claims-a-zero-tangent-at-a-dual`. Design: `briefs/fork-bound/decision.md`, points 3 and 5, and of the reports beside it `round-2-C.md` D1 (the measurement), `round-3-A.md` E1, `round-1-C.md` (the consumers). Common brief: `briefs/implementer-common.md`. Branch `scalar/check-4s-envelope-is-a-bound`. Letter M, tier SINGLE.

It stands on two units: `Held<T>` (`scalar/held-is-arithmetic-over-a-bound`) and a bound's two ends (`scalar/a-bound-answers-the-side-it-bounds`). If either is not on main when you start, branch from it and merge main as it lands.

**The change.** `PcurveCertificate::envelope` is an `f64` on every lane.

- **The arithmetic stays at the run's scalar.** Over a parameter box a lane computes at the pair (DESIGN `[scalars]`, PR 8421's clause 3), so nothing here is handed to a plain `Interval`. Where a hull bound takes part (`projected.rs`'s `axial_floor`, `part_reach_of`, `apex_reading`, `net_incidence` twice, and `pcurve_cache.rs`'s `fitted_lane`) it runs in `Held<T>`. Where none does (the closed-form lanes) it runs at `T` as it does today, and a total that is zero by identity at `Sym` still is.
- **The number stored is the end that the verdict was given on.** At `Sym` over a wide box the plain bracket and the read door part ways: 0.111 against 2.0e-6 in the measurement. A record that holds the first beside a verdict on the second is a fault that three designers missed. Write that row first.
- **An envelope passes or is open.** No lane of check 4 answers that a residual is exceeded on its envelope alone. Unit 1 does the verdict; see that no lane goes round it.
- **The consumers** take the `f64`: `quad_lane` and its rotational siblings, `clearance::measured_allowance` with `RowAllowance` and `cover`'s chord slack, `boxes`, `one_record`, `certify`. The designers' lists were made by reading; `git grep -n "certificate().envelope"` is the list. Whoever folds it with readings at `T` folds a bound, so the result is a bound too. If a tangent leaves such a fold today, say who reads it.
- `projected_envelope` is bounded `T: Decide` and called only where the scalar certifies. Bound it by what it means (`T: Certifies`), so that no dual reaches it by type.

**The measurement to repeat, on your build:** check 4 at `Sym<Interval>` on the quarter and on the bulge, translated over boxes from 1e-6 to 1e-1. On main it refuses from 1e-4. In the design's probe it certified throughout. Then on the drives: which documents of the corpus settle in fewer leaves, or settle at all where they did not?

**What may move.** At `f64`: nothing, to the bit, neither a stored envelope nor a verdict; show it over the corpus. At `Interval`: a stored end can move by the rounding of one more or one fewer operation; look at the golden bodies. At `Sym`: leaves that refused may certify, which is the unit; anything the other way is a stop.

The gate loses six marks. `docs/predicate-dimension-audit.md` follows the predicates that you touch. The DL5.2 text on `decision.md` goes in as far as it is true then.

**Other lanes:** the volume (`briefs/a-volume-is-a-sum-beside-an-enclosure.md`) also touches `quad_lane.rs`, in the midpoints and not in the envelope's reads. Whoever is second merges.
