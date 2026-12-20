# Moving corner, round 1: designer C

## 1. Recommendation now

**Final state.** Every family is certified as a family. The kernel reaches that through two pieces of work, only one of which belongs to this fork:
- **This fork's unit, which should be built now.** Beside a vertex the separator was built through, the departure's order-zero check is not read as a value. The separator passes through the vertex's stored point at every member because of how it was built. The corner as presented departs from that point by the vertex's residual on its face, and tier 3 has already decided that residual within ε. The question reads that fact from the verdict and does not decide it again (`[topology.tiers]`: it "reads tier 3's facts from its verdict and never decides one again"). This applies at every scalar, not only at `Sym`, and it is not an interim.
- **Already decided, not this fork's.** E12, as decided on PR 8421 (2026-12-06): "The lanes run at the pair … the chart cell's coordinates read as further bracketed symbols". The lift row (`work/boxfinish/tier-3s-lanes-lift-…`) left `injective` "unbuilt, … until a driven population crosses it at width". Three populations now cross it, so the row's `injective` line should be unparked and re-priced.

**Means of the unit.** Where `sign_on`'s `Zero::Point` arm finds the separator lists `at_v` by construction, it takes the corner's offset to be zero, with the conditions in §3. A plane that only holds the vertex to the band (`Banded`) is not built through it, so it keeps today's reading by value.

**Ratified text.** The today's-means sentence of `[topology.tiers]`' order-zero passage changes (§4). E6, E7 and E12 do not change.

**Confidence.** Likely that this is the unit and that it is sound under §3's conditions. Sure that it is a change of means, not of principle.

**What moved, and why:**
- **The means moved.** In my first report the order-zero read went through E12's door. I now hold that it should be read from how the separator was built plus tier 3's fact. Four reasons:
  - The measurement shows that a structural zero is enough: with it, nothing else stops.
  - E12's door settles this read only where the normal form cancels exactly. Its first-order enclosure leaves a remainder of order Δh² times the motion's curvature, about 1e-4 at ask 11, which is nowhere near ε.
  - 120k of the failing reads are `Graph` separators, read off a root. That root is an iterated value, which E12's frontier gives no expression. The construction argument reaches it anyway: the root is the carrier's point at the vertex's end parameter, and the edge's end tolerance is tier 3's fact (`EdgeCurve::certify`).
  - The question is not supposed to decide tier 3's facts again. A by-value read decides the vertex's residual again, and at `Interval` it does so at the width of the motion.
- **The diagnosis did not move.** It was measured: a joint read whose correlation is lost. The width is 1.79–1.96 Δh, against my estimate of 2·|n_y|·Δh, and it does not depend on the turn.
- **I withdraw my option B ranking.** I rejected "the whole walk at `T`" on cost and called it unratified. That was wrong on both counts: it is PR 8421's decided state, and cost does not rank options.

## 2. Scope

- **Is order zero the whole unit?** For what was measured, yes: asks 11 and 17 and the reviewer's V-notch at t ∈ [0.5, 0.501] certify with nothing else stopping.
- **Wider V-notch ranges (±0.05, ±0.1)** still refuse at `Pairs` or `RunCuts(4096)`, and nobody has traced why. That should not widen this unit until it is traced.
- **My wider means** no longer needs to earn a place here. It is PR 8421's state, and a population that needs it, if one turns up, joins that row.
- **What the wide leaves could be, in the order I would test them:**
  - (a) The leaf contains a member where the corner is straight. At that point the corner's class flips between convex and reflex, so tier 3's facts are not definite over the leaf. Refusing there is correct, and the drive should split, not this question.
  - (b) A first-order rate, such as a departure sine or `parts`, whose operands are read on separate intervals while the turn varies widely. This is PR 8421's case: the lane at the pair.
  - (c) `RunCuts`, a separate budget whose cause I do not know.
- **How to measure it.** Run instrument4's sweep with `CAD_ORDER_ZERO` on, over ±0.05 and ±0.1, and log:
  - the stopping arm (`sign_on`, `departs`, `parts`, the run cuts);
  - the corner's turn sign over each leaf, which tells (a) apart;
  - a member check of the stopping read's operands against the joint read: a joint width far above the members' own means (b).

## 3. Soundness of the narrow means

**When the code may rely on it.** All three conditions must hold. `on.holds(at_v)` checks only that the vertex's key is listed, which is too weak:
1. **The separator's zero set passes through the vertex's stored point at every member, because of how it was built.** That means one of two things. Either its anchor `q` is that vertex's stored point, or the separator is built from carriers the vertex lies on, and the vertex's place on each carrier is a tier-3 residual fact. The second covers `planes_through`'s "q a point of the first" edge, which may be the edge's far end, and `graphs_of`' root at the end parameter.
   - Each constructor that lists a vertex states which case it is in, with its proof in its doc comment. This mirrors E12's registered-identity door (M10-9): discharge by provenance, from an allowlist of constructor sites, "as good as the proof in the registrant's doc comment".
   - Every `Banded` listing is excluded.
   - `one_shared_vertex` and `wedges_apart` qualify only if their `q` is the vertex's own point. That is not checked.
2. **The corner presented is that vertex.** The piece is `Zero::Point` at `at_v`. Its point, `p.corner(s,t)`, is the face's chart image of the vertex's chart position.
3. **The presented corner departs from the stored point by at most a tier-3 residual decided within ε at the lane scalar**, read from the verdict.
   - If tier 3 holds no such per-face fact for the presented corner, the unit has to add one at tier 3, decided at `T` through E12's door the way tier 3's reads already are. It must never be read again at `Interval`: Designer A's objection to their own option C is right that at `Interval` that difference is again as wide as the motion.
   - **Unchecked:** whether `p.corner`'s chart position comes from the pcurve end, which would be tier-3 certified, or from somewhere else.

**Rows that must refuse.** The lane's probe never reached the question, because the profiles refuse first. The rows should therefore be built at the `topo` level, either as a `Sym` body or as a `Boundary` fixture:
- **Two moving notches whose walls cross at some members.** The walls meet beside each moving corner only at the members past the crossing. The question must return `Crosses` or refuse, never `Embedded`.
- **A moving corner whose wall comes within the band of a non-adjacent face at some members.** It must refuse.
- **Mutation rows for the unit itself:**
  - a separator that lists the vertex's key but is anchored off the stored point by 10ε at some members (a fixture that bypasses tier 3). It must refuse, which pins condition 1.
  - a `Banded` plane. It must keep the read by value.
  - a presented corner displaced from the stored point by more than ε, with tier 3 bypassed. It must refuse, which pins condition 3.

**Does "zero by construction" certify something different from "read through E12's door"?** No: both certify every member of the family. They differ in what they rest on and in how far they reach:
- **Zero by construction** rests on the constructor's argument plus tier 3's fact. It holds at every scalar and reaches graph roots.
- **The E12 door** rests on exact algebra, and on the expression's enclosure where the algebra does not cancel. It needs the walk at the pair, and it leaves iterated roots and inexact cancellations refused.

Neither weakens the family's promise.

## 4. Ratified text

The passage I read, in `[topology.tiers]` under "A side, and the order it is read at":

> "Order zero is among the lower orders: a shared vertex or edge lies on each of its faces' surfaces only to within its residual ([tolerance.residuals]), so the proof reads it as on a separator through it where its offset is decided within ε. Today's means: the value of the separator's implicit at the point the corner is presented from, over its gradient's length, decided zero at the band."

The principle up to "decided within ε" stands. Only the today's-means sentence changes, in substance to:

> "Today's means: a separator built through the vertex holds its stored point at every member by its construction, and the corner's offset is the vertex's residual on its face, as tier 3 decided it; a separator that holds the vertex only to the band reads the value of its implicit at the corner, over its gradient's length, decided zero at the band."

- This is a change of means under the Ev ruling recorded in CLAUDE.md ("a detail in [ratified text] is the current means"), and it lands with the code.
- Designer B traces the passage to PR 9439 (Ev: "yes, good catch!"). I did not check that myself (shallow checkout), so the PR body should name it.
- The withdrawn line from my first report, "the means becomes read through E12's door", should not reach Ev.

## 5. Premises the measurement falsifies

- **Designer A, premise 1's table.** It fitted the width as motion × sin(turn) at threshold ε. The measured width is about 2× the motion and does not depend on the turn. A's mechanism stands; the fit does not, and it should not go into the PR as evidence.
- **Designer B, premise 1.** It says the threshold "tightening with the turn (a turning wall widens n)". It does not tighten: the width tracks Δh.
- **Designer B's option A** (rebuild the presentations near a shared part around its frame) is not needed by any leaf measured so far. A structural zero on the existing presentations cures them.
- **Designer A's E7 clarification** (a read left indeterminate by a parameter bisects the leaf) is not shown to be needed. Nothing else stopped. It may come back if trace (a) or (b) in §2 points there.
- **My own first report.** The claim that the departure's rates are decided once order zero clears held on the measured leaves. Whether it holds on the wide ones is open.

designer C
