# The moving corner, round 5: the means at the reach

Round 4 agreed on most of it:
- S2 and S3 are covered;
- the frame part's concession is a fact in the reals, so its enclosure's width is irrelevant;
- the principle in `[topology.tiers]` is unchanged.

The three reports split on the means, below verbatim.
- **A and C** spell the corner from the separator's anchor: E's end under a line plane (re-present from the listed edge), and the stored vertex under a vertex-alone plane (check 3's point incidence). That gives one residual and one check per read. Both hold that a sum of two band-level facts would change what the clause concedes, so it would be Ev's call.
- **B** composes the recorded residuals on every arm, with no re-presentation. B holds that re-presenting moves the face's sector, which must then be re-proved, and that "not summed" does not forbid composing residuals that all lie inside the shared part's own error.

Read the other two reports, then answer in 40 lines or fewer:
1. What moved you, and is your earlier argument answered? Say which of the others' points you accept and which you reject, and why.
2. **The sector.** Does re-presenting the corner from E, or presenting it at the stored vertex under a vertex-alone plane, move what the piece claims to hold (its sector or region), so its validity has to be re-proved? Or is the hold argument symmetric in which spelling is the origin, as A and C believe without having traced it? Trace `two_edges` and the frame's hold claim if you can, and say what you find.
3. **"Not summed".** Read the clause's text (`docs/DESIGN.md`, `[topology.tiers]`, the order-zero sentence and what follows it). Does conceding a sum of two recorded residuals, each decided at the band, change what the clause decides? Answer from the text and its provenance (`git log -S`), not from what you would like it to mean.
4. Your recommendation now, its confidence, and whether anything in it is Ev's to decide.

---

## A's round-4 report


**One rule answers 1 and 2: a corner is read from the spelling its separator is built through.** A face's corner at a vertex has three spellings that tier 3 ties together: the end of either of its two edge carriers, and the stored vertex. Today `two_edges` takes the first edge's, whatever separator reads it. Under a plane through edge E the corner is E's end; under a vertex-alone plane it is the stored vertex. Each read then has one residual and one recorded fact, and no sum arises.

## 1. The off-edge corner on a line plane (S2)

**Covered, by re-presenting from E.** (`likely`)
- E is always one of the corner's two edges on that face: the plane lists an edge of the pair, the corner is at an end of it, and the loop passes the vertex once. So the choice is always available.
- The read is then the agreed one: along-part zero by construction, residual from check 5 on E.
- I would not take the other route (the other edge's end, plus both ends' residuals at the vertex). It is three facts where one is to be had, and it needs a sum.
- *What re-presenting costs, to check before building:* the frame's second axis runs from E's end toward the other edge's far end, so the other edge's line misses the origin by its end residual. Today's frame has the same miss with the edges swapped. If the presentation's containment claim already concedes that (the module docs' ε concessions), nothing is added. I did not verify that it does.

## 2. The vertex-alone plane (S3)

**As presented today, it is two parts, both bounded, neither unrecorded:**
- `n·(P(L_e(t_v)) − L_e(t_v))`: the edge on the face. Check 5, at `T`, at the band.
- `n·(L_e(t_v) − v)`: the carrier's end at the vertex. The edge certificate's `carrier_endpoint_start`/`_end`, at `T`, at the band, with `max_residual` kept.

**The sentence covers the kind, not the count.** Both are "lies on … only to within its residual". But two band-zero facts side by side bound the offset by 2ε, and the sentence holds the concession "within ε on its own … not summed".

**So present the corner from the stored vertex under this plane.** (`likely`)
- The offset is then `n·(P(v) − v)`: the vertex on its face's surface. That is the sentence's own words, and one fact: check 3's point incidence (C's citation, `validate.rs` about 8970; I have not read it).
- This fits how the piece is used: a piece tagged with its vertex is read under planes through that vertex alone (`parted_at_its_vertex`).
- *Fallback, if the apex cannot move:* sum the two kept margins and decide the sum zero at the band. It keeps the level, but check 5 must then keep its margin, not only its pass.

## 3. The frame part

**Confirmed: it rests on a fact in the reals, and the enclosure's width is irrelevant.** (`sure` for the argument, `likely` for its two conditions)
- At each member the corner is exactly the plane's map of that member's carrier end. With an orthonormal frame, its distance from the carrier end is the carrier end's distance off the plane. Check 5 decided that zero at the band at `T`, so at every member of the leaf.
- The 5.5e-2 is two enclosures of one moving point subtracted. It measures the motion, not the residual. Nothing in the agreed read reads it.
- The lane's remark ("needs the corner taken as L_e itself") does not follow. The corner need not be re-spelled; its offset from L_e is conceded, not computed.
- Two conditions the unit must pin:
  - check 5 read the same carrier, the same end parameter and the same plane the presentation uses (the lifted values must be enclosures of the `T` values check 5 read);
  - the frame's orthonormality is by type or its slack is added. B named "frame rounding"; it belongs in the bound.

## 4. Anything for Ev?

**No, provided each read rests on one recorded fact, or on a decided sum.** (`likely`)
- Extending to S2 and S3 this way changes only the means. The principle's words and its level are untouched, and under S3 the means comes closer to the sentence than today's does.
- **It becomes Ev's only if the unit concedes two band-zero facts side by side.** That moves the level from ε to 2ε against "not summed", which is a change in what the clause decides.
- No part lacks a recorded bound for plane faces and line edges. Curved faces have no check 5, stay read by value, and are not in the measured asks.
- The "Today's means" sentence I gave in round 3 needs one more clause for the vertex-alone plane: "…and under a plane through the vertex alone, by tier 3's reading of the vertex on the face."

## Confidence, and what moved

- The rule (spell the corner from the separator's anchor): `likely`.
- That S2 ∪ S3 under it cures all seven asks: `likely`. The switches zero exactly the reads the rule replaces with a passed fact.
- No decision for Ev: `likely`.
- **Moved since round 3:** the measurement confirms the gap I flagged (S1 certifies nothing; the slot needs S3 alone). I had the decided sum as the unit for the chain case. I now put re-spelling first and the sum as its fallback, because re-spelling leaves one fact per read and matches the sentence word for word.
- **Did not move:** nothing is assumed zero but the along-part; every conceded part names the tier 3 fact that decided it.

Not checked: check 3's text; that the presentation already concedes the second edge's end residual; whether a `Zero::Point` piece under a line plane and under a vertex-alone plane can be one stored piece with two corner spellings, or must be presented twice.

designer A

---

## B's round-4 report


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

---

## C's round-4 report


**The one principle under all four answers.** At a corner, four objects agree only within residuals: the stored vertex `v`, each edge's carrier, and each face's surface. Two things are spelled from them: the piece's corner (its frame origin) and the separator's anchor. Every residual that lies between those two spellings ends up in the order-zero offset. The ratified sentence concedes one offset, decided within ε ("held within ε on its own … not summed"). So the read should never compose residuals. **The means: present the corner from the same object the separator is anchored on.** Each arm's offset is then one residual, decided by one gate check at the band.

**Q1. An off-edge corner on a line plane (S2's reach).**
- **Covered, by re-presenting the corner from the listed edge `E`.** Take `two_edges`' frame origin from `E`'s `segment` end whenever the separator lists `E`. The off-edge case then becomes the listed-edge case: the along-part is zero by construction, and the residual `n̂·(P(L_E(t_v)) − L_E(t_v))` is check 5 on `E`.
- **The other route is not covered.** Reading the other edge's end with residuals composes three terms:
  - check 5 on `e`;
  - `e`'s carrier-endpoint residual;
  - `E`'s carrier-endpoint residual (edge certificate, `geom-brep/src/certify.rs` `run_checks`, "carrier_endpoint_start/end").
  
  Each is at the band, so their sum is not decided within ε. Deciding the sum within ε would need the certificates' kept `max_residual` read through E12's door and carried into the question's facts. That is more machinery, and it is the summing the sentence refuses.
- **Soundness of re-presenting.** The frame's hold argument is symmetric in which edge's end is the origin: today, with `e1`'s end as origin, the other edge's carrier already passes that origin only to within the end residuals. So choosing `E` concedes nothing new. I have not traced `two_edges`' and `leaves_line`'s band slack to confirm this.
- Confidence: re-presenting covers S2, likely. The hold argument is symmetric, unsure until traced.

**Q2. The vertex-alone plane (S3's reach).**
- **Today's offset** is `n̂·(P(L_e(t_v)) − L_e(t_v)) + n̂·(L_e(t_v) − v)`. The first part is bounded by check 5 on `e` (`validate.rs`:9124); the second by `e`'s carrier-endpoint residual. Both parts have a check. Neither has a value nothing bounds. But each is decided only at the band, and their sum is not decided within ε, so the sentence as written does not cover the composition.
- **Means: present each face's corner from the stored vertex's own chart image**, `P_F(v)`: the face frame's chart of `v`, mapped back.
  - With `q = v`, face F's offset is `n̂·(P_F(v) − v)`. That is at most `dist(v, plane_F)`, which check 3's planar point incidence (`validate.rs`:8970, at `T`, the same band) decides.
  - One residual per face, each held on its own, never summed across the two faces. That is the sentence exactly.
- The graph arm (120k reads fail at `held = false`) stays by value. S2 ∪ S3 cure every ask without it.
- Confidence: likely.

**Q3. The frame part's width.** Confirmed: the concession rests on a fact in the reals, so the enclosure's 5.5e-2 width is irrelevant. Nothing reads that enclosure. At every member:
- `|n̂·(P(L_E(t)) − L_E(t))| ≤ |P(L_E(t)) − L_E(t)| = dist(L_E(t), plane)`.
  - This needs `n̂ = n/|∇ψ|`, unit per member, and the plane frame's `u_ref` and `v_ref` orthonormal per member (unit and orthogonal by the `Frame` type, to rounding).
  - It needs `t_v ∈ [t0, t1]`, the span check 5 read.
- `dist(L_E(t), plane)` is decided zero at the band by check 5's pass.
- **The frame's orthonormality slack** (the rounding of the stored unit axes) must be stated in the constructor's proof. It is about 1e-16, far below the band.
- Q2's `P_F(v)` route has the same structure, with check 3 in place of check 5.
- Confidence: sure for the inequality; likely for the slack's statement.

**Q4. Anything for Ev?**
- **No, as long as every arm concedes one residual decided by one check.** The principle ("lies on each of its faces' surfaces only to within its residual … where its offset is decided within ε … not summed") is unchanged. Re-presenting from the anchor's object, plus reading that object's one residual from the verdict, is a change of means, and it lands with the code (PR 9181).
- **Yes, if any arm is extended by summing residuals** (S2 by the other edge's end, or S3 from `e`'s end). Conceding a sum changes what the principle concedes, so that would be Ev's decision. My means avoids it.
- **Material now, though still not this fork's:** the gate checks and today's means both decide "zero at the band", while the principle says "within ε" (B's flag).
  - If "zero at the band" means at most ε, nothing is at stake.
  - If it means below Kε, today's means already concedes Kε where the text says ε. Then this is Ev's question, for all three arms alike. Today's read has the same gap.
  - It should be filed as an issue and put to Ev on its own, not folded into this unit.

**What moved since round 3:**
- My round-3 option (a) ("re-present from the listed edge") was the right shape but too narrow. The measurement shows the vertex-alone arm carries most of the failing reads, and S1 alone cures nothing.
- The general rule is to match the corner's spelling to the anchor's: `E`'s end for a line plane, `P_F(v)` for the vertex plane.
- I now treat a composed residual as a change of principle, not of means. That is why the sum route goes to Ev, or is not built.
- **Did not move:** the along-part is zero by construction; residuals are read from the verdict and never by value at this scale.

**Measurement before building.** Re-run S2 ∪ S3 with the real reads in place of the switches:
- `two_edges` origin from the listed edge;
- vertex-plane corners at `P_F(v)`;
- the residual taken from check 5 or check 3.

Then run the must-refuse rows, including a vertex off one face's plane by 2ε at some member with tier 3 bypassed. Expect Embedded on all seven asks and a refusal on that row.

designer C
