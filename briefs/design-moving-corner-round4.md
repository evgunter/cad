# The moving corner, round 4: how far the agreed read reaches

You agreed in round 3 on the two-part read at order zero. For a line plane through edge E, read at a corner presented from E:
- the along-part n·(L_E(t_e) − L_E(t_mid)) is zero by construction (n ⊥ d) and is not read, keyed by derived provenance (the separator carries its edge; the corner carries its edge);
- the residual n·(P(L_e) − L_e) is decided at the band from check 5 when the corner is presented from the same edge on a plane, and by value elsewhere.

Two of you flagged the reach in round 3: whether the off-edge corner is covered, and whether check 5's argument holds beyond the listed edge's projection. It has now been measured. Same designer brief as before (`docs/prompts/designer.md`); your own earlier reports are in your context.

## The measurement

Branch `embed/moving-corner-scope-measure` @ `c0ecaaeb46`, `moving-corner-measure/README.md` (tables), `round-hole/` (logs; `instrument-s2.patch`). Gate `test` env, ε 1e-9, `Sym<Interval>`, budget 65,536 pairs. Three restricted switches, each zeroing the order-zero corner value only on its arm:
- **S1:** the line plane (`planes_through`'s `about`/`line_of`), only where the corner is presented off the edge the plane lists;
- **S2:** the line plane, whichever edge presented the corner (`two_edges`' e1 or the other);
- **S3:** the vertex-alone plane (`one_shared_vertex`: the plane through the shared vertex, q = the stored vertex; it lists no edge).

| ask | S1 | S2 | S3 | S2 ∪ S3 |
|---|---|---|---|---|
| round hole, ask 11 | refuses | Embedded | Embedded | Embedded |
| round hole, ask 17 | refuses | Embedded | Embedded | Embedded |
| notch Down [0.5, 0.501] | refuses | refuses | refuses | Embedded, 0.16 s |
| notch Corner | refuses (memory runaway, a separate row) | refuses | refuses | Embedded, 0.18 s |
| notch Right | refuses | refuses | refuses | Embedded, 0.17 s |
| slot, pose 0 [0.999, 1.001] | refuses | refuses | Embedded | Embedded |
| slot, pose 1 | refuses | refuses | Embedded | Embedded |

S1 alone certifies none of them. Counts of the failing `Zero::Point` reads per refusing ask, under S1:

| ask | line plane, corner off the listed edge | line plane, corner off the other edge | vertex-alone plane | graph (fails on held = false, the root is not the vertex) |
|---|---|---|---|---|
| round hole 11 | 25,883 | 94,737 | 286,872 | 120,620 |
| notch Down | 30,260 | 74,056 | 286,500 | 95,817 |
| slot pose 0 | 47,224 | 62,636 | 235,574 | 93,435 |

In every ask, 60–80% of the line-plane reads present the corner off the corner's OTHER edge. Every `Zero::Point` corner comes from `two_edges`' e1, and none through a curve's end.

The widths of the two parts, as enclosures (the maximum over the ask, divided by |∇ψ|; round hole ask 11, leaf motion 0.0234):

| arm | n·(L_e − q) | n·(corner − L_e) |
|---|---|---|
| line plane, corner off the listed edge | 3.3e-2 | 5.5e-2 |
| line plane, corner off the other edge | 5.1e-2 | 5.5e-2 |
| vertex-alone, q = the stored vertex | 3.3e-2 | 5.0e-2 |

Both parts are about two motions wide as enclosures, on every arm, so neither can be read by value at this scale. The lane's remark: on the listed edge the frame part is still 5.5e-2 wide, so a means that reads the corner through the line alone "needs the corner taken as L_e itself (or read jointly), not the frame's map of the chart corner".

One option is on the table, not as a candidate but because it was floated in round 3: re-presenting the corner from the listed edge E, so the off-edge case becomes the listed-edge case.

## The question

1. **The off-edge corner on a line plane (S2's reach).** Does the agreed read extend to a corner presented off the corner's other edge e ≠ E? If so, by what: re-presenting from E, or the other edge's end read with a residual for the shared vertex lying on both carriers (and which recorded residual or gate check bounds that, at the band or within ε)? Or is it not covered, and why?
2. **The vertex-alone plane (S3's reach).** It lists no edge, and q is the stored vertex. n·(corner − q) = n·(P(L_e(t_v)) − L_e(t_v)) + n·(L_e(t_v) − v). Is each part a residual that `[topology.tiers]`' order-zero sentence ("a shared vertex or edge lies on each of its faces' surfaces only to within its residual … decided within ε") covers? Which recorded bound decides each part, and is either part a quantity no check bounds?
3. **The frame part.** The lane reads n·(corner − L_e) as 5.5e-2 wide even on the listed edge. Under the agreed read it is conceded at the band, not read by value. Confirm that the concession rests on a fact in the reals (P(L_e) − L_e bounded by check 5's recorded residual and the frame's orthonormality slack), so the enclosure's width is irrelevant. Or say that it is not.
4. **Anything for Ev?** Does extending to S2 and S3 change the principle in the sentence or only its current means? If a part has no recorded bound, is that a decision for Ev?

Answer in 60 lines or fewer: the answer to each question, your confidence, and what moved you since round 3. As before, your report goes to the orchestrator only.
