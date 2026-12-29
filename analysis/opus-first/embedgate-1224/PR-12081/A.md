

**NOT-MERGEABLE-AS-IS.** The new reading can drop most of the face. No wrong certificate gets out of `certify_pair` today, but only because of a gate that the code calls "no premise". A one-condition guard closed the hole in my runs.

Line numbers are the head's, in `crates/topo/src/injective.rs` unless named.

## Findings

**MAJOR 1. `tied_rim` reads a reflex corner of two arcs as convex when the second arc never meets the rectangle.** 19634, 23473, 5085. Sure; demonstrated.
- **Setup:** both arcs leave the vertex to one side of its column. The face is reflex. The cell lies on the other side, with the vertex on its edge or a hair beside it.
- **Cause:** if the second arc's chart start is off the vertex's column by a rounding, or by the ε that `on_vertex` admits, no piece of it meets `R`. `walk_from_vertex` then skips every piece, never asks the side, and answers `Holds`, which becomes `Leaves::Face`. The face fills the whole cell, but the rectangle holds only one side of the continued arc.
- **Extent:** of 3,000 such corners, 1,605 were read, and all 1,605 dropped part of the face. Rounding alone triggers it.
- **Effect on the arm:** handed those readings directly, `tied_rims` parted 872 pairs. 45 of them cross deeper than ε, the worst by about 70,000 ε.
- **Why it does not escape:** none of the 1,605 faces has a presentation of its own, so `first_order` stops the pair before `tied_rims`, and `certify_pair` certified 0. But 5026–5028 says that asking only presented pairs "is a choice of where to ask, and no premise". It is now the only guard, and any work that presents reflex corners would open it.
- **Straight second edges do not have this:** `leaving` reads the edge's direction, whatever the cell.
- **Fix tried:** under `strict`, refuse if no piece of the arc was read. The PR's 11 rows stay green. The 3,000 corners give 0 reads. In 6,000 random pairs (6,490 two-arc readings) no face point is missed.

**MAJOR 2 (off-target, on main already). The same empty walk drops the face at a shared curve.** 19634, through `present`. Sure of the presentation, unsure of the consequence.
- With one of the arcs a shared edge, `present` itself returned a rectangle for 1,599 of 3,000 such corners, and all 1,599 dropped part of the face.
- No `strict` is involved, so this PR did not cause it. I did not look for a crossing that certifies through it. It needs its own tracker row, and probably the same guard.

**MINOR 3. The searches for a wrong certificate cannot see a fault in the region.** Sure; demonstrated on mine, likely for the author's.
- With the side test removed altogether, my search still found 169 certified pairs and no crossing. The own-presentation gate hides the fault.
- So "no certified pair crosses deeper than 0.55 ε" is evidence for the parting, not for the region.
- The author's second part (2,827 corners, none wrong) does test the region, but evidently not with the vertex on the cell's edge and both arcs on one side.

**MINOR 4. No row covers finding 1.** `tied_rim_rows.rs:634`. Sure. `with_arc` always puts the second arc on the rim's other side, and `cells` always centres the cell on the vertex.

**NOTE 5. The new `else if th.strict { return None }` is pinned by nothing** (24326). Sure; demonstrated. With it removed all 11 rows pass, because `read_on` refuses any run later. Neighbouring defences say that no row reaches them; this one does not.

**NOTE 6. "Each body is valid" is shown for walls only.** By inspection. `walls_either_side_of_bs_cut` is independent and right for the two walls, since a wall's height over the plane is extreme on its edges. It says nothing of caps against walls.

**NOTE 7. The closed row `a-corner-of-a-rims-arc-and-a-ruling-…-by-its-ruling-alone.md` still lists "A corner of two curves" as not reached.** Sure.

## The claims

1. **Region:** false as above. Otherwise it held: second arcs curling back within the cell, both turns, angles near 0 and near 180°. The only other miss, in a slipped run, was my oracle mislabelling two edges that cross within ε.
2. **Order two:** barred.
   - `OverGraph` is withheld, which turns off `horn_tied` as well. `leaving` gets no order two, `horn_graph` is skipped, and a run is refused.
   - A curve that stops at the vertex is refused before `graph_read`, so neither fold-back is reached.
   - `far_through` would pass order two on, but needs `OnShared::Read`.
   - Slips up to 0.95 ε on every edge, with or without a 0.95 ε shift of one cylinder, gave no certified crossing past ε. A straight second edge gave the same.
3. **Who reaches it:** only `tied_rim`. No pair that certified with the new branch off stopped certifying with it on.
4. **Oracle:** my own, over 25,000 pairs of cylinders tangent at the vertex.
   - It varies pose, radius ratio, axis tilt, lean of the cut, both turns, slopes and bends to 3e4, and cells of 3e-6 to 6e-2, some just beside the vertex.
   - It finds where one surface changes side of the other inside both faces and cells.
   - 3,118 pairs certified, none crossing deeper than ε. The oracle does report crossings among uncertified pairs.
5. **Bodies:** with one rod slipped, every refusal at 1.5 and 5 ε came from the boolean, not the embedding question.
   - At 100 ε along ±x the union builds and is `Embedded`. The boolean has resolved the crossing there, so that is a different body and no fault.
   - (0.5, 0.2) slipped 1.5 ε along y builds and is `Embedded`. That moves the cut by about 0.8 ε, within the band.
   - The tied arc as either edge is covered in the unit search. Where both edges are in the tie, `tied_rim` answers `None`.
6. **Carriers (inspection):** the tied arc must be a harmonic (`TiedArc::of`), so a plane or a cylinder. On a plane a curved tied edge puts the face in the arm's own plane, so the arm cannot part it. A cone, torus or sphere is never certified. The second arc may be any curve read by enclosures, a spline section included, and the argument covers that apart from finding 1.
7. **Mutants:**

| Broken | Rows red |
|---|---|
| base behaviour | 2 |
| order two let back in | 1 |
| side not asked | 1 |
| side read with the arc's direction from the vertex reversed | 2 |
| reflex taken for face | 2 |
| new return ignored | 0 |

The three the author lists go red as stated.

8. **Docs:** `Through::strict` is accurate. `tied_rim`'s "holds the face's part of the cell" is not. "Not covered" omits reflex corners.

## Ratings

- **Idiom and structure: 3.** It reuses `leaves_curve` well, but one flag now steers four places in a function of several hundred lines.
- **Test quality: 3.** The rows go red for what they say, but miss the vertex on the cell's edge.
- **Honesty of docs and comments: 3.** Candid about limits, yet "no premise" is wrong where it matters most.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7.

- **Most important (Q4, Q2):** 5026–5028 states as fact that a guard is not load-bearing, and this PR made it so. Other "no premise" and "a defence" comments near reflex corners deserve the same check. Sure.
- **Q7:** `let alone = th.corner.on != OnShared::Alone || th.strict` (24323) is true when the corner is *not* alone. The name says the opposite. Sure.
- **Q5:** `Walked::Holds` is documented as "every piece in `R` is on the run", which is empty when none is. Its callers take it for a decided side. Likely a class: look at `leaves_line`, the walk's other caller. Likely.
- **Q1:** "Read on only as one run, but for the tied-vertex arm" is now told in `graph_read`'s doc, its inline comment, `leaves_curve_as`, `Through::strict` and `tied_rim`. Likely to drift.
- **Q3:** the test arc's carrier in space is a stand-in line. The module says so, but the new rows never use the true curves. Unsure that it matters.
- **Q7:** the paragraph at 5090–5094 was not re-wrapped. Sure, trivial.

## Not checked

- Slow sets, and any ε but 1e-9.
- Slips of (0.5, 0.2) at −100 ε along z, and unions with the rods' roles swapped (out of time).
- A whole body with finding 1's corner, or a deliberately crossing body.
- A spline-section second arc, run.
- The author's own search.

