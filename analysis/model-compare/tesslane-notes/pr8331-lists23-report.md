PR 8331, lists 2 and 3 done: frozen head 91d8b9a9f2, hosted gate ok green (closure still running at send).

COMMITS since my last report:
- 79a01d7293: fix list 3.
- 91d8b9a9f2: merge of origin/main. One conflict, the chart_table.rs module doc: main's fold read named, this branch's chord budget not brought back. main's fold-read change had already ported join.rs and merged clean; clippy clean; mesh lib 297/297.
- Earlier: fba5d877d5 (main's Share merge). .get() at the branch's 4 call sites is the same read main's chord pass makes (Share::get is the structure's read); main's exact-rational promise is not lost.

LIST 3
1. DONE, order-free. split now takes every side that lands on an apex, re-reading after each flip, until none lands. A side whose landing refuses is deferred in that phase. Then it cuts the rest in order.
   - Why: a cut moves the apex of the triangles it cuts to its own point. So a side cut before one that lands can take that side's apex away and leave it a held vertex that is no corner (your demonstrated case). A flip mints nothing and moves no side's point, but it does change the triangles on four other sides, hence the re-read after each.
   - Still order-dependent: two sides that both land, if their flips interact. Not shown to commute; no case found.
   - Row a_split_lands_its_sides_on_their_apexes_before_it_mints: the reviewer's patch in both orders → Ok, one point appended, every triangle wound, the same triangle set. Red with the landing phase disabled.
2. DONE.
   - (a) two-apex arm: landing with both triangles' apexes at the point, one ulp apart → Triangulation.
   - (b) second half: an apex triangle whose half on the side's second end is collinear (the point on the line through that end and the apex) → Some(apex). Red with the first-half-only mutant.
   - (c) the planar branch is back to cut alone. In a plane the foot is the straight midpoint, so an apex there sits on its own triangle's base, a zero-area triangle no lane emits; nothing planar reaches it.
3. DONE. The stray row is now the shape the split itself made: the reviewer's patch with the pole side cut first (via cut), then landing for the across side → Triangulation. After item 1, split no longer reaches that state. Nothing known reaches the arm now; it stays as the typed refusal in place of main's fin. All of this is in one row, landing_refuses_a_stray_vertex_and_two_apexes_and_reads_both_halves.
4. DONE. landing's doc: the stray arm's known cause is the split's own cut, which split forestalls; plus a paragraph on the two reads (the winding read for a corner of the side's triangles, the halves a split would make; distance against the rounding allowance for any other held vertex, which is on no piece).
5. DONE. One helper, on_side(triangles, side) → (index, corner); split, landing, flip and cut all read it.
6. DONE. Filed work/tesslane/a-split-point-1e-13-from-a-held-vertex-is-minted-as-a-second-vertex.md (P3, M), refs the closed join item. It carries:
   - the ε 1e-9 measurement: the four δ, 1.45e-13 from the pole vertex, 270× the 5.3e-16 allowance, f32-degenerate;
   - why the band is not taken: the needle funnel, and its 1e-6 red under the band;
   - your reviewer's 1e-10 FoldedTriangle band (not re-taken);
   - torus and spline faces not probed;
   - Triangulation's new meaning.
   The closed join item points at it.

144 CELLS ON THE FINAL HEAD (91d8b9a9f2, ε 1e-12): 144/144 Ok, all closed, open 0. landing's apex arm fired NOWHERE this time. With main's fold-read merge in, the rod by the pole's coarse cells mesh at 41 vertices / 82 triangles (53/106 with the flip on the previous head), so the cap no longer lays, or no longer splits, a side across the pole. The join's arms are held by the unit rows alone on this head; a mesh or sweep run to look for a body reaching them was not re-taken after this merge.

LIST 2: as reported at ~03:00Z (all eight; item 2's real-image row not buildable; item 7 sent to you to file).

PINNED COUNTS MOVED: none. The rod rows assert meshing only.

PR BODY, in addition to the earlier paragraphs: in "The join's split at a held vertex", add:
- "**Order.** The split takes every side that lands on an apex before it mints, re-reading after each flip: a cut moves the apex of the triangles it cuts to its own point, and could take an apex out of the triangles of a side that lands on it."
- "**Planar faces** keep the cut alone: an apex at a plane's straight midpoint lies on its own triangle's base."
- "**Since main's fold-read merge**, no grid cell reaches the landing; its arms are held by the unit rows."
