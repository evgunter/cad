## Round 1 reply

**What moved me.** One thing, on point 1, and it corrects a claim of mine. I wrote that at an enclosure scalar a clamped view encloses the exact curve, so the restriction is rigorous there. The tree says otherwise: `periodic_nurbs.rs`'s module docs state that a view leaving the base turn sits on knots `u_i + T` as rounded, that its `Interval` enclosures "can be disjoint" from the base opening's, and "Nothing rests on their agreeing … whoever certifies an edge certifies it on that edge's own view". So my "each net is a reading of one curve" was true only inside the base turn.

**Was my own argument answered?** On point 2, yes and in my favour: the other report's near-knot row (6 refusals in 36 on views cut 1–3 ulps under a knot) shows deriving afresh already depends on where the cut falls. I read that row's title in the tree but not its numbers.

### 1. A loop's rounding
- **Condition one (whole-turn shifts exact) is right as a final state.** The rule says "the same stored curve"; a loop whose second turn is a differently rounded net is not one curve. With knots on a grid where `u + T` is exact, the loop case becomes the open case.
- **Condition two (the certifier cuts the loop itself) is not needed for a read.** A contained read cuts nothing. It matters only where a piece is derived, which is the existing near-knot row's ground.
- **My "no charge at `f64`" stands for `f64` only.** The gap is about 1e-15 of the loop's size, and fitted loops are marched only at `f64` today.
- **Separable: yes.** It is a build row under this decision, not part of Ev's question. Until it lands, a loop's contained read should be offered at `f64` only, and the module doc sentence quoted above has to change with it (code docs, not ratified).

### 2. A read may pass where deriving the part would refuse
- **Acceptable, and the better of the two behaviours.** A fresh derivation is one attempt at a proof; its refusal says the attempt failed, not that the claim is false. No false claim is accepted either way.
- **The limb-3 lever** (I confirmed `analytic_rung3` passes `edge_extent_inf(…).length()`, the edge's own length): the theorem "one arc in the tube" has no extent in it; the extent only converts the margin to metres. I agree with the other report that the per-edge shallowness question is still asked, by the wedge check that runs at every door.
- **The asymmetry is real and O5 should say it:** an import holds no certificate, derives, and may refuse an edge its native original read. That is loud and carries its lever.

### 3. Limb 3 on a sub-span, exactly
"Every point of the two surfaces' section that lies in the certified chain's boxes over the span is a point of the component's one arc, and the carrier over the span lies in those boxes."

It is not "the sub-chain holds exactly one arc spanning the piece": the arc may leave the sub-chain and re-enter. The other report's "the component's tube contains the chord's" is compatible but should be worded this way.

### 4. The decision record
- **Rule:** a read replays the record of the certificate it reads. Both reports reach this.
- **Split edges at `f64` and `Interval`** (reasoned from the code, not run):
  - The parent's certificate is derived at each scalar over its own span, with equal records by today's parity.
  - Each child replays that record once, at both scalars, provided both decide containment the same way.
  - The shared end is the same stored value. The split end can disagree only when its enclosure reaches past the parent's far end, which is a split within rounding of the edge's end.
  - In that case `Interval` derives and `f64` reads, the verdict vectors differ, and the subdivision driver does not certify the leaf. That is a loud miss, never a silent disagreement.
- Confidence: likely. The build should pin it with a split near an edge's end.

### Also adopted from the other report
- The claim/support split in O5's wording: support matches bit for bit, the span is the claim and need only contain.
- The test pin re-proves a certificate on its own span, not on the question's.
- Cones: the march reads the double cone and the edge door one nappe; settle that before a cone chord reads its component's certificate.

### Position now
1. Exact whole-turn shift: in the final state, separate row. Certifier-side cut: not part of this.
2. Accepted as a property; stated in O5.
3. Worded as above.
4. Replay the certificate's record; parity fails safe.

### O5 text I would propose
> **O5 — A certificate is read only for what it proves.** It is a fact about exact data, its *support*, and where it speaks of a curve it speaks of a span of it. One that the kernel derived in this process is read wherever its support is bit for bit the same and the span asked about lies in its own: what holds at every point of a curve holds at every point of a piece of it. Everywhere else it is derived again, by the routine that first made it. A derivation is an attempt at the proof, so one made afresh on a piece may refuse where the whole was proved; a body that holds no certificate, an import among them, is judged by its own derivations.

The rest of O5 (nothing read from outside the process, the `ApproxLaneUnsupported` refusal) stands unchanged.

### The one question for Ev
"May a certificate proved over a span of a stored curve be read for any span inside it, given that deriving the piece afresh can refuse where the whole was proved, so that an imported copy of a body may be refused where the native one was accepted?"
- Yes → this state.
- No → pieces keep deriving, or certificates become per-knot-span tables so that reading and deriving always agree.
