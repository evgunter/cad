## For Ev

**Recommendation: certifying the lens needs one added sentence in DESIGN's `[topology.tiers]`, and is yours to approve. Build the pencil-product reading. Keep the second-derivative rule as the arm to add if a node whose intersection doesn't split into two conics ever turns up.** Confidence: *likely* on both. My position from the last round is unchanged; below is why the other designer's counter-arguments don't move it.

**Terms.**
- **Lens:** two faces of one solid between the same two shared arcs, tangent at the node `V` (a rod minus an equal bore with meeting axes).
- **Band:** the coincidence tolerance, K·ε.
- **`κ`:** the rate at which the two faces' curvatures differ at `V`.
- **Sagitta:** the second-order gap, `κ·r²/2`, at distance `r` from `V`.
- **Pencil product:** for equal cylinders with meeting axes, `F₂ − λF₁ = μ·P₊·P₋ + R`. `F₁`, `F₂` are the two surfaces' implicit functions, `P₊`, `P₋` the two ellipses' planes, and `R` a residual decided within the band. On face 1 this makes `F₂` equal to the product, and each factor's sign is a first-order reading the module already makes.
- **Second-derivative rule:** the partner surface's function, zero on both arcs and with a strictly signed second derivative across them, has one sign between them.

### 1. Ratified text: the clause needs a sentence (*likely*)

What the clause asks of two faces that meet is stated as facts: each part of either face's boundary that does not meet what they share is more than the band from the other face, and neither face lies wholly within the band of the other. The lens satisfies both. Every point of the conceded ball lies within the band of the other face, as the other designer says, and I agree.

But the clause then says **how** those facts are read: "through the angle between the two faces (across an edge, the wedge …)". It requires "run times the angle's sine … passes by more than the band", and it names the lever itself: "how far the narrower face runs out from what they share".

The other designer's `[tolerance.epsilon]` argument does not close this gap:
- The 1/κ_rel lever is a lever for an angle. It turns an angle θ into a displacement θ/κ_rel, and that is how a tangency predicate is decided. A zero angle stays zero under any lever. At `V` the wedge between the lens faces is zero, so the clause's own product, run × sine, is zero there.
- A sagitta, `κ·run²/2`, is a different quantity: second order, not an angle times a lever. Reading the lens by it is a new reading the clause does not name.

There is also a consistency point. DESIGN already makes a wedge-0 *edge* legal at tier 3 when its jets separate (the D1 table, `End`). The gate still refuses such an edge, as `SecondOrder`, under this same clause. Certifying a tangent *vertex* by sagitta without touching the clause would pass a vertex cusp while an edge cusp refuses under the same text. One sentence settles both:

> At a tangency (a wedge-0 edge, or a vertex where two faces are tangent), the parting is the sagitta `κ_rel·run²/2`, and the ball of radius about `√(band/κ_rel)` about the tangency is within the band of both faces.

**If you read the clause the way the other designer does, the gate passes these bodies without that sentence.** That is a defensible reading, but you should choose it, not have it inferred. It changes what the gate passes, and the cost of asking is this one sentence.

Provenance: the clause is in DESIGN.md, so it is ratified text. Its author is not traceable here: the checkout is shallow, and `git log -S` stops at the merge of PR 7928.

### 2. Mechanism: the pencil (*likely*; the choice is close)

**The residual-exactness objection doesn't bite.**
- In a turned pose, the stored axes miss meeting by rounding, so `|R|` is about `u·scale²` (u ≈ 1e-16). Where the product is smaller than `R`, the reading concedes a ball of radius about `√(|R|/μ)`, roughly 1e-8 at unit scale.
- The arm decides `|R|` within the band, and its concession is the band's own ball, about `√(band/κ)`, roughly 3e-5 at band = 1e-9. Rounding sits seven orders of magnitude inside that. The other designer's round-0 "1e-8, wider than the band" compared a radius with the band, not with the band's ball.
- The second-derivative rule meets the same data: it reads the partner function's zeros on the arcs by value, at the same rounding, and concedes the same ball.
- Where `R` does not decide within the band, the data say the node has truly opened, and the pencil refuses. That is the right answer.

**"It reads a nonzero second derivative at `V` itself."** The pencil reads two nonzero first derivatives at `V`: each plane is transverse to the face there. Neither route degenerates at the node.

**Reach.** Only the second-derivative rule reaches a rod tangent inside a bore on offset axes, or a plane tangent to a torus at a saddle. There is no witness of either; those refuse with the typed `SecondOrder` reason.

**Cost.**
- **Pencil:** one separator kind and one decision on the residual. The planes (`planes_through`) and the one-arc presentations (`leaves_curve`) already exist, apart from letting `corner_of` present a corner where both arcs are shared.
- **Second-derivative rule:** a new `Zero` variant, and a new presentation of the face as exactly the region between two graphs. That presentation is the kind of code in this module where the mutants have caught wrong certificates (PR 8052's M1 and M2).

**Build the pencil.** If a non-split witness appears, add the second-derivative rule then. Adding it later costs nothing over building it now, and both leave the same typed refusal for anything they don't read.

**What remains a real trade-off.** The second-derivative rule is the general form; the pencil is the special case that covers every witness. If you value generality over fewer new arguments, choose the rule: it is sound, and the numeric check (for equal cylinders at 90° and 50°, and a cone–cylinder pair) supports it.

### Your two decisions

1. Add the sagitta sentence to `[topology.tiers]`, or say the clause already reads that way. If you decline both, every lens refuses with the `SecondOrder` reason.
2. Pencil now, or the general rule.

---

## For the orchestrator

- **What moved me:** nothing changed my positions.
  - On the clause, the other designer's point that every point of the ball is within the band of the other face is right, and it is why I lean toward accepting the concession. It doesn't answer the clause's stated reading (zero angle × any lever = 0).
  - On the residual, the arithmetic above: both routes concede the same √(band/κ) ball.
- **Reconciling:** the designers now split only on these two points. Both points are Ev's to decide: the clause's reading directly, and the mechanism as a trade between generality and new argument. The `[ev]` PR could put the one sentence in `[topology.tiers]` as the question, with both mechanisms in its body.
- **Still unconfirmed:** whether tier 3 skips a node arc's endpoint (`interior_stations`), which would class the arc `Crease` though its wedge falls to 0 at `V`.
- **Implementer notes stand from round 1:**
  - `corner_of`'s both-shared case has to admit the one-arc presentation.
  - The past-curve read needs its own soundness note rather than `past_read`'s guard.
  - `R` must be enclosed over the face's image in the cell.
  - The cone needs quadratic forms for the pencil.
- **Nothing built or pushed.** The numeric check is at `/tmp/claude-0/-home-user-cad/ed80f286-b801-5297-b4d1-c2187cdf9038/scratchpad/lens.py`.