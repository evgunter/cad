near-pole-circle, PR 8331 MAJOR 1 report. Nothing pushed; scratch edits only.

1. REPRODUCED on c02b6b71e7's code, through compute_chords on Routes::witness:
- tilted pair, d 1e-5, δ 1e-4: max edge 25,449 chords, 8,194 side-asks (both sides hit the cap).
- tilted pair, d 1e-6, δ 1e-4: ResolutionOverflow { count: 56658389.0 }.
- Both are the reviewer's exact numbers.

2. ASKS WITH NOTHING STOPPING THE SEARCH (uncapped DFS = the head's rule finished).
Tilted pair, max-edge chords (per-edge uniform asks are the reviewer's "whole"):
- d 1e-1, δ 1e-6: head 14,879 / finished 8,692 (17,490 asks, 0.17 s)
- d 1e-2, δ 1e-5: head 21,577 / finished 4,980 (11,554 asks)
- d 1e-2, δ 1e-6: head 172,626 / finished 15,360 (36,626 asks, 0.23 s)
- d 1e-3, δ 1e-5: head 361,662 / finished 7,140 (17,682 asks, 0.15 s)
- d 1e-3, δ 1e-6: head 1,704,349 / finished 22,056 (55,330 asks, 0.34 s)
- d 1e-4, δ 1e-5: head 3,613,768 / finished 9,332 (23,490 asks, 0.14 s)
- d 1e-4, δ 1e-6: head overflow / finished 28,848 (74,482 asks, 0.45 s)
- d 1e-5, δ 1e-4: head 25,449 / finished 3,828 (9,442 asks, 0.06 s)
- d 1e-5, δ 1e-5 and δ 1e-6: head overflow / finished 11,540 (0.18 s) and 35,676 (0.62 s)
- d 1e-6, δ 1e-4 / 1e-5 / 1e-6: head overflow ×3 / finished 4,557, 13,728, 42,459 (≤ 0.67 s, 112,006 asks)
- Every cell at δ ≥ 1e-3 and d ≥ 1e-6 stays under the cap, and the head equals finished there.
- d 1e-7 … 1e-12: the tilted pair's union refuses (the lathe row), so those cells come from the schedule-level model, which matches the door wherever both run.
Other families (rod gap 1e-2, 1e-6 and −0.05; cone box s 0.1…0.01; cone ∪ ball d 1e-2…1e-5; ringed tube; δ down to 2e-4): at most 331 asks on any edge.
Corpus, every edge, uncapped: mesh's integration tests at most 331 asks (88,334 schedules); sweep's 72 meshing modules at most 535 (66,140 schedules; the max is the beside-a-pole circle). The PR's "1,615" counted both sides of a tighten; it is replaced.

3. WHY THE LEAF RATIO STAYS FAR ABOVE 9/8: the BOUND is loose, the floor is not.
- The projected circle's azimuth bound over a piece is |C′|max/ρ_min: the full speed over the least distance from the axis.
- Away from the approach the circle moves mostly radially, so the true azimuth rate is about d·|C′|/ρ². At parameter distance x the bound exceeds the true speed by about x/d.
- The floor, the chart displacement, is the true turn. So count/floor ≈ x/d (the reviewer's 20–800), and no piece away from the approach can be certified within 9/8 of its least.
- The least partition UNDER THE BOUND is still the log-shaped chain the yardstick argues. The DFS just cannot prove it, so it cuts every piece down to two chords: about 2.4 asks per final chord, growing as 1/√δ.
- A schedule-level model with bound 1/√(d²+x²) and floor atan reproduces it exactly: capped DFS gives a uniform tail (62.5 M chords at h 1e-3, d 1e-6); finished asks about 1.3 per chord.
- Rejected on the way: a floor read off the bound at the piece's ends. It is not a floor. On this pose the edge's ends sit ON the approach (the seam plane holds the pole and the lean, the spin row's case), so the ends' bound is the maximum and the root pruned at the uniform count.

4. THE CURE, MEASURED (prototype, not pushed): BEST-FIRST.
- Same tree, same prune, same exact bottom-up min. The search always cuts the open piece with the LARGEST count next (a heap; ties by creation order, deterministic), and settles bottom-up at the end.
- Real door, at the same 2¹² cap: max-edge chords EQUAL the finished search's in all 36 cells (d 1e-1…1e-6 × δ 1e-1…1e-6), chord pass ≤ 0.075 s (finished takes up to 0.67 s).
- Model down to d 1e-12, h 1e-4 at cap 2¹²: within 1% of finished. At cap 2¹⁰: within 5%.
- Why: the DFS spent its asks fine-tuning count-2…20 pieces for tiny gains; best-first spends them on the large pieces first, and the remaining fine-tuning is worth ≤ 1%.
- Past the bound: every piece left uncut asks no more than the last piece cut (the heap's order). So there is no one-sided tail and no uniform rate, and the result is sound (each piece at its own certified count). I propose KEEPING the 2¹² cap with that statement and no typed refusal: on the measured family, exhaustion costs ≤ 1% of chords, and a refusal would turn meshing parts into failures for nothing.
- What stands between one edge and a CDT of millions: the least partition is O((1/h)·log(1/d)) on an edge, and the face it bounds lays a lattice of O(1/h²) nodes at the same δ. So at any δ the face's own lattice, not its boundary, sets the CDT's size: d 1e-6, δ 1e-6 is 42,459 boundary chords on a face of millions of lattice nodes; at δ 1e-5 and d 1e-1 the reviewer's mesh is 3.1 M triangles with 7,681 boundary chords. sizing::MAX_COUNT still caps an edge. I propose no per-edge refusal: the δ the caller asks sets the work, as on every face.
- Rows proposed:
  (a) mesh chords row: the tilted pair at d 1e-5 and d 1e-6, δ 1e-4 (the reviewer's cells, about 0.1 s): the edge's count equals a finished search's (cap 2²⁰, computed in the row), and stays under 4,000 and 5,000. A DFS or a biting cap goes red.
  (b) The exhaustion row re-made on the near-pole profile at cap 2¹⁰: total within 5% of finished, and no uncut leaf asks more than the smallest piece the search cut.
  (c) The plateau and switch rows unchanged.
- PR sentences corrected with the fix pass: "no pose reaches exhaustion" → measured maxima (corpus 535, family 331, tilted pair at δ 1e-6 reaches the cap and loses no chord); "1,615" removed; "on exhaustion … never a refusal" kept, with what the schedule is past the cap.

MAJOR 3: reproduced, the first mechanism measured; report follows separately.
- Circle beside a pole at 1e-3, a∪b, δ 1e-1: the folded triangles join two consecutive boundary chord points 4–5 mrad from the pole (v ≈ 1.565–1.567) to a lattice node a whole v-step below (v ≈ 1.18–1.44, step about 0.39).
- Near the pole that chord runs along a meridian in 3-D, the node lies on nearly the same meridian, and the triangle stands edge-on. Its normal is ⟂ outward, so its sign is noise.
- The fold point's inserted points (6 rounds) make more such triangles.
- The sphere arm's CDT plane is scaled by one 1/cos(mid v) for the whole face (chart_table::trimmed_metric), so near the pole chart triangles are far from 3-D ones.
- The dense uniform boundary hid it by fanning boundary-to-boundary.
Next: the 1e-5 cells and the rod, and whether one mechanism; then a cure proposal after MAJOR 1's. The one-chord excess (MINOR, share.ceil on the whole span) cure: read the carrier's share on the whole span as n exactly, and as ⌈ℓ·n/Δt⌉ only on a cut piece; I will confirm it closes 150/2000 → 0.
