DESIGN: a volume against a bound

## Recommendation (likely)

Keep a band on a volume held against a bound, because it is a true pointwise-ε statement; fix what the door and the text say it is; and give the door the Zero verdict that every other assertion has.

**The rule.** A measure asked against a bound is decided on *the least distance that some point of the boundary would have to move for the measure to reach the bound*. For a volume that distance is `|b − V| / A` to first order, and it is a lower bound: if every point moves at most t, the volume changes by at most t·A (plus second order in t × curvature). So "`(b − V)/A` is past the band" means "every body whose points all lie within ε of this one is on the same side of b", which is exactly what `[intrinsic.epsilon]` asks of a margin. It follows from `[intrinsic.no-guess]` (the geometry within ε does not determine the answer nearer than that) and it is the same rule `[tolerance.epsilon]` already states for an angle ("right where what it decides is true of the geometry to within ε").

**Why this is not the retired V/A.** `V/A` and `2A/P` divide a shape's *own* measure by its own boundary: an average thickness or width. It bounds no point's distance in either direction for the question it was put to (thinness: a body thin on average can have every pair definite, and the converse). `(b − V)/A` divides a *difference* of volumes by the boundary that would sweep it. It answers its question on both sides: past ε no within-ε body reaches b, and within ε a uniform offset by that much does. The two are spelled through one door today (`Margin::over_lever`, whose doc still blesses V/A and 2A/P by name) and described by one phrase ("mean boundary displacement"), which is why the census could not tell them apart. The brief's "it is the distance of no point" is the phrase's fault: it is the least distance of the point that moves most.

**What is actually wrong with the door** (three things, all in the final state):
1. *It drops Zero.* `relation_step` counts only a definite sign as held, so a margin the funnel reads Zero ends `Stop::Band`. The length neighbour (`editor-core` `decide_assertion`) does the opposite: "at the bound exactly, a non-strict relation holds", and `=` holds on Zero. Two implementations of `value rel bound` that disagree at the bound. Final state: one relation decision, used by both: `≤`/`≥` hold on Positive or Zero, `=` (a `Contains` whose ends meet) holds on Zero, a definite wrong side fails, and only the sliver between ε and K·ε is undetermined.
2. *It says "mean".* The door, `Settle`'s docs, `Settle::Resolution`, `whole_width_len`/`mean_boundary_displacement` and the clause call the quotient a mean displacement. It gets its own margin door in `geom-core` (a measure's difference over the boundary that sweeps it), stated as the least displacement, with `over_lever` losing its V/A and 2A/P sentences as the SCALAR row already requires.
3. *Its band stop tells the caller nothing.* `Stop::Band` returns `Ok` with no cause. It should carry the funnel's `Indeterminate` and the recourse `ASSERT_BOUND_DECISION` already words (move the bound; tighten ε, valued from the margin), as an `Unevaluated` assertion does.

## Premise check

- **Confirmed by running** (a temporary test on main, reverted; ε 1e-9, K 10): unit cube `≤ 1`, `≥ 1`, `Contains[1, 2]` all `Stop::Band` at `f64`, and `≤ 1`, `≥ 1` at `Interval`. A 1×1×(1+d) box asked `≤ 1`: Band for d up to 5.9e-8, `Holds(false)` from 6.1e-8 (the threshold is K·ε·A = 6e-8). So the band is one undivided [−Kε, Kε]: the door has two states where the funnel has three.
- **Correction to the brief:** "any volume within Kε of boundary displacement of the bound ends in Band" is true, but the defect it points at is not the lever. It is that Zero is discarded, and that the wording makes a displacement read as an average. The two clauses do not conflict in substance; `[tolerance.measure]`'s words do conflict with `[intrinsic.epsilon]`'s, and those words are the weaker text (below).
- **No caller inside the kernel** asks `AtMost`/`AtLeast`/`Contains` (grep of `RelOp`, `relation_step`, `contains_step`: only `settle_on`). The kernel's own questions are `Sign`. Callers are the Rust/Python API and tests near a closed form. The need is real all the same: `Measure` of a volume plus E10's assertion will ask exactly this, and `decide_assertion` would otherwise compare m³ against a band in metres (the F16 flag it already carries for angles).
- **Provenance.** `[intrinsic.epsilon]`'s sentence: agent-written in PR 5230 (2026-10-16) from Ev's words in chat that day (V/A "is not checking 'things are right to within distance eps'", quoted in the SCALAR row); listed in that PR's body as decision 4 and merged with Ev reviewing; shortened in d7e0ae28b (2026-12-23). So: Ev asked for it. `[tolerance.measure]`'s "enclosure lies wholly in the band" and "only to ε of boundary displacement": orchestrator-written in PR 5574 six days later. Ev's own words there are the predicate door and no default; Ev said "looks good!" on the no-default text and never commented on the metering. Approved in passing. The checkout is shallow, so this is from the PRs, not `git log -S`.

## The final states

**A. A displacement band with Zero (recommended).** As above. Makes true: one rule for every assertion (length, clearance `d − c`, volume); a part designed to its limit passes; no caller computes ε·A itself. Leaves possible: a first-order lever, sound only by K's headroom (the second-order term is ε × mean curvature, at most a few percent where pairs are definite; K > 2 covers it). Reversible: yes, the door's signature does not change.

**B. The enclosure alone, no band** (what PR 5119 did for the sign). Holds iff the enclosure is wholly at or under b, fails iff wholly over, else the quadrature refusal with the bracket. Makes true: V/A-shaped arithmetic leaves the door entirely; `Stop::Band` goes. Loses because: (i) at the bound the answer turns on rounding (the `f64` cube's enclosure is the single value 1 and holds; the `Interval` cube's is [1−u, 1+u] and refuses for ever), which is the numerical particular `[verdicts]` has a band to exclude; (ii) it claims the volume of the body as described is known finer than ε·A, which `[intrinsic.absolute]` does not give (a fitted trim within ε moves the volume by up to ε × the area it bounds); (iii) every caller that wants "equal to my closed form" re-derives ε·A by hand, as `volume_holds` does today with `2·K·ε·A`. The sign is different: no within-ε motion flips a sign unless the body is thin, and pairs already judge thinness, so there the band was a second reader of one fact. For a bound there is no other reader.

**C. The model's tolerance as part of the enclosure's width** (pad the bracket by ε·A, then decide bandless). Same lever as A with K = 1 and no Zero: a second decision procedure beside the funnel (`[one-way]`), and the unit cube never passes `≤ 1`. Loses to A.

**D. Remove the deciding predicates** (the door keeps `Sign` and `Resolution`; callers compare brackets). Contradicts what Ev asked for on PR 5574 ("could we just pass the predicate in?") and moves the same comparison into every caller. Not recommended.

## The three cases (ε 1e-9, K 10)

| case | today, `f64` and enclosure | final state A | B |
|---|---|---|---|
| unit cube, "at most 1" | `Band`, both lanes (run) | `Settled(Holds(true))`, both lanes: margin 0 reads Zero at both ends of the enclosure | `f64` holds, `Interval` refuses `Undecided` |
| part 1e-7 m³ over a typed bound | A = 6 m²: `Holds(false)` (1.7e-8 > Kε). A ≈ 19 m²: `Band`. A ≈ 200 m²: `Band` (all run at `f64`) | A = 6: `Holds(false)`. A ≈ 19 (5e-9, the sliver): undetermined, with the cause and "move the bound, or ε under about 5e-10 decides it". A ≈ 200 (5e-10 ≤ ε): `Holds(true)`, since a body within half a nanometre of this one meets the bound | `Holds(false)` at every area |
| curved body, enclosure stops narrowing (`Floor`) with b inside | wholly within Kε·A of b: `Band`; else `Err(Undecided { volume, stop: Floor })` (the sweep test `a_relation_run_out_at_the_wall…` pins this) | wholly within ε·A of b: `Holds(true)`; wholly in the sliver on the wrong side: undetermined with cause; else the same `Undecided` with its bracket. At `f64` a settlement is still confirmed on the interval re-derivation, as now | always `Undecided` |

In A the enclosure rule is: `≤` holds when the margin at the volume's high end is Positive or Zero; fails when the margin at its low end is definitely Negative; is undetermined-in-band when no narrower enclosure could change that (both ends in the wrong-side sliver, or one there and the other Zero is *not* terminal: it refines, since a narrower bracket may land in Zero); otherwise refines.

## The door's other purposes, and other measures

- **Sign:** unchanged. It is already read by the enclosure alone (`Band::enclosure_sign`, `Margin::sign_of`). Its `Stop::Band` means only "the enclosure is exactly zero"; that stop is better named for what it is once the relation's band stop carries a cause (implementer's call).
- **Resolution:** stays a length and keeps its ε floor, for the same reason: it is the boundary displacement the bracket's width amounts to, and the model defines no volume finer than ε of it. Only the word "mean" goes. (Under B it should instead be a volume in m³ and the ε floor has no ground.) Off the question: the tour, benches and examples all pass 1.024e-6 m, the relic of the withdrawn 1024·ε default, which is not "what the caller needs".
- **Moments** (first, second): the same rule, with the lever the integral of the integrand's magnitude over the boundary. Not built; nothing asks.
- **Area, and length along a curve** (unsure): pointwise displacement does not bound them from above (a surface within ε of another can have any larger area), so the rule gives them no band from ε alone. What bounds them is what the kernel's constructions promise beyond pointwise ε (a trim within ε moves a face's area by at most ε × its perimeter; an exact carrier adds nothing). No caller asks today (the door's predicates read the volume only), so I would not build it, and would say in the clause that the lever is each measure's own and that a measure with none is not offered against a bound.

## Ratified text, in the words I would put

`[intrinsic.epsilon]`, last sentence (Ev's own; substance kept, the distinction added):
> A quantity that is not such a distance decides nothing against ε: a shape's own measure over its own boundary (a mean width 2A/P, a mean thickness V/A) is an average, and the distance of no point. A difference of measures over the boundary that sweeps it is such a distance ([tolerance.measure]).

`[tolerance.measure]`, first bullet, after "or a containment":
> A relation against a bound is decided as any assertion's is ([verdicts]): on the least distance some point of the boundary would have to move for the measure to reach the bound. Up to ε the measure is the bound, and `≤`, `≥` and `=` hold; past K·ε it is on one side; between them the model does not say. Today's means for a volume is the difference over the measured surface's area, which bounds that distance from below to first order.

and "the enclosure lies wholly in the band" becomes "the enclosure lies wholly in the sliver band, where no narrower one decides it".

Second bullet: "the mean boundary displacement it needs" becomes "the boundary displacement its width may amount to (the width over the measured surface's area, today's means)"; "The model defines its measures only to ε of boundary displacement" becomes "A volume is defined only to what moving the boundary by ε would change, so no finer resolution is offered."

`[tolerance.margins]` (i): "a measure over the lever at which it is a point's displacement" already admits the door; no change beyond the *Not yet* it carries.

## What Ev has to decide, and what already follows

Follows from what Ev has said (no question needed): V/A and 2A/P as shape averages decide nothing (PR 5230, 5119); the sign is read by the enclosure alone (PR 5119); the door takes the caller's predicate and has no default (PR 5574); one decision per fact (`[one-way]`), hence one relation rule shared with `decide_assertion`.

For Ev, one question: **is "the least distance the boundary must move for a volume to reach a bound" a distance that ε may judge?** Yes gives A, with the text above; the Zero verdict then follows from the length assertion and is not a second question. No gives B: the relation is read by the enclosure alone, `Stop::Band` and the ε floor on a resolution go, a resolution becomes a volume, and a volume equal to its bound has no stable answer across scalars. Ev's "i thought we were getting rid of V/A entirely" on PR 5119 was about a thickness; I would put the question to Ev with the two quotients side by side, since that distinction is the whole of it.

## Confidence, and what I could not check

- A over B: likely. That `|ΔV| ≤ t·A` to first order with equality at a uniform offset: sure. That K's headroom covers the second-order term on every valid body: likely (argued from pairs being definite past K·ε; not measured on a body with band-scale curvature; a thin wire of radius 10ε is 5% over).
- That Zero should hold for a volume as it does for a length: sure given A.
- Area and length having no modulus from pointwise ε: likely; what the kernel's fitted surfaces promise beyond pointwise ε I did not trace through `[edges]`: unsure.
- Not checked: the Python wording of the band stop; whether `Budget`-level behaviour changes (I believe not).
- Off the question, for the SCALAR row or a new one: `Margin::over_lever`'s doc still names 2A/P and V/A as its cases; `decide_assertion` and `relation_step` are two copies of one decision; the 1.024e-6 m resolutions in the tour, benches and examples.

Tree left clean; nothing pushed. Available for a second round.
