## For Ev

**Recommendation** (`sure` on the direction, `likely` on the exact form of the identity): between samples, the touch of a tangent edge is decided on a margin at the build's own scalar that carries a symbolic identity, as the witness's bound already does. The identity is the edge curve's own formula, with its curve parameter left free, substituted into the implicit equation of each of the two surfaces. Where both substitutions are the zero form, the curve lies on both surfaces at every member of the box, so the separation is zero at every member and the touch is decided `Zero` at any box width. Where they are not, the number decides as today.

**Terms.** A *tangent edge* (`TangentIntersection`) is a curve along which two surfaces meet with a common tangent plane, here a fillet cylinder's straight seam with the flat wall it runs into. Its *witness* is the curve the edge stores. The *touch* is the two surfaces' separation along their shared normal, `s = c₁d₁ + c₂d₂`, with `dᵢ` the witness's signed distance from surface `i` and `cᵢ = ±1` its side; the witness's own offset along the normal cancels in it (your ruling, PR 4595). *Between samples* means bounded over the whole edge, not at stations. A *box* is a range of the document's parameters; every member is one ordinary model. A *free identity* (your ruling, fork row 204, PR 5728) is an expression attached to a numeric bound: the bound keeps its number, and where the number does not decide, the symbolic tier asks whether the expression is identically zero (E12).

**The setting.** A rectangle with `r = 0.25 ± 0.002` fillets, extruded. On the bottom-left seam the witness is the line through `(r, 0)` along `z`; the wall is `y = 0`; the cylinder has axis through `(r, r)` and radius `r`. At every member the line lies on both, so `s = 0`. Today:
- at each sample the touch is `r₁ − σ·r₂` computed at the build's scalar, so it has an expression and is decided;
- the witness's bound against each surface (C2's limb 2) is a number with the free identity attached, and is decided `Zero` by it;
- the touch between samples is returned as a bare interval, `[−4.06e-3, 4.06e-3]`, with no expression at all, and is refused.
The width is `|0 − r| − r` taken on two separate brackets of one parameter. It is first order in the box and never clears a `1e-9` band at any box a tolerance study would use.

**Correction to the question as it reached me.** It was put as "the loss is in the reader". The reader cannot be made to see this, and E12 already says why: once one parameter has become two intervals, no arithmetic at the site recovers the dependence ("Rejected: per-site re-association"). What is missing is not tightness. It is that this one margin leaves the build's scalar on its way to the decision (`tangent_touch_limb<T>` returns `Interval`), so the tier E12 put ahead of every numeric decision is never asked. (`sure`)

**The principle.** E12: an identity decides symbolically at any box width; the interval is the cheapest enclosure and "may settle a read, never leave one unsettled". DESIGN `[scalars]`: a value over a parameter box is read through its expression. `[unrepresentable]`: a function generic in the scalar that returns a fixed numeric type has, at the symbolic scalar, no sentence saying what its result means. The proposal makes the touch follow E12; it changes none of these clauses.

**Why it is right as a final state.**
- The touch and the witness bound are the same kind of thing: a certified numeric enclosure of a quantity along the edge, claimed zero. One of them carrying its identity and the other not is the asymmetry the refusal is evidence of.
- It is sound on one condition, which holds: the identity being the zero form implies the margin's real is zero at every member. Curve on both surfaces gives `d₁ = d₂ = 0`, so `s = 0`. (`sure`)
- It is sufficient, not necessary: a witness displaced along the shared normal has `s = 0` and a nonzero identity. That case is read by the number, as today (the fixture with the witness `0.8ε` off both surfaces still certifies, since the number settles it before the identity is asked). (`sure`)
- It reads exactly the edges whose witness bounds are decided by identity, and no fewer: it is the same expression. A circular seam works through the tier's rule for `sin² + cos²`; a witness found by iteration has no expression and stays on E12's named frontier. (`likely`: I ran the straight seams only.)

**Measured.** With this one change (the two substitutions joined as a sum of squares), the closing test `a_boxed_filleted_rectangle_keeps_its_fillet_axes` passes at `h = 0.01` and `0.1`. The numeric touch read between `±4.1e-3` and `[−0.85, 0.48]` on those seams and every one was decided by the identity. The touch is the only stop on that body. (`sure`; one test, no wider suite run.)

**What ratified text changes.**
1. Fork row 204 gave the free identity to limb 2 alone, and the gate that enforces it says "adding a site is a design decision". This adds the touch. That is the question for you.
2. C7 (`crates/geom-brep/README.md`) gains one sentence after "decided at ε": over a box the touch's margin carries the curve's free residual against both surfaces as its identity (today's means).
3. E12 itself: no change. Its sentence that the proven-zero check "leaves out `Decide::free_identity`" covers the new margin as written.
4. A clarification I would make whichever way you answer: the door's doc and the gate's header say the identity must be zero "exactly when" the margin is. Soundness needs only one direction (identity zero ⇒ margin zero). I would state the one direction as the principle.

**Alternatives, and why each lost.**
- **Leave it; let the driver bisect the box.** The width is first order with constant about 0.4, so a leaf clears only below about `2.5·ε`. This is E12's opening defect ("refuses all of its mass as `Budget`") on one check.
- **Make the numeric reader tight** (carry the dependence through the enclosing nets, or form the distance at the build's scalar before bracketing). E12 rejected both forms: affine carriage has a ceiling, and the cylinder's distance is `√(r²) − r`, which is not the zero form without a sign fact. The implicit equation `ρ² − r²` is a polynomial, which is why the identity is written on it.
- **Skip the touch where both witness bounds were decided by identity.** Same verdicts, but the certifier would branch on how an earlier decision was reached. A decision's provenance is not a value anything else reads.
- **Zero each surface's term separately** (a surface the curve provably lies on contributes exactly 0, the other is read numerically). Strictly more complete: it would also decide an edge where one bound passes on its number and the other by identity. It needs the certifier to ask "is this form zero" outside a decision, which E12 allows a construction choosing between two spellings "and for nothing else". I found no body that needs it. It can be added later without undoing the recommendation. (`unsure` whether such a body exists.)
- **Attach `c₁F₁ + c₂F₂` of the two implicit forms.** Unsound: implicit values are not distances, so the forms can cancel where the distances do not.

**Question 1.** May the free identity be attached to the touch's between-samples margin as well as to limb 2's, on the rule "a certified numeric bound on a quantity claimed zero along an edge may carry an identity whose vanishing implies that quantity is zero at every member, formed by the code that formed the bound"? On yes: build it, C7 gains the sentence above, the gate lists the constructor. On no: the row stays open and the BOXFINISH row parked on it stays parked.

## For the orchestrator

**Final state of the code, as I would build it.**
- `edge_nurbs::tangent_touch_limb<T>` returns the margin at `T` (the enclosure hulled into `T`, then `free_identity`), not `geom_core::Interval`. `NurbsLane::tangent_touch` and the `NurbsLaneOf` impls follow. Both deciders take it unchanged: `certify.rs` (`tangent_gap_hull_sup`) and `topo::boolean::contact_verify::span_witness` (`contact_tangent_touch`). The second has the same defect today and is fixed by the same signature; I did not run it.
- One private constructor in `edge_nurbs.rs` for "a numeric bound with its free identity" (`limb2_enclosure_as` already is most of it), used by limb 2 and the touch, so `free_identity` still has one call site and the gate's allowlist stays one file. The gate's header, `Decide::free_identity`'s doc ("one caller is limb 2") and `read.rs`/`scalar.rs` mentions get re-worded.
- `touch_enclosure` (the reader) is unchanged. Nothing in the profile, the sweep or the fillet changes.
- At `f64`, `Interval` and `Probe`, `free_identity` is `self`: no behaviour change off `Sym`.

**The probe** (on `d86c590da1`, scratch worktree, since removed): a `tangent_touch_margin` beside `tangent_touch_limb` doing exactly the above with `r1.powi(2) + r2.powi(2)` over two `free_residual` calls, called from the certifier only. `cargo test -p sweep --test all a_boxed_filleted_rectangle_keeps_its_fillet_axes -- --ignored`: ok, 17.9 s, debug build (so the tier's `debug_assert` on a proven zero ran and held).

**Open points for the implementer and reviewers.**
- *Joining two residuals.* `free_residual` already joins spline spans as a sum of squares ("zero only where each is"). That holds in a formally real field; the tier's `sqrt` atoms satisfy `sqrt(X)² = X`, and for a negative `X` a sum of squares can vanish without its terms vanishing. I did not find a reachable case (a negative radicand is an invalid value first), but the clean form is two zero tests, not one sum. `unsure`; worth a reviewer's attention, and it is a question about limb 2's existing span join as much as about the touch.
- *Two free variables.* Each `free_residual` call mints through `free`; whether two calls share one indeterminate does not affect soundness (each form is zero for every value of its variable).
- *Not measured:* a tangent seam with a circular witness over a box (a torus fillet's rim, a revolve's seam, a fillet against a cylinder). Body: any boxed fillet whose band is a torus, or a boxed revolve with a tangent join. If it passes, the recommendation covers the family; if it refuses at the witness limb first, the gap is limb 2's and predates this; if the witness limbs pass and the touch refuses, the per-surface alternative is needed after all.
- *Not measured:* the wider suites and the gates under the change; the K-stats symbolic counts move (pins that count `symbolic` decisions on tangent bodies will shift).

**Provenance I checked.**
- The touch as a fact about the pair, the witness's offset cancelling: Ev, PR 4595, as cited in PR 7880's body. I did not open 4595 itself.
- The signed reading on a shared partition (C7's between-samples sentence): agent-written in PR 7880 (commit `7f99220ae1`, 2026-11-29) to a TANG row's "Decided" section, marked "retroactive Ev review" in the code. PR 7880 has no comments.
- The free identity at limb 2: Ev's ruling, fork row 204, recorded in `docs/dual-review-log/rows/PR-5728.md`. The restriction to limb 2 and the gate are the implementing PR's text.
- E12: Ev, PR 1712.

**Errors or gaps in the brief.** "The loss is in the reader" (above). The row's title says "from a box a millionth wide": consistent with a first-order width, nothing to correct. The brief's facts on the trace matched what the probe printed.

**Off the question.**
- The gate header's and the trait doc's "zero exactly when the margin is" overstates the condition (item 4 above); it belongs with this change.
- `tangent_touch_limb` and `touch_enclosure` take `band` only to steer refinement; returning `Interval` from a `T`-generic function is the shape to look for elsewhere. I did not sweep for other span readers that hand a bare interval to a zero decision (`PlaneNurbsHull` is the first place I would look). That sweep is a row for SELECT, not part of this answer.
