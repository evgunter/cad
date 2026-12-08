# Round 7 reply (fork 11: the rim-chord fold)

Nothing run. "Computed" is by hand from the cell's figures; "read" is the checkout or 7d–7f.

**1. The four folds are the lens again, of a side that is not a chord.**

- **Which triangle (computed; the lane did not name the corners).** At each end of the face, for each rim: the rim's second point P (u 81.2°, v 90°), the section curve's point S at the row beside the rim (u 23.8°, v 135°), and the first column's middle-row node N (u 65.1°, v 180°). That gives two ends times two rims, four folds on two nodes, which matches variant B's "then 2 middle-row nodes".
- **Why the side P–S exists.** Once the 12 nodes go, the corner where the rim meets the section curve has no lane point near it. The triangulation closes it with a triangle of boundary points alone: the corner vertex V (u 31.8°, v 90°), S and P. I computed that this corner triangle is outward at all three corners.
- **Why (P, S, N) folds.** Its free side P–S runs straight from one boundary point to another across 57° of azimuth. Seen down the axis it passes 0.843 from the axis, inside the tube's inner equator at 0.900. N is at 0.863 on that view, on the corner's side of the side. So N stands past P–S exactly as a node stands past a rim chord. The dot at P, where the normal is axial, is −0.018 (unnormalised); at S and N it is +0.041 and +0.081.
- **What N is, geometrically.** Seen down the axis, N lies inside the corner triangle, 0.096 below its plane. The surface there is already spanned by a triangle of given points.
- **Is it an artefact of the removals?** It is their consequence, not a mistake in them. The 12 nodes are rightly out. Without them the straight side between two boundary points becomes the widest "chord" on the face.
- **Why the centre cycles (computed).** The centre of (P, S, N) lands at about u 56.7°, v 135°, which is under the middle of the rim chord V–P (56.5°). It is in that chord's lens, is joined to it, folds, and is taken out. This is the lane's alternation.
- **A fold-free triangulation that keeps N exists** (computed): V joined to N, giving (V, S, N) and (V, N, P). Its dot at the rim is +0.016, nearly a tie. The triangulation does not choose it, and the lane has no means to ask for it.

**2. The rule is wider than signed: variant B.** MOVED.

- **The rule.** A folded triangle with exactly one corner the lane placed: that point is taken out for good. "Joins to a boundary chord" was the case where the two given corners are neighbours on the boundary.
- **Why it is true of the mesh, not only of this cell.**
  - The two boundary corners are given, and the lane cannot move them.
  - The straight side between them cuts off part of the face: between a chord and its arc, or between a longer side and the corner of boundary it spans. A triangle on that side must lie on the other side of it, and the lane's point does not.
  - Adding a point inside the triangle puts another point on the same wrong side. Here the added point also lands in a second lens.
  - Taking the lane's point out is the one change the lane can make, and it ends, because the points are finite.
- **Evidence.** One cell, measured: it meshes closed and outward in two rounds. The N = 5 face is the same under both variants. I would not claim more than `likely` beyond that.
- **Folds it leaves to the centre cure.** A fold with two or three lane corners. The pole fan of `a_pole_triangle_through_the_axis_is_a_fold_the_cure_meshes` is one: the pole and two lattice nodes (read). It is untouched.
- **A pole fold with two boundary corners that converges today.** It has its node taken out instead of gaining a centre.
  - Where the two corners are a chord (the edge-on meridian case) the signed text already did that.
  - The wider rule adds the folds whose two corners share no chord.
  - Whether each then meshes is not known. It is the measurement owed since round 1: the 12 faces that take fold rounds and the 72-cell pole map, before building.
  - If a cell that meshes today ends refused there, the rule is wrong for that fold and comes back to the designers.

**3. The text.** The second bullet's addition, as I would now sign it:

"A point the lane placed that the triangulation joins to two boundary points, in a triangle wound against the face, is taken out for good, and the face is triangulated again; no point is added for such a fold. The straight side between two boundary points cuts off the part of the face between it and the boundary, that side's lens: between a chord and its arc, or between a longer side and the corner it spans. The lens is inside the chart's polygon, and a triangle from the side to a point there is wound against the face. A triangle of boundary points alone that is wound against its face refuses typed, under its own variant: its chords are the cause, and δ is the lever."

**4. The chord pass and the refusal: no change.**

- **The chord pass.** On a plane, cylinder or cone the triangulation runs where the boundary is straight. Once the boundary does not cross itself, a side between two boundary points lies inside the polygon and no point stands past it. 7d confirms the read that keeps the torus off the list. 7f confirms the cut's example.
- **The refusal.** No fold of boundary points alone appeared in any cell. 7d's tie at a chord's end reads folded, which is the thin-tube refusal as predicted.
- **One note on 7f.** A hand split makes vertices, so each arc re-chords evenly (12 chords of 22.5° and 33.75°). The rule's cut adds chord points and leaves the rest, so its chords would be 15° to 40°. The body meshes either way. The frustum example in For Ev describes the rule, not the proxy.

## For Ev: the lines that change

- **Item 1 becomes:** "**A point the mesher placed that its triangulation joins to two boundary points, in a triangle that faces into the surface** (the thin torus) is taken out for good, and the face is triangulated again. No point is added. The straight side between two boundary points has a lens as a chord does. The chord is the case where the two points are neighbours."
- **Under "Measured", add:**
  - "On the traced thin torus, taking out only points joined to a rim chord does not mesh. Four folds remain, each a grid point past the straight side between a rim point and a point of the box's cut, and the old centre cure then alternates with the removals. Taking out the mesher's point of any inward triangle that has two boundary corners meshes the face closed and outward in two rounds, 14 points out. The N = 5 face meshes in one round, 2 points out."
  - "The frustum with its large rim split by hand at the three azimuths meshes closed."
  - "The read across a thick torus's half-tube is 'past' at every tube thickness, as computed. The three surfaces stay."
- **"Still being measured" becomes:** "Nothing that the decision waits on. Before building: the 12 faces that mesh today only after fold rounds, and the 72 pole cells. On those the rule now takes a point out where today's cure adds one, and whether each still meshes is not known."
- **Under "What it does to meshes", the first line becomes:** "A face that meshes today with no fold is untouched by item 1 (`sure`). A face that meshes today after fold rounds may change: 12 of 1,008 face meshings in the fast set, all sphere and cone faces."
- **The second text addition** is replaced by the sentence in answer 3.
- **Confidence, replace the item 1 line:** "Item 1 mends the traced torus face and the N = 5 face: measured, on those two. That it is right for every fold with one mesher-placed corner: `likely`."

## For the orchestrator

- **My identification of the four triangles is an inference** from the lane's description and my own arithmetic. One line from the lane naming the three corners of one of them would confirm it: I expect chart points near (81.2°, 90°), (23.8°, 135°), (65.1°, 180°).
- **My round 1 arithmetic was incomplete.** I checked that the middle row clears every rim chord and stopped there. It does not clear the corner's straight side.
- **The code's.** "Exactly one lane corner" is variant B's test as hacked. A centre-cure point is a lane point, so a later fold on it with two boundary corners takes it out for good; the face then ends on the fold budget. That is slow but not wrong.
- **Not read in 7e and still owed before building:** the certificate's margin after the drops at a δ that binds; other thin-tube bodies (tube 0.05 at 0.85, tube 0.1 at 0.55 and 0.8); suite cost.
