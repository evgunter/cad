# What a solid holds at a point: the decision, and who builds what

2026-12-27. Two designers weighed it and agree after two rounds. The reports
are beside this file (`what-a-point-holds-{A1,B1,A2,B2}.md`): the second ones
replace the first. **Read A2 and B2 in full before you build a step.**

## The design

1. **A solid at a point is its link**: its material, faces and edges as
   regions, arcs and nodes of the directions there. It is held once for the
   point, whatever vertices stand there, and not once for each vertex.
2. **A face's part of it is a set of arcs between real edges.** From each ray
   by which the face's boundary leaves the point, an arc runs counterclockwise
   about the outward normal to the first ray by which *any* edge of that face
   comes back, at whichever vertex. Leaving and coming rays alternate, or the
   site refuses.
   - *Ties.* Two rays that lie along each other are never ordered at first
     order. The two sides of one edge (slit, seam, wrap) make a whole turn, by
     structure. Two edges on one segment are ordered by the line's own wedge
     reading. A cusp is ordered by its bends. In band with none of these, it
     refuses, naming the two real edges.
3. **No arc is ever cut.** No divider stands anywhere: not in the walk, not in
   the check's fans as something a question is about.
4. **Two arcs meet by a table on real edges alone.** The partner plane's side
   of the two real ends: opposite gives one ray, whatever the width; alike
   gives none under half a turn and both over half a turn. The turn's class is
   asked only where the sides agree.
   - **The table is first order only.** Where the two tangent planes are one
     to the band, the rays are the zero rays of the difference of the two
     second forms (none, one touched line, or two crossed lines), each placed
     against the corner's real ends. A corner over half a turn can hold three.
     Until that is built, such a pose keeps today's answer or refuses typed.
5. **One answer on the record for each pair of cells**, in words of the two
   solids' cells: apart; along a real edge; inside, once or twice; on, facing
   alike or opposed. An edge against a face is on its arc, on its end, or off
   it; an edge against the solid is the material cell that it lies in. The
   signs, and the turn's class, are the route (ERROR-DESIGN E6 as it stands).
   Logging the signs one by one is a sound step on the way: it refuses more,
   and certifies nothing false.
6. **A direction that the kernel chose may serve as a witness inside one
   question.** It is never what a question is about, orders nothing and names
   no piece. This sentence goes on the link's page (`crates/topo/src/link/
   README.md`), citing `[intrinsic.contingent]`. E6 is not changed.
7. **Minting stays by vertex.** Where a run passes, inside one arc, from an
   edge at one vertex to an edge at another, the two vertices are first joined
   across the face and the null edge contracted, as `splitting::section_cones`
   does with `fuse::fuse`. Until that is built, such a run refuses as a typed
   limit that says so, and not as an invariant.
8. **One face or two** follows from the present design: a face that touches
   itself at a point stays one face unless a run passes there or a vertex of
   the result has to stand on both parts.

## What the two reports still say differently

`a − b` on the least document, once `LineWedges` builds four sheets on a line:
A2 keeps `a`'s two vertices at P, B2 says that the result's one vertex is then
crossed by the 297° corner and has to be fused at the output. **Settle it by
building it**, not by argument.

## The steps

| | What | Who | Needs |
|---|---|---|---|
| 1 | The arc and the table (2, 3, 4), with oracle rows against a sampled solid. **One reader**: `link::face_piece`, `FaceSector::of_face` and `census::gather` hold the first half of it today, so lift that, and leave no second one. Changes no body | #49's lane | - |
| 2 | True arcs, by point, to the Boolean's readers: `recl` (its lump and fates), `cone_classes`, `pair_search` | #49's lane | 1 |
| 3 | Undivided corners in `star`: the split, then the pierce, then vertex against vertex. `place()` and the walk's bisectors go | #45's lane | 1's table |
| 4 | The fuse before minting (7), `a ∩ b` of seed 1 first; then at the output if `a − b` needs it | #49's lane | 2 |
| 5 | The check's placing on the same arcs (`tangent_sectors`, `corner_fan`, `turned`, `Sector::place`) | later | 1 |
| 6 | One answer for each pair of cells on the record (5) | later | 2, 3 |

**Only the re-wording of DESIGN's row for `topo::star` waits for Ev.** It goes
as an `[ev]` PR now. No step waits for it: the row is true until step 3 ends.

**Review**: step 1 single, FULL. Steps 2 and 3 each dual, letter H, since they
change what every Boolean and split reads at a vertex.
