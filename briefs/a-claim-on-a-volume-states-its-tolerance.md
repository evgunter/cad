# Unit: a claim on a volume states its own tolerance

Row (P1): `work/scalar/a-volume-relation-is-held-against-epsilon-as-a-mean-thickness.md`; its *Done when* is the list of what to build. Text: `docs/DESIGN.md` `[tolerance.measure]`, as Ev approved it on PR 10110 (2026-12-23). Read that PR's body and its comments: they hold the reasons and a worked example. Common brief: `briefs/implementer-common.md`. Branch `scalar/a-claim-on-a-volume-states-its-tolerance` from `origin/main` (at or after `35e8d240a0d`).

**The rule.** Take every body that could be had by moving this one's boundary points by less than ε. The claim *holds* if none of them has its volume past the bound by more than the claim's tolerance, *fails* if all of them do, and is otherwise undecided. An undecided claim names the least tolerance that it would hold at.

**Today's means.** Widen the certified enclosure by δ, a bound on what such a move can change, and read the widened enclosure alone, as `Settle::Sign` is read. With `≤ b` and tolerance τ: holds where `V_hi + δ ≤ b + τ`, fails where `V_lo − δ > b + τ`. No band, no K, no division by the area.

## What to work out

1. **δ.** `ε·A` is right to first order only, and it is short where the body curves outward: 5% on a wire of radius 10ε, 10% on a ball of that radius. "Holds" is a promise about every such body, so δ has to be a bound. A candidate, not a decision: `ε·A·(1 + 2/K + 4/(3K²))`, which is a ball whose *diameter* is K·ε, the least that two sides of a body may stand apart. Say what you assume of a body for your δ to hold, and what is true of a body with edges, where the parallel body also grows round them. If no bound can be had without a new measure of the body, stop and tell me what you found. `A` is read at its upper end.
2. **The door.** `Settle::AtMost` and `AtLeast` take the tolerance, required: no default, zero allowed, a negative one refused typed. It is a scalar of the body's kind, as the bound is, so that a formula of the limit can be written for it. `Contains { lo, hi }` states its room as its two ends and gains nothing. Rust and Python alike (`crates/pncad-py/src/py/value.rs`, its stubs and docs).
3. **What an undecided claim says.** Two ends, told apart: *the model does not fix the volume finely enough* (no narrower enclosure would help), with the least tolerance and, where one would do, the ε; and *the refinement stopped first*, as today. `Stop::Band` says neither today. What each message offers follows `[tolerance.recourse]`.
4. **When the walk stops.** As soon as no narrower enclosure could decide it, and never while one could: the clause says so.
5. **What is logged.** The claim is still a named decision, recorded at every round it is asked. `Settle::Sign` is the pattern (`Band::enclosure_sign`, `Margin::sign_of`).

`Settle::Sign` and `Settle::Resolution` do not change.

## Watch for

- **Callers that widen by hand** (`2·K·ε·A` in `volume_holds` and others): they state a tolerance now. Read each moved number. A claim that was `Holds` may be undecided only where its tolerance is under δ.
- **The empty body**: area zero, and the quotient poisons today. A containment with its ends reversed: compare the two numbers, with no area in it.
- **The recourse roster** (`crates/topo/tests/recourse_roster.rs` lists both functions) and the payload sweep in `scripts/run-gates.sh`.
- A lane running beside you changes how a *length* and a *clearance* meet their bound (`editor-core` `measure.rs`, `topo` `clearance.rs`, `geom-core`'s funnel). Leave those alone.

## Done when

- the row's five points are true, and the *Not yet* in `[tolerance.measure]` is gone with them;
- rows for the PR's table (the 100 × 100 × 10 mm plate against 100 cm³ with a tolerance of 0.1 cm³ and of zero, four thicknesses), a unit cube at 1 m³, a thin sheet, a curved body whose enclosure stops first, and the two boxes joined in either order; at `f64` and at `Interval`;
- a row that takes bodies within ε of a given one (a thicker plate, a grown ball and wire) and shows that "holds" was true of each, red when δ is `ε·A` alone, if you can find a body on which it is;
- each new row reddens under a mutant that you name;
- `docs/predicate-dimension-audit.md` and `crates/topo`'s docs say what the door now asks.

Letter M: one reviewer, a full review, on the frozen head you report. The row stays open: I close it.
