Reconciliation round 3, from B.

**1. What the body is (read in the tree).**
- One solid, one shell, pinched along a line. A half-edge carries two faces, so four faces along the run are two edges between one vertex pair, not one edge of four (sure on the structure; likely for this row, which I read through its doc and `boolean::sectors::coincident_run`, not by walking the body).
- `work/tesslie/two-coincident-edges-between-one-vertex-pair-mesh-non-manifold.md` names the class: "a legal pseudomanifold edge, and 3′ passes it". Each edge chords to the one segment between the same two vertex ids, so the mesh has four triangles there. It lists the split's keel ring and two touching L-prisms as further witnesses.
- The tier text that admits it is `[topology.tiers]` tier 3: two edges leaving a vertex along one carrier are "a **coincidence**", whose "two material wedges" the gate reads "as tier 3′ reads a touch's sides".
- Beside `[open.self-contact]`: that clause refuses a solid whose faces meet "off any shared edge or vertex". Here they meet along edges through shared vertices, so the gate has cells to read. But the clause also names "a slit or a keel along a line", which is this shape. The two texts describe one thing two ways. I could not tell whether this body holds a contact record.

**2. What the agreed read says.** Part 1 refuses it at every δ: the run is far below any δ, so each edge is one chord and the four-triangle edge never goes away. For STL, one id per sheet would not help: the file holds coordinates only. So a body the gate calls SOUND never exports. My round-2 line "operators refuse such a body today" was wrong.

**3. My final state changes: parts 1 and 3 were written for a manifold and the kernel's solid is not one.**
- **Closed** was the wrong word for what a winding number needs. It needs every edge used as often one way as the other. The row asserts exactly that ("balance 0") beside the count of four.
- **Meet but at an edge or corner they share** stands, with "share" by coordinate. The four triangles on the run share that edge.
- **Depth** has no meaning across a pinch, and a shared edge can hide a crossing: two sheets cut along their line of intersection pass parts 1 and 2. So part 3 is stated as the winding itself, per triangle. Around a pinch the four sectors read 1, 0, 1, 0 and pass. Around a hidden crossing they read 0, 1, 2, 1 and a triangle has 2 behind it.
- With parts 1 and 2, part 3 is "winds 0 or 1 everywhere" (sure): every region off the mesh touches some triangle's side. On a mesh with two triangles per edge it is the depth rule.

> `[mesh.boundary]` **A solid's mesh bounds a region when every edge is used as often one way as the other, no two of its triangles meet but at an edge or corner they share, and the mesh winds 1 about a point just behind each triangle and 0 about a point just in front.** An edge may carry more than two triangles: a solid that touches itself along a line meshes so. Corners are the same where their coordinates are. Each patch names its solid, and the mesh its δ. The read is exact, on the coordinates a file holds: no ε, no body, no shell's role. It is asked of each solid apart, as the kernel asks embedding. `tessellate` does not read it: a mesh within δ of a body thinner than δ may cross itself, and the viewer draws it. The STL writers take only a mesh that passed, and refuse typed, naming the two faces.

**4. What goes to the owner.** Ruling (i) is reworded and widened; one line is added on the two texts. `## For Ev` changes in these paragraphs only; the rest stands as in round 2.

*Recommendation, the three parts and Terms, now:*
1. **balanced**: every edge is used as often one way as the other;
2. **no crossing**: no two of its triangles meet except at an edge or corner they share;
3. **faces outward**: the mesh winds 1 about a point just behind each triangle and 0 just in front.

Terms. Winding number of a point: how many times the oriented mesh wraps it; material is 1, outside is 0. "Piece" and "depth" are no longer used. δ: as before.

*Why not "two triangles per edge" (new, after "Why per solid").* A finished solid may touch itself along a line, as two edges through one pair of vertices (the boss over a hole tangent inside, the split's keel ring). Its mesh has four triangles on that line at every δ, two each way. It winds 0 or 1 everywhere, so it has an inside (sure). A read that demands two per edge refuses a valid body for good.

*For you to rule on, (i), now:* **A boundary that touches itself in the file.** The read passes a solid whose mesh has four triangles on a line of self-touch, and says nothing between two solids that touch or overlap, because the kernel calls both valid. Tools that demand two facets per edge read such a file as non-manifold. Rule: write it, or refuse with those words. I lean write (likely): the read answers "has an inside", and the file is true to the body.

*Left possible, first sentence, now:* A solid that touches itself over an area refuses in the kernel today (`TouchesItself`); if that opens, the read needs the body's records. A self-touch along a line or at a point passes.

*Ratified text I would change, added line:* `[open.self-contact]` names "a slit or a keel along a line" among what refuses at the gate, and the gate passes the keel ring and this boss. One of the two is stale; which is yours to say.

**For the orchestrator.**
- Part 3 costs one exact ray count per region off the mesh, carried across triangles by ±1. Not one per triangle.
- Two coincident curved edges long enough to get interior chord points would chord apart by less than ε, and an exact read would see crossings there. The mesher owes the same chord points to edges the kernel holds coincident. That is the tesslie row's "owed" answered for STL (coordinates decide, so ids do not matter) and widened. Measure whether any suite body has such a run.
- `tessellate`'s own census already counts two uses per chord and accepts these meshes; `check_mesh` stays the manifold definition and is no longer part 1.
- Not verified: that this row's body holds two edges and no contact record. A walk of the body's edges at the run settles it.
