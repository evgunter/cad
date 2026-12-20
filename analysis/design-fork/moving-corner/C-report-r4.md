# Moving corner, round 4: designer C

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
