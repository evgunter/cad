# Designer C, round two

**I withdraw my rule. Build A's and B's: a carrier that *is* the wall's row is held by the row's distance decided Zero and a one-signed slope across it, and nothing divides by that slope.** I would keep A's closed cover and B's decision to leave C3 alone. Confidence: likely.

I built their rule beside mine (`PROTO_M=A` or `B`; mine is `PROTO_N`) and ran both. It is pushed to `analysis/design-fork/node-form-C`, `a17ac7b4cf`.

## 1. What moved me

1. **My rejection does not reach their rule.** I rejected "any cover that stays in its box" because PR 4012's fold certified. That fold's carrier is not on the row: A puts it 1.9 mm away. With the carrier tied to the row, the fold tests refuse again (run).
2. **The sign pairs with no node.** My rule leaves them unfixed (§3).
3. **My rule refuses a row that certifies today.** The row is 0.9 ε off with small dips beside a node. The cause is mine: I dropped the clear test and kept the ε comparison. Theirs certifies it.
4. **Theirs reaches further.** At 1e-12 it certifies the cone at slope 2e-2, unmoved and shifted, which mine refuses.

My constant ρ was there to stop a varying displacement from joining two arcs. If the edge is the row there is nothing to join: the row is one connected curve, and every other solution in the box is tied to it through wall within ε of the partner.

## 2. The strongest attack on their rule

**Does any fold pass? Yes, if the row itself is the edge.** At ε 1e-9:

| pose, carrier on the row | exact section | today | mine | A | B |
|---|---|---|---|---|---|
| slope 800 ε, two dips of 0.45 ε | two arcs, 0.56 mm deep | refuses | refuses | **certifies** | **certifies** |
| slope 20 ε, two dips of 0.45 ε | two arcs, 22.5 mm deep | refuses | refuses | **certifies** | **certifies** |
| slope 20 ε, two lifts of 0.45 ε | only the two ends and the middle | refuses | refuses | **certifies** | **certifies** |
| slope 15 ε, offset 0 to −0.9 ε | one diagonal, ending 60 mm in | **certifies** | certifies | certifies | certifies |

**I don't think this defeats the rule:**
- In every row of the table the wall between the edge and the exact section is within ε of the partner. D4 calls that strip coincident.
- The last row shows today's certificate already accepts an edge 60 mm from the exact section. The ε comparison never gave the guarantee it appears to.
- Limb 3's margin limits the depth: sine × extent must pass Kε, so the strip is under about extent/K (derived).

**What it does cost, and Ev should be told:** build and rest can name different curves for one pose. By B's measurements the search returns a diagonal like the last row's as a true section, while rest would also accept the row. Each is within ε of both surfaces. PR 9337 told Ev the two "read the same certificate, so they cannot disagree". That sentence would no longer hold for a side.

**A against B.** Over my 36 poses, A's closed cover and B's version without it gave the same verdicts. I would keep it: without it the exact arc may leave the box, and a tube is banked as accounted for.

## 3. The sign fork with no node

It is a reason for their rule, not a second change. Plane partner, ε 1e-9, slopes 0.1 and 1e-3, offsets ±0.14 ε and ±0.45 ε: today and mine certify every + and refuse every −; A and B certify all eight. One rule covers the node, the offset rims and these, which is `[simple.uniform]`. Mine would need a companion for each.

## 4. The three poses from my section 7

1. **Two exact arcs in one chain beside a node.** Partly built: φ = κxy + ρ with dips. With ρ = ±0.9 ε and dips 0.5 ε deep, on one side of the node: A and B certify both; mine certifies −0.9 and refuses +0.9. With ρ = 0, or on the other side, all four rules refuse, on an undecided reading I did not trace. So I have no clean case of a wrong join.
2. **A `topo` reader that places a vertex by the stored section.** Not built; B's attempt shows a third face across such a rim is unsupported. By grep, `topo` never names `side_stretch` or `SideCover`, and its one match on a `Side` region (`offset_derive`) comes through C3.
3. **Two edges sharing a node, ρ = ±0.9 ε.** Built as the two rows either side of the node. Both certify under all four rules. Both end at the same stored point, and I found no disagreement.

**On A's worry about `InteriorLoopGuard`:** my rule *keeps* the ε comparison, and klein wall 3 under it also passes that guard at 1e-12 and stops at the same `VolumeUncomputable`. At 1e-9 it stops at the guard, as today. So dropping the comparison is not what lets 1e-12 through. Why the two tolerances differ is still unexplained and worth a trace.

## 5. Judgement

| | lane's reading | mine | A/B |
|---|---|---|---|
| klein-slope cylinder, unmoved, 1e-12 | certifies | certifies | certifies |
| offset rims, both signs, 1e-12 | − expected to refuse | certify | certify |
| sign pairs, no node | expected to fork | fork | certify |
| cone 2e-2 at 1e-12 | refuses | refuses | certifies |
| sphere 2e-2 at 1e-12 | one of two | certifies | certifies |
| cone and sphere 2e-2 at 1e-9 | not known to me | sphere refuses, cone not run | refuse |
| turned poses | not known to me | refuse | refuse |
| code at rest | adds a form | adds a form | removes the ε comparison, clear test, `beyond_reach` |

"Expected" is my inference from your description; I have not run the lane's code.

**What the lane's reading alone leaves unsolved:** every pose where the stored row really is off the partner, because the true quotient then passes ε. That covers offset rims on the inner side, the pairs with no node, and the cones. It changes no ratified text, so it could land now to unblock klein. It has no job at rest once the rule below lands, so I would not keep both.

**Still refused under every rule I ran:** turned poses, and cone and sphere at 2e-2 at 1e-9, all on the transversality enclosure. That is separate work.

**Tests under A's rule:** `rim_rows` passes at 1e-6, 1e-9 and 1e-12, and 401 `ssi` and `spline_implicit` unit tests pass at 1e-9. In `ssi_limb3_one_arc`, two tests flip at 1e-9 and 1e-12: `…locus_wanders_past_eps…` and `…slope_across_it_dips…`. PR 9337's body listed both as guarding "real errors", so Ev should be told by name. A also reports `…cover_reaches_past_eps…`; it did not flip for me, probably because my switch sits above the function it calls.

**Exact text, `crates/geom-brep/README.md`, C2.**

(a) Limb 3. Replace from "or a stretch of its boundary on a side of the wall's domain" to "holding no solution to stand apart from it" with:

> or, where the carrier is a side of the wall's domain (its image within ε of that side over the box), the stretch of that side beside it: its distance from the partner decided Zero, whatever its sign (C3), the wall's slope across it one-signed over the box, and every solution in the box held short of the box's far face, or of the wall's opposite side. Each such solution is joined to the side through points of the wall no farther from the partner than the side is, so it is the side's own coincidence and no second piece. How far along the wall it stands is not asked

(b) The structural paragraph. Replace from "by the wall's slope across the row, one-signed with a margin; and by no exact branch" to "never as a broken join" with:

> and by the wall's slope across the row, one-signed with a margin up to an end that is a node, which the node's own reading holds. Whether the search returns another curve of the pair beside the row is C3's question

(c) Add, principle first:

> A certified edge lies within ε of both surfaces and stands for the one piece of their intersection in its tube. Its distance from the exact intersection of the stored surfaces is the pair's conditioning, of order ε over the sine of their angle and unbounded at a node: it is stated and not enforced.

C5 already says this of fitted walls ("within `2ε / sin θ` … stated here and not enforced") and should cite (c). It also answers `work/ssiedge/d4-placement-carrier-to-locus-within-eps.md`. All three edits need Ev.

**For the build:** decide "the carrier is the side" on a certified hull of its image. My prototype samples nine points a box, which proves nothing between them.

## Confidence

- **Sure:** my rule should not be built; the sign fork needs no node.
- **Likely:** A's and B's rule; leaving C3 alone (on B's measurements, not mine).
- **Unsure:** that no `topo` reader depends on the lost claim. I did not run the `topo` suites or klein under their rule; A and B ran klein.
