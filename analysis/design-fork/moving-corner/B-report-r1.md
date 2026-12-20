# Moving corner, round 1: designer B

## 1. Recommendation now

**Final state:** the family is certified. A verdict at `Sym` keeps its full promise: every member is embedded. Neither the drive, the budgets nor what a family verdict promises changes.

**Means:** the departure's order-zero reading reads the corner's offset off a separator anchored on that same vertex at the lane scalar `T`, through E12's door (the value's expression). It no longer reads it on the two interval enclosures the walk lowers to.
- Concretely, the lane keeps the `T` values of what a separator is anchored on: the vertex's stored point, the anchored plane's `n` and `q`, and the presented corner.
- `sign_on`'s `Zero::Point` arm (`Psi::corner_value` over |∇ψ|) asks the door wherever its interval leaves the read unsettled. That is E12's structure: the interval stays the fast path.

**Ratified text:** none in principle. The "Today's means" sentence of the order-zero clause is reworded with the code (§4).

**Confidence:**
- the mechanism: *sure*, now that it is measured;
- the means: *likely*;
- the final state: *sure*.

**What moved:**
- I recommended rebuilding the departure's presentations around the shared part (a frame-relative presentation). I withdraw that as the unit.
  - The measurement shows the order-zero read is the only stop on the measured leaves.
  - With it read correctly, the rates and the levered parting (`departs`, `parts`) settle at plain `Interval`, and nothing else stops.
  - A rebuild that nothing measured needs is a mechanism without a need.
- Designer A's point on my first report also holds. The presented corner (`p.corner(s,t)`, the face's surface at the vertex's chart point) and the stored vertex differ by a residual. A pure "the position cancels" presentation would still read that difference on two moving enclosures. So the frame is only the explanation of why the identity holds; it is not the means.

**What did not move:**
- the diagnosis: a family's motion read as an offset;
- the principle: a width the family gives a value is not an error of that value;
- the final state;
- D, E and F losing, as before.

## 2. Scope

- **Is order zero the whole unit?** It is for every measured leaf: the ten asks, and the reviewer's V notch at t ∈ [0.5, 0.501]. It is *not shown* to be the whole unit for wider ranges. At ±0.05 and ±0.1 they still refuse with the switch on, at the pair budget or at `RunCuts` (4096), untraced. So land order zero as its own unit; it stands on the measurement alone.
- **Does my wider means still earn its place?** Not now. It earns one only if the wide-range refusals trace to the case it addresses: the **straddling cells**.
  - Over a wide leaf, a fixed chart rectangle holds the corner at some members and not at others. `present_plane`'s positional readings (`along`'s span, the corner's `Local` returns, measured in the row's first section) then cannot present one piece for every member, and the cell splits without end.
  - A superset presentation fixes that. Each member's piece lies in that member's own sector at the vertex, whether or not the cell holds the vertex. That needs only that no *other* boundary is local at any member, which is a per-cell distance fact. Designers A and C name the same fix as a residual.
- **How to measure it.** Rerun the review notch at ±0.05 with `CAD_ORDER_ZERO` on, logged with instrument4.
  - If the stops are `Unpresented::Local` returns, or `needs_smaller` on cells holding the vertex at some members only, the superset presentation is the next unit and the next fork.
  - If they are rates or `parts` (a corner whose departure sine straddles the level over the leaf), that is honest splitting. It is the drive's, through E6's bisection of an unanswered question, not the walk's budget.
  - If they are `RunCuts`, that is a separate budget question.
  - My lean (unsure) is straddling: at ±0.05 the tip moves ~10× the cells beside it.
- **The other two sibling families** in the brief (the plate's V tip moving ±0.0005, and the slot floor moving ±0.001) should be rerun with the switch on before the PR. The slot floor is a moving shared *edge*, not a vertex. Order zero along a side (the `Zero::Side` arm's `zero_on`/`banded`, and the 48k failed Carrier reads per ask) is the same identity, and it may need the same door at that arm too. That is unmeasured.

## 3. Soundness of the narrow means

**When "the separator is through this vertex and the corner is this vertex" is a fact:**
- Only where the separator's anchor `q` is the vertex's own stored value at `T`, the same value and not one recomputed from an edge's line or a chart.
- Today `on.holds(at_v)` checks the vertex *key*, and the key alone proves nothing about the point.
- The unit must carry the anchor's provenance with ψ. One way: `Psi::Linear` built by `planes_through` or `one_shared_vertex` records that its `q` *is* vertex V's point, and the order-zero read consults that record, never the key.
- A plane anchored elsewhere (a midpoint, an edge's line at a parameter, the graph's root) gets no identity. It reads as today.
- The graph separator's corner value comes from an iterated root, which E12 gives no expression for in a box of real width. It stays on the interval read, and refuses honestly if it must. Graph reads failed there too (120k per ask), but the switch certified through the Linear ones.

**"Zero by construction" against "read through E12's door":** they differ, and the door is the sound one.
- The presented corner is the face's surface at V's chart point, not V's stored point. Per member it sits off V by the vertex's residual, which is real and up to ε.
  - Zero by construction certifies "offset exactly 0 at every member", which overclaims by that residual. It is sound only if the residual is conceded elsewhere, from tier 3's `[tolerance.residuals]` fact.
  - The door reads the actual offset: `n·(S(c(V)) − V)` as an expression. For planes its first-order enclosure is the residual plus second order in the motion. It decides within ε, which is exactly what the clause concedes.
- Where the corner and `q` are literally one `T` value, the door's normal form gives `Zero` anyway, so the door costs nothing over construction there.
- So: the door everywhere, no switch. The test-only switch stays a measurement.

**Must-refuse rows that reach the question:**
- **(a) A body-level family whose members cross beside a moving corner at some member, while every profile and tier-3 check passes.** For example, a loft or sweep between two polygons whose correspondence twists, so that two side faces sharing a vertex fold through each other past some parameter value. The leaf holding that member must not certify. It refuses, or its sign changes and the drive bisects.
- **(b) Unit rows in `injective.rs` with `Sym`-wide pieces:**
  - a vertex-anchored plane where one face's leaving sine changes sign over the box: it must not certify;
  - a plane whose `q` is a *different* point carrying the same vertex key in `on`: it must read as today, which pins that the identity keys on provenance, not on the key;
  - a corner presented off V by more than ε at some member, built by perturbing the chart point: it must refuse.
- **(c)** The measurement's soundness probe is weak, as the lane says: the must-refuse families stop at the profile. Row (a) is the one that pins the unit.

## 4. Ratified text

The sentence (`[topology.tiers]`, "A side, and the order it is read at"):
> "Order zero is among the lower orders: a shared vertex or edge lies on each of its faces' surfaces only to within its residual ([tolerance.residuals]), so the proof reads it as on a separator through it where its offset is decided within ε. Today's means: the value of the separator's implicit at the point the corner is presented from, over its gradient's length, decided zero at the band."

- **The principle stands as written.** "Its offset" is the vertex's offset off a separator *through it*. At each member that is the residual, and the family's motion was never part of it.
- **I withdraw my first report's proposed principle sentence.** It is implied, and Ev's PR 9181 ruling makes this a change of means.
- **The "Today's means" sentence becomes, with the code:**
  > "Today's means: the value of the separator's implicit at the point the corner is presented from, over its gradient's length, read at the lane's scalar through the value's expression (ERROR-DESIGN E12) and decided zero at the band."
- **"A stored bracket enters as itself, and the verdict then holds for the whole family"** (Ev's own words, PR 6821, per designer C): unchanged. A verdict read through the door is still a verdict on every member.
- **E7: no change for this unit.** Designer A's proposed E7 sentence (a parameter-indeterminate read leaves the leaf undecided and does not walk to the budget) becomes needed only if §2's wide-range trace finds rate straddles. Hold it until then.
- **E12: none.** This is its door reaching one more read.

## 5. Premises the measurement falsifies

- **Designer A's width fit**, "≈ (motion) × sin(turn)", with the ten-point table, is false. The measured width is about 2× the motion (1.79–2.30 Δh), with no sine factor. A's table matched the thresholds, not the mechanism; A's identity diagnosis stands.
- **Designer A's "unknown"**, whether the directions and `parts` resolve over a 4× turn: answered yes, on these leaves.
- **Designer C's estimate "≈ 2·|n_y|·Δh"** is confirmed.
- **Designer C's open question**, whether a Linear or a graph separator certifies: answered. It is Linear through the vertex; graph reads also fail and are not needed.
- **My own first-report premise** that the straddling cells and the frame presentation belong to this unit: falsified for the measured leaves (see §1).
- **The row's "Classification (b): real spread, not a lost correlation"**: falsified. It wants a dated correction section.

— designer B
