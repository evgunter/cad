# Designer B, round two

**Build the row rule: mine, plus A's condition that the cover closes inside the box. Drop the quotient, C's subtraction and the lane's f64 reading. Confidence: likely.** I read A and C in full. All runs are on my local prototype; nothing is pushed.

## 1. What I hold, and what moved me
- **A and I had the same rule**, except that A also asks that no solution reach the box's far face. I now adopt that. My version let a joined branch leave the tube, which weakens "the only piece in its tube". It cost nothing on any pose I ran.
- **I differ from A on C3: leave it alone.** I prototyped a wider C3 in round one and it turned three existing rows red (two corner rows, and the shallow rim's near-side escalation).
- **C's report settles A's worry about klein.** A feared that passing `InteriorLoopGuard` at 1e-12 meant the guard had relied on the old claim. C keeps the claim and stops at the same `VolumeUncomputable`. So dropping the claim is not what got klein past the guard. Why it passes at 1e-12 and not at 1e-9 is still unexplained.

## 2. Strongest attack on C: ρ is one constant, but offsets within ε are not
C is sound as far as I can find. It refuses ordinary valid poses. Once φ varies along the row, `φ − ρ` over the slope is the old quotient again.

Cylinder rim, ε = 1e-9, slope 2e-2. Every row is within ε of the cylinder. My emulation of C samples sup|φ − ρ|, so it is not C's code.

| pose | C | row rule |
|---|---|---|
| wall radius off by ±0.5 ε or +0.99 ε | certifies | certifies |
| partner moved 0.5 ε towards the wall's far end (−x) | **refuses**, `Count 0`, 224 s | certifies, 10 s |
| two node ends, both −0.5 ε | certifies | certifies |
| two node ends, +0.5 ε and −0.5 ε | **refuses**, `Count 0`, 213 s | certifies, 14 s |
| row 0 at the node, ±0.5 ε at the far end | no verdict in about 7.5 min | certifies, both signs |
| same wall, edge starting 0.01 rad past the node, +0.5 ε / −0.5 ε | certifies / no verdict in about 7.5 min | certifies (−0.5 ε run) |

- **Drift.** The first refusal is a rigid move of half ε. On paper C tolerates a drift of only about slope × ε, here 2% of ε. C's own wave test shows the same (0.1 ε refuses) and offers it as a safeguard.
- **Two node ends.** This is sound only as two different moved pairs, so "moved by one amount for the whole row" is false there.
- **A node value near ε** is fine (+0.99 ε).
- **A neighbouring edge certified without the subtraction.** This is an incoherence: a sub-edge with no node end keeps today's rule and its sign fork, while the whole edge certifies over the same boxes. That is from C's text. My −0.5 ε run of it did not finish.
- **Two arcs of the moved pair in one chain:** I found none. C's cover allows one solution per slice.
- **With no node, C changes nothing**, so A's ±0.14 ε plane fork stays.

## 3. Does my form admit PR 4012's fold?
**That fold, no.** Its carrier crosses the wall's interior, and the rule opens only where the carrier's image is within ε of a side over the whole box. The fold rows still refuse or pair correctly: 34 of 34 `one_arc` unit rows, and `the_fold_answers_its_two_arcs…`.

**A carrier that is the side itself, between two arcs that end on it: yes, by design.** I built `z = s·x + h(y)` with the gap 0.9 ε high, for s = 1, 0.1 and 0.01. At rest today refuses it (`Count 4`) and mine certifies it. The ratified row `a_carrier_along_a_side_within_eps_certifies_at_rest` already certifies this shape at 0.5 ε.

What makes it a coincidence and not a wrong join: the whole gap is wall boundary within ε of the partner, and φ is monotone from the side inwards. So any exact solution in the box joins the side through wall within ε. In PR 4012's fold nothing ties the carrier to a curve of the wall.

**Not proven:** that a search can never choose that side carrier over the two exact arcs. Measured: at all three slopes the search answered the two arcs, correctly paired, under today's code and under the rule.

## 4. Judgement

| | C | row rule |
|---|---|---|
| Soundness | sound, for a moved pair | sound, for the stored pair |
| Constant offset at a node | certifies | certifies |
| Drift, or unlike node ends | refuses | certifies |
| Sign fork with no node | stays | gone |
| Cones at 1e-12, slopes 2e-2 and 0.2 | 0.2 only (C's report) | both certify |
| Machinery | adds ρ, nearest node, Bernstein form | removes the ε comparison and `stretch_clear` from this arm |

Cylinder and sphere also certify at both slopes at 1e-12.

**What the lane's reading alone leaves unsolved.** It proves the old claim where that claim is true. It cannot help where the stored row really is off by less than ε: shifted poses, cones, drift, sub-edges. There the claim is false or hangs on a sign. With the row rule nothing divides, so the reading is not needed.

**What no rule here solves**
- **Turned poses** (filed), and at 1e-9 the sphere and cone at slope 2e-2. All refuse on `TransversalityTube`.
- **New: partner moved along the rim's tangent at the node**, by as little as 0.05 ε, at 1e-9. The row rule refuses on `TransversalityTube`, both signs. I infer that the node then lies more than ε from the edge's end, so no node end is read. "The node within ε of the end" is itself a quotient, of the same kind as the one we are removing. File it separately. Rounding-sized offsets should stay clear of it (inferred).

## Final text (`crates/geom-brep/README.md`)
**(a) C2, limb 3.** Replace "or a stretch of its boundary on a side … holding no solution to stand apart from it." with:
> or, where the carrier runs along a side of the wall's domain (its image within ε of that side over the box), the stretch of the side beside it: its distance from the partner decided Zero, whatever its sign (C3), the wall's slope across it one-signed over the box, and every solution in the box short of the box's far face. Each such solution is joined to the side through points of the wall no farther from the partner than the side's stretch is, and is no second piece.

**(b) C2, structural paragraph.** Replace from "by the wall's slope across the row" to "never as a broken join." with:
> and by the wall's slope across the row, one-signed with a margin up to an end that is a node, which the node's own reading holds. Whether an exact branch stands apart from the row is the search's question (C3), which escalates typed where it cannot tell, never as a broken join.

**(c) C2, added; C5's "stated here and not enforced" then cites it:**
> A certified edge lies within ε of both surfaces and is the only piece of their intersection in its tube. Its distance from the exact intersection of the stored surfaces is the pair's conditioning, of order ε over the sine of their angle and unbounded at a node; it is stated and not enforced.

C3 is unchanged. (a) replaces PR 4012 and PR 9337 text, and (b) replaces PR 9337 text; both are agent-written and Ev-approved, so both wait for Ev. Put (c) to Ev as the actual question.

**Rows that flip:** `…locus_wanders_past_eps_refuses_at_rest` and `…slope_across_it_dips_refuses_by_its_cover`, the only two of the 12 `ssi_limb3_one_arc` rows run. Both pin the old claim.

**For the build:** the prototype samples the carrier's image at 9 points; use a certified hull.

## What would prove me wrong
- A reader that needs the exact section within ε of a side edge. I found none, but did not audit every consumer.
- A search that answers the side carrier in place of two exact arcs.
- Ev holding that an edge must lie within ε of the exact curve. Then interior carriers are wrong too: C measured one certifying at 500 ε, I measured 900 ε.

**Not run:** full suites; the related rows at ε other than the default; klein under the added far-face condition; the third-face probe under it.
