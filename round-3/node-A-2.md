# Designer A, round two

## 1. What I hold, and what moved me
I hold the at-rest rule: a side's stretch is a box's piece where the carrier runs along the side within ε, the stretch is decided Zero, and the slope across is one-signed over the box; nothing divides by the slope. B reached the same rule independently, including the carrier condition.

Three things moved:
- **I withdraw my C3 change.** I had it as likely and unmeasured; B prototyped widening the search's region and it broke two search rows, one a true diagonal section across a 5 cm wall. B's line is right: the search picks which curve to return, the certificate judges the curve it is given. PR 3862's "region iff the locus is within ε of the side" stays.
- **I adopt B's principle sentence for C2** and its anchor. C5 already says an edge's carrier lies "within `2ε / sin θ` of the described section … the same conditioning every certified `Intersection` edge already has; that is stated here and not enforced" (checked in the README), and `work/ssiedge/d4-placement-carrier-to-locus-within-eps.md` is the open question. This fork is that question; the side arm is the one place that enforces what C5 says is not enforced.
- **Klein's own data and the lane's reading** change how to put it to Ev, not the answer. Klein does not show C2's sentence false; it shows the old computation ill-posed. The lane's f64 reading fixes that and is worth having whatever is decided. The case for changing the text rests on the offset rims.

One thing I keep that B dropped, loosely: (iv) the cover closes short of the box's far face. It is one comparison with no ε in it, and it keeps "the piece is in its tube" true here as on every other arm. No measured row tells (iv) from no (iv); if simplicity decides, drop it.

## 2. Attack on C's subtraction
C's rule keeps "every solution within ε of the side" for the pair moved by ρ = φ(node). Exact rationals on the stored data, cylinder, slope 2e-2, ε = 1e-12; "depth" is how far the moved pair's section stands from the row:

| pose (the row is Zero under D4 in every one) | ρ | moved-pair depth | C's claim | my prototype |
|---|---|---|---|---|
| whole row +0.9 ε or −0.9 ε off | ±0.9 ε | 0 | true | certifies both |
| far end +0.5 ε, node end on | 0 | 25 ε, off the wall | **false** | certifies |
| far end −0.5 ε, node end on | 0 | 25 ε, on the wall | **false** | certifies |
| two node ends, +0.9 ε at one, −0.9 ε at the other | ±0.9 ε | 45 to 77 ε | **false** | refuses on another limb |
| two node ends, +0.1 ε and −0.1 ε | ±0.1 ε | 5 to 8.5 ε | **false** | refuses on another limb |

- **The subtraction removes only the constant part of a sub-ε offset.** Any offset that varies along the row by more than (slope × ε) still fails: the residual is then a line, not a constant, and line over slope does not vanish. With slope 2e-2 that allows the row to drift 0.02 ε along its length. C measured the same and reported it as a safeguard ("0.01 ε certifies, 0.1 ε refuses"). Under D4 a rim 0.1 ε off is zero, so that is a valid part refused, by the size of a sub-ε quantity where today it is by the sign.
- **A node value near ε.** With the row 0.9 ε off, C certifies while the *stored* pair's section stands 45 ε from the row at the far end and 63,576 ε at u = 1e-3. So C does not keep C2's claim about the stored surfaces either; it concedes exactly what A and B concede, then adds a claim about a pair nobody holds.
- **Two node ends.** Each half subtracts its own ρ, so the chain is certified against two different moved partners, 1.8 ε apart at the middle. C's reason it "cannot join two arcs" (one amount for the whole row) is gone there, and the claim is false of both halves.
- **A neighbouring edge certified without it.** The other arc through the same node, where it is not a row of this wall, is certified against the stored pair, whose section misses the shared vertex by √(ρ/σ): 4.5 µm at ρ = 0.9 ε. Both edges can still certify, since each is within ε of both surfaces; but then the vertex is held by the residual reading, not by C's claim. Not run: I have no fixture with that second edge.
- **Two arcs of the moved pair in one chain.** Not produced. Rounding alone gave one sign of (row − ρ) along the row in eight shifts, and the fixture's row is one conic span, which cannot wave. By C's own measurement a 0.01 ε wave certifies, and on a wave the moved pair's section is on the wall for one half-wave and off it for the next, so I expect it exists and is harmless. What prevents a second arc beside the first is the one-signed slope, in every rule; the subtraction adds nothing to that.

Not finished: today's verdicts on the tilted and two-node poses (the unmodified run had not ended after 15 minutes). My prototype's refusal of the two-node tilted rows is `Escalated { TransversalityTube }`; I did not trace why, and the untilted two-node rim certifies.

## 3. Rule (i): what makes it a proof, and whether a fold passes
- **The proof.** The carrier's image on the wall is a spline in the chart. Its coordinate across the side is a spline function, bounded by its control coefficients; that bound times the wall's greatest speed across over the box is a certified distance in metres, compared with ε. For a row known in advance the image is the side's own line (C2: "carries its side's own line on the wall's chart as its pcurve"), so the bound is zero exactly. My three samples and B's nine stand in for that hull; the build needs the hull.
- **Why (i) is the right condition, not a patch.** An edge along a side says the wall's *boundary* lies on the partner; there is no wall beyond it. An edge through the wall's interior says the wall *crosses* the partner there. PR 4012's fold is the second kind: its carrier runs 1.9 mm from the Zero side, through wall that stays on one side of the plane. C's looser cover and my first prototype certified it because the cover reached the carrier; (i) refuses it because that carrier is not the side.
- **Does any fold pass (i)?** Not the 4012 fold or its three sibling rows: all four still refuse under my rule (measured, variants with and without (iv)). What does pass is the "wander" row: a carrier on a Zero side whose exact section is two arcs dipping 450 ε into the wall and returning to the side. I hold that this is right: the two arcs are joined through the side itself, which is zero, and its mirror image (side on the other side of the plane) certifies today. A carrier on a side beside a slope that changes sign refuses by (iii). Ev should be told the wander and slope-dip rows flip, since PR 9337's body called them real errors.

## 4. Which rule to build
| | soundness | valid parts refused | simplicity |
|---|---|---|---|
| lane's reading alone (claim unchanged) | as today | shifted and offset rims by sign; cones; the no-node sign pairs; turned | adds a reading, removes nothing |
| C (subtract ρ) | as today plus a claim about a moved pair | rims whose offset drifts more than slope × ε; two node ends; the no-node sign pairs; turned | adds a chain-kind switch, a per-node half, a Bernstein form from the node |
| A/B (row, Zero, one-signed slope) | within ε of both surfaces; one piece; argued from the monotone slice | turned only | removes the cover against ε, `stretch_clear`, `beyond_reach` |

Build A/B. Keep the lane's reading where it serves another read; this rule does not need it. The lane's reading alone leaves unsolved every pose where the row's offset is not zero at the node: the shifted and radially offset cylinders (your ±c table at 1e-9), the cones (stored f(A) about 1e-17, sign unread), and the sign pairs with no node at all (plane, slope 0.1, ±0.14 ε). Turned pairs are unsolved by all three; that is the transversality tube's own defect.

**Final text** (`crates/geom-brep/README.md`, C2; C3 unchanged):
- Limb 3, replacing "whose cover puts every solution in the box within ε of the side, or beside which the box reads clear of the plane on the refined hull (`stretch_clear`), holding no solution to stand apart from it":
  > "…or, where the carrier runs along a side of the wall's domain (its image within ε of the side over the box), the stretch of that side beside it, its distance from the partner decided Zero whatever its sign and the wall's slope across it one-signed over the box. Every other solution in the box is then joined to the side through points of the wall no farther from the partner than the stretch is, and is no second piece."
- The structural paragraph, replacing from "by the wall's slope across the row" to "never as a broken join":
  > "…and by the wall's slope across the row, one-signed with a margin up to an end that is a node, which the node's own reading holds. Whether an exact branch stands apart from the row is the search's question (C3), which escalates typed where it cannot tell, never as a broken join."
- Added to C2, principle first:
  > "A certified edge lies within ε of both surfaces and is the only piece of their intersection in its tube. Its distance from the exact intersection of the stored surfaces is the pair's conditioning, of order ε over the sine of their angle and unbounded at a node; it is stated and not enforced."

The first two are B's wording; I prefer them to mine because they say less. If (iv) is kept, the first gains "…one-signed over the box, the stretch's reach at that slope short of the box's far face."

Confidence: build A/B, **likely**. C's claim false on the tilted and two-node rows, **sure** (exact). (i) as a hull bound, **likely** (argued, not built). Still open for all of us: a body cut by a third face between the row and an exact arc far inside (B could not build one); and turned pairs.
