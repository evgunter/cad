Designer B report: certify a rim edge as the wall's own row, and stop requiring the exact section to lie within ε of it.

## 1. Recommendation (likely)

**A certified edge lies within ε of both surfaces and is the only piece of their intersection in its tube. How far it stands from the exact intersection of the stored surfaces is conditioning (order ε/sin θ), stated and not enforced.** Limb 3's side arm is the only place at rest that enforces more. It should instead hold a carrier that *is* the wall's row by two readings:
- the row's distance from the partner is decided Zero;
- the wall's slope across the row is one-signed over the box.

It never divides the residual by the slope.

Why this is enough: at a fixed parameter along the row, φ (the partner's form on the wall) is monotone going in from the side. So any other zero in the box is joined to the row by a wall segment on which |φ| ≤ |φ(row)| ≤ ε. That zero and the row bound a strip lying within ε of the partner, so it is not a second piece. The quotient answered a question that is ill-posed at a node ("where does a perturbed zero sit along the wall?"). The slope's sign is well-posed everywhere outside the node's box. This is Ev's preference on PR 9892 and [simple.conditioned].

## 2. Corrections to the premise

1. **It is not only rounding, and not only 1e-12.** The arm needs (row offset)/(slope) ≤ ε, and D4 allows an offset up to ε. Measured at ε 1e-6 on the klein-slope cylinder fixture (2e-2), with the wall moved radially: +0.5ε certifies, −0.5ε **refuses** (`TubeNotOneArc, Count 0`). That is a fork on the sign of a sub-ε offset, which PR 9337 ruled out ("zero has no sign"). Klein at 1e-12 is the same fork, with rounding supplying the offset.
2. **C2 does not promise "within ε" of an edge in general.** A straight side carrier whose exact arc stands 900ε inside (slope 1e-3, offset 0.9ε) certifies today at 1e-6, 1e-9 and 1e-12, because the two-zeros arm accepts it. An interior carrier does too. The side arm refuses only when the exact arc also runs into the side.
3. **C5 already states the general rule**: an edge's carrier lies within `2ε / sin θ` of the section, "the same conditioning every certified `Intersection` edge already has; that is stated here and not enforced". So C2 and C5 disagree. The open D4 question is already filed: `work/ssiedge/d4-placement-carrier-to-locus-within-eps.md`. This fork is that question, and the answer should close it.
4. **"Turned" is a separate failure.** Klein's slope turned 0.7 about (1,2,3) refuses `TransversalityTube` at 1e-6 and 1e-9 unmodified, and at 1e-9 and 1e-12 with my change. It looks like the filed `limb-threes-chart-tube-refuses-a-turned-pair…` (inferred from the symptom).

## 3. Text to change (`crates/geom-brep/README.md`, C2)

**(a) Limb 3, the side arm.** Now: "…or a stretch of its boundary on a side of the wall's domain that the boundary pass reads within ε of the plane (the side's own section, where a side decided Zero is zero whatever its sign, C3), whose cover puts every solution in the box within ε of the side, or beside which the box reads clear of the plane on the refined hull (`stretch_clear`), holding no solution to stand apart from it."

New: "…or, where the carrier runs along a side of the wall's domain (its image within ε of the side over the box), the stretch of that side beside it, its distance from the partner decided Zero whatever its sign and the wall's slope across it one-signed over the box. Every other solution in the box is then joined to the side through points of the wall within ε of the partner, and is no second piece."

*Provenance:* PR 4012, agent-written; Ev on the final text: "sorry about the delay--this is good!". The clear clause was reworked under PR 9337.

**(b) The structural paragraph.** Now: "…by the wall's slope across the row, one-signed with a margin; and by no exact branch of the pair reading apart from the row (beside a row the clear test proves empty, none does). A pose where a branch lies within reach of such a row but does not read apart from it escalates typed, as an in-band coincidence with that row, never as a broken join."

New: "…and by the wall's slope across the row, one-signed with a margin up to an end that is a node, which the node's own reading holds. Whether an exact branch stands apart from the row is the search's question (C3), which escalates typed where it cannot tell, never as a broken join."

*Provenance:* PR 9337 Q2, agent-written; Ev: "yes i think so, assuming that's localized enough that we can do it in a way we're sure is right up to eps". It also sits badly with PR 5933 ("nice catch, sounds good!"), whose body gives near-rim exclusion to the face pair and not the edge.

**(c) Add to C2, principle first:** "A certified edge lies within ε of both surfaces and is the only piece of their intersection in its tube. Its distance from the exact intersection of the stored surfaces is the pair's conditioning, of order ε over the sine of their angle and unbounded at a node; it is stated and not enforced." C5's sentence then cites this. C5's wording came from PR 4404, agent-written, with no Ev comment, so it is not ratified.

**Do not change C3.** "Region only where the locus is within ε of the side" came out of Ev's own questions on PR 3862 ("why K eps instead of just eps?"). I prototyped widening it, and it broke two search rows, including a true diagonal section across a 5 cm wall. The search picks which curve to return; the certificate judges a curve it is given.

## 4. Klein's rim at ε 1e-12

- Offset ~5e-17 m; slope grows ~0.057 per metre along a 0.353 m edge. The exact arc is within ε of the row only past ~0.9 mm from the node, but the node's box is far smaller. Between them the quotient exceeds ε.
- **Today:** fixture refuses `TubeNotOneArc` after 20 rungs, 66 s (debug). Real union: `EdgeUndescribed 59v3`.
- **Proposed:** row Zero (5e-17 ≤ 1e-12), slope one-signed in every box past the node's, node's box read as now. Fixture certifies in 5 s.
- **The real klein union gets past 59v3.** It then stops at `ResultInvalid / NotFinished / VolumeUncomputable`, face 1v39, a trim image over the 1024-knot-span limit. **Wall 3 still does not build**, and `wall3_pinned` must move. At 1e-9 it stops at `InteriorLoopGuard`, as pinned. I did not look into why 1e-12 stops elsewhere.

## 5. What is still proved, and what is lost

**Still proved:** within ε of both surfaces (limbs 1, 2); no second piece in the tube; the piece spans the carrier; the node end. Still refused, by rows I ran: tangent between the ends, a node 1.1ε inside the edge, a fold joining two arcs, a row past ε.

**Lost:** the claim that the exact arc is within ε of a rim. I found no reader in topo: site pads come from cells the partner's form does not clear, so they already span the ε-overlap, and topo's one `Side`-region match (`offset_derive`) goes through C3. (Read by grep, not exhaustive.)

**Tests** (default ε, 85 related rows in geom-brep, not the full suite): 83 pass, 2 flip to certifying:
- `a_carrier_along_a_side_whose_locus_wanders_past_eps_refuses_at_rest`
- `a_side_whose_slope_across_it_dips_refuses_by_its_cover`

**Tell Ev this plainly:** PR 9337's body listed both (450ε, 500ε) as "rows that guard real errors". My case against: in both, the row is within ε of both surfaces, and correction 2 shows 900ε certifying today when the arc is straight.

**Simplification:** at rest, the cover, `stretch_clear` and `beyond_reach` are no longer needed (those rows ran without them). `side_cover` stays for C3.

**The "carrier is the row" condition is essential.** My first version lacked it, and two fold unit rows stopped refusing as they should.

## 6. Alternatives

- **Enforce ε placement on every arm.** Coherent, the other answer to the D4 question. Loses: refuses every shallow crossing whose residual is not far below ε, and no edge ending at a node could pass.
- **Widen the node's box to where the quotient is within ε.** At an offset of 0.5ε that is ~9 m on a 0.35 m edge. It also needs an estimate of rounding, and hides sites in a box assigned to no arc.
- **Waive the cover only beside a node.** A special case; leaves the sign fork and the C2/C5 conflict.
- **Intervals or more digits.** The stored surfaces really are apart; precision proves the refusal right.
- **A `Structural` selector arm with no limb 3.** Compatible, not a rival: it needs the same two readings and the node end. It is a naming and home question (`a-spline-walls-row-is-certified-as-an-edge-by-the-boundary-pass…`) that this makes easier.
- **Leave it.** Valid rims refuse by the sign of a sub-ε offset.

## 7. What would prove me wrong

- A reader that places something using "the section is within ε of this rim".
- A body built on such a row that is wrong by more than ε, e.g. a third face crossing between the row and an exact arc hundreds of ε inside. **I did not build one; build it before merging.**
- A pose with a one-signed slope over the box and a second zero not joined to the row through |φ| ≤ ε. The monotone argument says there is none.

## 8. Confidence

**Measured:** the fixtures above. With the change, the cylinder, sphere and cone rows (tangent at start, end or both, slope of order 0.2) certify at 1e-12, including the cone that the row skips today; the cylinder at slope 2e-2 certifies with offsets 0 and −0.5ε at 1e-6 and 1e-12. Unmodified, −0.5ε at 1e-12 had not finished in 100 s, so I have no verdict there.
**Read:** provenance (PR threads; the clone is shallow), C3, C5.
**Inferred:** no topology reader depends on the lost claim; the turned failure's cause.
**Sure:** the ill-posed quotient, the C2/C5 conflict, leaving C3 alone. **Likely:** the recommendation and the wording. **Unsure:** what else stops wall 3.

**Prototype limits:** it samples the image at nine points per box to decide "along the side"; the build needs a certified hull. It is switched by an environment variable, committed only in my container (`4af8a9c44`), and not pushed.

I'm available for further rounds.
