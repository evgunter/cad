# Moving corner, round 4: designer B

**One means covers S1, S2 and S3.** In each of them, the order-zero offset is bounded per member by stored-data residuals that tier 3 has already decided. The question composes those recorded bounds and decides the sum at the read's level. It never reads the lowered difference.

Notation: v is the shared vertex, E the edge the separator lists, and e the edge the corner is presented from. P is the cap chart's map, `segment`'s `chart` followed by `surface.eval`. r_E and r_e are the carriers' end residuals at v.

**1. Off-edge corner on a line plane (S2): covered by composing residuals, not by re-presenting.**
- Per member, with the along-part on E zero by construction:
  - n·(c − q) = n·(P(L_e) − L_e) + n·(L_e(t_v) − L_E(t_v));
  - the second term is at most r_e + r_E, since both carriers end at the stored v.
- The bounds come from:
  - the first term: check 5 on e against the cap's plane;
  - r_e and r_E: D4 ¶2's edge certificate (`carrier_endpoint_*` margins at T; per A, `certify.rs` keeps them).
- Decision: the sum of the recorded *values* (each enclosure's upper end, not the tolerance) at the band.
- Why not re-present from E:
  - it moves the face's sector, so its validity has to be re-proved;
  - S3 lists no edge, so it can't be re-presented at all.
- Composition is one rule for every arm, and it is a change to a read, not to a presentation. Round 3's first choice is withdrawn.
- **Unit addition:** the verdict keeps check 5's enclosure upper end per (edge, plane) and the certificate's end residuals per (edge, end), readable from `Facts`.
  - If check 5 keeps only its pass ("≤ band"), S1 still decides: its frame part sits at the band and its along-part is zero.
  - S2 and S3 do not: band plus anything is over the band. Recording the values is no new decision; check 5 already computes them at T.
- *Likely.*

**2. Vertex-alone plane (S3): both parts are residuals the sentence covers, and both are bounded.**
- Per member, n·(c − v) = n·(P(L_e(t_v)) − L_e(t_v)) + n·(L_e(t_v) − v). The first part is bounded by check 5 on e and the cap's plane; the second by e's end residual at v (D4 ¶2).
- The sentence concedes exactly these: "a shared vertex or edge lies on each of its faces' surfaces only to within its residual". The offset of the corner as presented is how far the stored data leaves v off its own face. No part is unbounded.
- One premise sits outside the offset: the plane through v parts the pieces only if v lies on both faces' surfaces (PR 9439's concern). Check 3's point incidence (`validate.rs` :8970, per C) holds that. It is already true today and does not enter the sum.
- *Likely.*

**3. The frame part: the concession is a fact in the reals, so the enclosure width does not matter.** It rests on three things, each true at each member:
- (a) P(x) − x is −((x − O)·N)N plus a slack. The slack is the departure of the stored axes from orthonormal, about 1e-16·|x − O|, and is carried in the bound, not assumed away.
- (b) |(L_e(t) − O)·N| ≤ check 5's bound for every t in e's span, and the vertex parameter is in that span.
- (c) |n·w| ≤ |n||w|, over |∇ψ| = |n|.

The lane's 5.5e-2 is the lowering subtracting two moving enclosures. The read never forms that difference, so the width is irrelevant.

Two premises to verify:
- that the chart's u_ref and v_ref are the very axes `surface.eval` uses for the cap (*likely*; not traced to the frame);
- that the corner is `segment`'s carrier-end image, which the measurement confirms for every `Zero::Point`.

The lane's "take the corner as L_e itself" is not needed: (a) to (c) bound the gap instead of removing it. *Sure* on the argument, *likely* on the axis premise.

**4. Ev: the principle is unchanged; one question sharpens.**
- Extending to S2 and S3 is means only. Every composed part is the stored data's residual. The clause's "not summed" separates the lower-order *crossing* from the shared part's own error, and every term here is inside the latter, one offset bounded by a triangle inequality. The "Today's means" rewording lands with the code.
- My one-sentence wording from round 3 changes only in its tail: "…decided zero at the band, as the sum of tier 3's recorded residuals of the carriers the corner is spelled from (their ends at the vertex, and their containment on the face's plane); and as the value's enclosure elsewhere."
- **For Ev, separately:** the clause's principle says "decided within ε", while its means and check 5 decide at the band (K·ε). A sum of residuals makes that level matter more. It predates this fork; it belongs in its own `[ev]` PR or row, not this unit.
- A part with no recorded bound is not an Ev decision. For example, a corner on a curved face, where check 5 has no analogue (`validate.rs` :7134, deferred). That read falls back to by-value and refuses as today. Building the containment check for curved faces is ordinary tier-3 work.

**What moved since round 3:**
- From "re-present from E first" to "compose recorded residuals on every arm". The measurement shows the off-edge and vertex-alone arms carry most reads, and the slot needs S3, which can't be re-presented.
- I now take designer A's round-2 composition as the means. I read "not summed" differently from A: here it does not forbid the composition.
- **New requirement:** tier 3 records bound values, not just passes.
- **Unchanged:** the final state, the along-part zero by construction, and no assumed zeros.

**Confidence:** the means *likely*; Q3's argument *sure*; nothing here needing Ev beyond the separate ε-versus-band question *likely*.

— designer B
