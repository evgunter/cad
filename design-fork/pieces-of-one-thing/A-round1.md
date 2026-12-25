# A, round 1

**Still ends on shared walls (mine and C's), now with C's body-level test for edges and C's spelling. `Likely`, firmer than before, because B's flag lets a second division through in silence.** I ran nothing, so the shapes below are reasoned from the code and the README.

**1. What moved me, and what did not**
- *C's test for edges.* Whether an edge is shared must be read off the finished body's faces and member edges, never off names. My "group seams with seams" was too narrow (point 4).
- *C's spelling.* Cite a shared stretch by the name of the rim edge there. It has `Ends` already, so nothing is spelled twice, and naming faces after edges has no cycle by C's reading.
- *B's note that shape 1 needs 10961's N4 to stay loud.* It is right, and belongs in the build row.
- *B's flag did not move me.* B's closure argument covers a piece that had its wall alone. If the piece already shares the wall, the flag is already set and a further division changes nothing. C's second notch shows it: 2..4 is `{wy shared, wx}`. Notch 2.5..3, and 3..4 is `{wy shared, wx}` again. The selection carries over in silence, which is the fault we were asked to remove.

**2. Was my argument answered, and is the cost worth it?**
- B's point is true: on a shared wall, a trim that moves an end renames the piece. I had listed that cost, and B does not show that it is large.
- *Where walls are shared:* tools that cross in one list, one tool wall across several lands, and a land that something upstream has divided. *Where they are not:* a straight slot (each side has its own wall) and slots that cross as separate cuts (each cut sees another parent). So I expect a minority of divided faces, though a grid of slots in one list shares nearly all its walls. That is judgement, not a count.
- *What a trim must do to cost anything:* move an end of the shared stretch, or break it. A hole inside the land does neither. A chamfer of the outline before the slots does.
- *Worth it:* yes. The cost is a refusal with offers. The flag's cost is a wrong answer with no message. The ends also separate pairs that tie today, which B's flag leaves tied.
- If the count shows many such refusals, that argues for finding a better way to say *which* stretch. It does not argue for the flag, which does not say it.

**3. Wording.** C's is the best base. B's "cites it whole" is not true of a wall that a notch has trimmed, and its second sentence promises more than we can show. Mine is vaguer. I would write:

> **What a name cites outright, its entity has alone: no other entity of its kind in the body holds or lies along any part of it. Where another does, the name says which stretch is its own.** This is read off the finished body, never off the other names. Today a stretch is said by its two ends.

**4. The shapes that only one of us found**
- *C's seam that runs partly along a member edge.* I missed it, and it looks right. Divided inside the member-edge part, one piece is that edge's piece and the other is the only `Seam`, bare. My principle covers it and my grouping did not. C's test does: both edges lie between faces that share a constituent on each side.
- *`Keeps`.* I hold it. C is right for a divider that is *new* to the piece, since its edges join the set. B's inserted notch is loud for that reason too. It is silent where the divider's edge was *already* in the set:
  - A prong in the upper half keeps {left, top, right, `c`}, with `c` the rim of a hole inside it.
  - Slide the hole near the corner of the right edge and the cutting plane: centre at distance `a` from both, radius between `a` and `a√2`. The circle crosses both lines and leaves the corner itself.
  - The large piece still keeps {left, top, right, `c`}. The corner piece keeps {right, `c`}.
  - It needs a second prong in that half, or the piece is bare before and the division is loud.
  - The rule covers it: `right` and `c` are shared, so both state ends. C's idea of replacing `Keeps` by the plane as a shared wall would cover it too, and may be neater. Either way `Keeps` belongs in the class row and not in a later follow-up.
- *B's holder that meets no divider.* Its base already differs from its siblings' (`name_held_faces` refuses otherwise), but it can overlap theirs. The principle applies. I have no shape that reaches it, so it wants a probe.

**5. Does C's argument close the gap?** Nearly, for upstream edits. It does not for edits of the operation's own tools.
- *Upstream edits.* C's step "`W` was one of P's walls" needs the obstacle to have divided F before. Where it is newly dividing, P1 or another part of P borders it. If P1 does, P1 cites a new wall and the name changes. That repairs the step, with one hole left: P1's wall on the new divider may be a wall that P *already cited* through another obstacle (one tool face that meets F in two separate places). P1's set is then unchanged, and P2 may touch only the new divider's other walls. That would be silent. It is contrived, and I have not built a full example.
- *Edits of the tools themselves.* C sets these aside: if one piece alone still meets every wall named, the name holds. I accept that as the meaning of the name. It is a limit to state and not a proof. My original gap was of this kind.
- So tell Ev that the rule catches a division wherever the parts still share anything the name cites, and that one narrow case beyond that is known. Do not say "every division is heard". The edit oracle is the check.

**6. Recommendation now**
- Ends on shared walls and shared `Keeps` edges, bare where the piece has them alone. Seams and flush sets take `Ends` by C's body-level test. N1 stays.
- One P1 row for the class: the two reported shapes, the flush set, C's seam, the partly merged wall on a face, and `Keeps`.
- Show Ev "always state the ends" as the rival. Show the flag as an alternative that loses to the second notch.

| | confidence |
|---|---|
| Overlap is the cause, and the fix is in the names | sure |
| The flag alone misses a second division | sure (it follows from B's rule as written) |
| Ends where shared, over the flag | likely, close to sure |
| Ends where shared, over ends always | likely; the count of needless refusals under each could change it |
| `Keeps` is silent in the shape above | likely (not run) |
