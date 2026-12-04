## Round 3 (A)

**What I read.** `united_at_the_run` and its doc; `boolean::sectors::coincident_run`; `[open.self-contact]` and `[topology.tiers]` in `docs/DESIGN.md`.

**1. What the body is (likely; the gate's records were read, not built).**
- **The geometry.** A boss (r 0.3) is united over a through-hole (r 0.1) that touches the boss's rim from inside at the tip.
- **The section at the tip.** Along a run of short arcs on z = 0, four faces meet: the boss wall, the hole wall, the floor over the hole, and the plate's top. The material occupies two diagonal quadrants: above and inside the boss, and below and outside the hole. That is a keel, i.e. the solid touching itself along a line.
- **How tier 1 can hold it.** Tier 1 allows exactly two half-edges per edge. So the run must be two edges between one recorded vertex pair (`coincident_run` reads `contacts.vv()` and edges that "lie on each other within the band"). The mesh edge used four times is that vertex pair, because the run is shorter than one chord.
- **Admitted as.** Tiers 2 and 3′ plus the certificate ("SOUND"), with the doc saying "in one shell".
- **Conflict with `[open.self-contact]`.** That clause names exactly this case, "a slit or a keel along a line", and says such a solid "refuses typed at the gate" (Ev, PR 7068). So either the gate misses a self-contact it was meant to refuse, or the open question's text is stale. That is a question for `topo`, not this fork. I would file it against `topo`'s gate (unsure which side is wrong).
- **The mesh's own promise.** `tessellate` returns `Ok` on this mesh, yet the mesh README calls its result "a closed manifold". This mesh is closed but not manifold.

**2. What the agreed read says of its mesh.** Part 1 ("every edge has two triangles") fails at every δ, because the pinch belongs to the body and is not an artifact of chording. Part 2 fails too: wherever the run gets chord points, the two wedges touch off any shared corner. So at every δ the read refuses a body the kernel calls SOUND. Yet the mesh does wind every point 0 or 1 (the diagonal quadrants have 1 on one diagonal and 0 on the other), and every triangle has material on exactly one side. By the kernel's own definition (check 10), the mesh has an inside. Parts 1 and 2 were stand-ins for that definition, and they are stricter than it.

**3. Position: changed.** The read should state the definition itself, not manifoldness. The fact that a transversal crossing always forces a winding outside {0,1} (sure) means no separate crossing part is needed. Clause:

> `[mesh.boundary]` **A solid's mesh bounds a region when its triangles' oriented edges cancel, every point off it winds 0 or 1, and every triangle has winding 1 on its inner side and 0 on its outer.** Each patch names its solid, and the read is asked of each solid apart, as the kernel asks embedding. It is decided exactly on the coordinates written, with corners compared by coordinate. It reads no ε, no δ, no body and no shell's role. `tessellate` does not read it. The STL writers take only a mesh that passed it, and refuse typed, naming the two faces or the piece.

Each term at the run:
- **"Edges cancel"**: each mesh edge is used as often in each direction. This replaces "two triangles per edge". The run's edge has four uses and a balance of zero, so it passes; the row already asserts exactly this.
- **"Meet but at a shared edge or corner"**: no longer a condition. Two triangles may touch along a line or at a point. What they may not do is cross, which would wind some point −1 or 2, or lie on each other, which leaves the same winding on both sides of a triangle (a lamina, i.e. a zero-thickness sheet).
- **"Depth"**: no longer part of the clause. In the implementation it becomes the winding of the region on each side of a triangle, read once crossings are excluded. A pinch splits nothing that the winding cannot read.
- **Unchanged by this**: a sheet counted twice still refuses (lamina), two coincident same-way sheets still refuse (winding 2), and the δ 0.1 and δ 0.03 rods still refuse (their crossings wind −1).

`tessellate`'s promise in the README becomes "closed: every edge's uses cancel", not "a closed manifold".

**4. What goes to Ev.** One ruling is added and one is reworded.
- **Added.** "Should STL carry a solid that touches itself along a line?" Many STL readers want a 2-manifold, and admesh reports non-manifold edges. I lean yes: it is the body's true boundary, and refusing it at every δ is the case Ev's reservation objected to (likely).
- **Reworded.** The `[open.self-contact]` conflict is reported to Ev as a defect found, not put as a mesh ruling.

## For Ev: changed paragraphs only

**Recommendation (replaces the first paragraph and the three-part list).** Decide "this mesh has an inside" exactly, on the mesh, one solid at a time, using the kernel's own definition of a solid (check 10) and nothing stricter. A solid's mesh passes when three things hold:
1. **Its edges cancel.** Each mesh edge is used as often in each direction.
2. **It winds every point off it 0 or 1.** The winding number counts how many times the oriented mesh wraps a point: outside is 0, material is 1.
3. **Every triangle has material on exactly one side.** That side winds 1 and the other winds 0.

Triangles that cross always break part 2, and a sheet counted twice breaks part 3 (sure). A solid that touches itself along a line passes, as the kernel admits it. The rest of that paragraph stands: one stamp from the body, the coordinates as written, the writers take it by type, `tessellate` does not call it.

**New ruling, added under "For you to rule".**
- **(ii) A solid that touches itself along a line.** `sweep`'s boss-over-a-hole union is called SOUND. Its mesh has four triangles at the touching edge, at every δ. It has an inside, but it is not a 2-manifold, and some STL readers want one.
  - Options: write it (I lean this way, likely), or refuse it, which makes a valid body that never exports.
- **Found, not a ruling.** `[open.self-contact]` says such a solid refuses at the gate (your words on PR 7068), but this body passes. One of the two is wrong, and that belongs to `topo`.

**Text to change (one item added).** The README's promise "a closed manifold" becomes "closed: every edge's uses cancel", since `tessellate` already returns this mesh.
