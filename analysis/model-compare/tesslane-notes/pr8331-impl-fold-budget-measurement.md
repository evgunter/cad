near-pole-circle, MAJOR 3 ruling 2, the budget measurement (the beside-a-pole cells and the rod). **The law you read does not hold**, so I am asking for a ruling. Item 3's corpus run is going now.

**Rounds with the budget lifted to 64 (and to 200 for the 1e-7 cells).**
- 1e-3: every one of the 24 cells meshes. The most rounds a cell takes is 12 (δ 1e-1, all three ops). The rest take 0–2.
- 1e-5: all 24 mesh. δ 7e-2 takes 18 and δ 1e-3 takes 13. The rest take 0–3.
- 1e-7: 9 of 24 mesh, at δ 2e-1, 5e-2 and 2e-2, in 2–3 rounds. The other 15 (δ 1e-1, 7e-2, 5e-3, 1e-3, 2e-4) refuse **UnresolvedWinding** after 15–31 rounds, at the same round whether the budget is 64 or 200. A larger budget turns their fold into a different refusal; they never mesh.
- Rod gap 1e-6 δ 1e-1: meshes in 8 rounds. Every other rod cell (gaps 1e-2, 1e-4, 1e-6; δ 2e-1 … 2e-4) takes ≤ 6.
- So the round count does not grow about three a decade of d: it is 12 at 1e-3, 18 at 1e-5, and the 1e-3 to 1e-5 cells with long counts are single δs.

**What a round does there.** `inside_point` is the UV centroid of the folded triangle. Two regimes:
- (a) **Converging (1e-3, 1e-5).** Two to four rounds move the fold in from about 0.04–0.2 rad from the pole to one fold at a fixed distance. That distance is set by the cell (1.2e-2 at 1e-5/δ 7e-2, 1.8e-2 at 1e-3/δ 1e-1, 6e-4 at 1e-5/δ 1e-3). After that, each round's centroid lands on alternate sides of a limit point. The swing halves about every two rounds (1e-5/δ 7e-2: 1.334, 1.186, 1.160, 1.227, 1.240, 1.209, 1.203, 1.217, 1.220, 1.214, 1.212 ×1e-2), until one split leaves no triangle edge-on. It does not walk toward the pole. The count is set by how close the fold must come to its limit point before no triangle stands edge-on, and that depends on the cell, not on d.
- (b) **Diverging (1e-7).** The fold sits 1.7e-5–7e-5 from the pole. The centroid splits multiply the folds (16 → 28 → 103 by round 28) until the winding census cannot decide a triangle.
- The rod's 8 are a third shape: 17 folds lose two a round, walking 0.036 → 0.007 from the pole.
So the budget cannot be sized as "covers to where ThroughPole answers": 1e-7 is not covered at any budget, and in (a) the number is a fit to the cells.

**Cost where the fold never clears (the 15 1e-7 cells).** Time to refuse, budget 6 → 32/64/200, a∪b:
- δ 2e-4: 1.19 → 2.6 s (the whole tessellation, most of it the face's δ work);
- δ 1e-3: 0.20 → 0.65 s;
- δ ≤ 5e-3: up to 0.2 s.
This is the face that the old budget already refused in 1.2 s. Nothing else grows past a second in these cells.

**Options, for your ruling.**
- (1) **[recommended]** Budget 32: the least power of two over 18 with the present doc's ×2 margin. Add a stop when a round's fold count rises over the last round's (this catches regime (b) at round 2–4 and refuses `FoldedTriangle` as today, in about the old time). Measured: (a)'s fold count never rises after its first 2–4 rounds, but (b)'s rises from round 9 on, and the rod's falls monotonically. So the stop needs "after the count first reaches one", or "rises twice running". I'd measure that before choosing.
- (2) Budget 32 with no stop: the 1e-7 cells refuse UnresolvedWinding in ≤ 2.6 s instead of `FoldedTriangle` in 1.2 s, re-pinned as such on A's row.
- (3) Budget 20, the B you had (it covers 18 with almost no margin).
The doc sentence for (1) or (2) would be: "near a sphere's pole a fold's split can stand edge-on again beside itself, and the loop converges on one limit point, the swing halving every two rounds; measured at most 18 rounds over the beside-a-pole family, taken ×2". I go on with item 3's corpus at 64 now. Unless you say otherwise I build (2) at 32, since it adds no new stop.
