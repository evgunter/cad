## Reconciliation, round 2 (C)

**Whole mesh or per solid: per solid. The other report's argument holds against the tree, and my final state changes (likely).**
- `docs/DESIGN.md` `[topology.tiers]`, tier 3′: a finished body's embedding is asked "of each solid against itself and never of two solids' faces".
- Solids from different pieces may touch, which is recorded, or overlap, which is "a new interference finding at that door, never a refusal".
- `pncad::export::export_document_step`'s doc names "a split's two halves" as one product.
- So a whole-mesh read would refuse a finished body at every δ. That is exactly the "valid but won't export" case you objected to, made worse. My first report wrongly left it as an implementer's sub-question.
- Allowing touches everywhere instead fails too. A sheet counted twice is a touch that winds 0 everywhere, and it would pass.

**What the per-solid read needs.** A label on each patch naming its solid. The mesh's connectivity cannot supply it:
- an outer shell and its cavity share no index;
- two solids "touch through distinct entities", so they share none either.

This label is the one fact taken from the body. It is stored data and costs no ε.

**One part is yours to rule on, not the design's.** Overlapping solids written as one STL leave a region the mesh wraps twice. Touching solids leave a non-manifold file. The kernel allows both, so the per-solid read passes them. The file-format question is: should STL export of a body with several solids write them as they are, merge them, or refuse? That is a ruling about the export product. The read cannot settle it, and nothing should be built until you rule.

**The small points.**
- **Does the mesh record its δ? Yes** (likely). A mesh is a function of the body and δ (`[tolerance.chordal]`). Python's `Mesh` has no other way to state the lever when it refuses.
- **A shared corner after f32 narrowing is matched by coordinate, not by index** (likely). STL holds no indices: every reader rebuilds corners by matching coordinates, and admesh does. So closedness and crossings are read on the narrowed, matched coordinates. Two distinct points of one solid that narrow to the same coordinate then read as a meeting. If that makes a crossing, the refusal says f32 cannot keep them apart, and δ is not the lever. That case should be very rare.
- **Faces tangent along a shared edge** (a cusp, which tier 3 allows within one solid).
  - The material thins to nothing at the edge, so for any δ there is a strip thinner than δ.
  - Curved faces' chords may cross there at every δ. This is unknown and unmeasured (unsure).
  - If they do, the read truthfully refuses with "faces F and G meet near p along their tangent edge". It must not then say "a finer δ separates them". The refusal gets its own arm with that wording.
  - The cure is the mesher's: lay the triangles beside a tangent edge so they do not cross. That would be a promise added to `tessellate` for cusps.
  - Measure cusp bodies in the suites down the δ ladder before building that cure.

**What moved me.** The other report's tree citations on the scope of the read, and its sheet-counted-twice argument against allowing touches. Nothing else in round 1 changes my position.

## For Ev

**Recommendation (likely).** Decide "this mesh has an inside" on the mesh alone, exactly, one solid at a time, and stop reading volume signs. For each solid's part of the mesh, the read asks three things:
1. **closed**: every edge has two triangles wound oppositely;
2. **no crossing**: no two of that solid's triangles meet except at an edge or corner they share;
3. **wound by depth**: each piece is wound outward when an even number of the solid's other pieces enclose it, and inward when the number is odd.

It reads no ε and no shell role. From the body it reads one stored fact, which patch belongs to which solid, written on the mesh by `tessellate`. The STL writers take only a mesh that passed, by type. The check runs on the f32 coordinates the file holds, with corners matched by coordinate as every STL reader matches them. Python is covered with no body kept. `tessellate` does not call the read: the viewer meshes every body at δ 1e9. `stl::solid_boundary` and the per-shell sign check go.

**Terms.**
- **δ**: the chordal tolerance; the mesh records the δ it was made at.
- **Piece**: a connected part of the mesh, one per shell.
- **Shell**: a closed piece of a solid's boundary, either its outside or a cavity's wall.
- **Winding number**: how many times the oriented mesh wraps a point. Items 1–3 together mean every point is wrapped 0 or 1 times, which is the kernel's own definition of a solid (topo's check 10).

**Premise (sure).** No shell role is needed: a cavity's sign follows from its depth.
- The accepted sentence ("has that shell's sign") passes the hollow rod (wall 0.01) at δ 0.1. There the outer shell is +2.83 and the cavity −2.94, both of the right sign, yet the cavity's corners at radius 0.99 stick out past the octagon's flats at 0.92.
- The PR refuses that mesh for a false reason: it calls the cavity the outer shell.
- No sign read can work. At δ 0.03 the whole volume is +0.097 and admesh accepts the file, yet the cavity still pokes through the outer wall (likely; computed, not measured).

**Why per solid (likely).** The kernel asks embedding of each solid against itself, never between two solids (`[topology.tiers]`). A finished body may hold solids that touch or overlap; a split's two halves share their cut face. A whole-mesh read would refuse such a body at every δ.

**What a refusal says.**
- "In this solid, a triangle of face F crosses one of face G near p. Faces closer together than δ do this, and a finer δ separates them."
- Or: "piece k is wound against its depth."
- Where F and G are tangent along their shared edge, the refusal says so and does not claim δ is the lever.

**Your reservation.** What refuses is a δ for a body, not the body. `tessellate` already does this (`OverusedSide`, "a different δ may clear it").
- For a finished body I expect a fine enough δ always passes. No theorem says so (likely).
- The exception may be faces tangent along an edge, which could cross at every δ (unsure, to be measured). If they do, the cure is the mesher's, not a laxer read.
- A door that refines δ until the read passes is a later convenience. It is sound only over this read: over a sign read it would stop at the δ 0.03 rod and write it.

**For you to rule on.**
- **(i) Several solids in one STL.** The read passes a body whose solids touch or overlap, as the kernel does. The file then has a region wrapped twice, or a non-manifold seam. Should STL write such a body as it is, merge it, or refuse?
- **(ii) Admesh.** Are you content that the read refuses meshes admesh passes, namely ones that cross themselves while their total volume is positive? A count across the suites is owed first.

**Ratified text I would change.** In `crates/mesh/README.md`: the promise paragraph's last sentence, and the last bullet of `[mesh.winding]` with the sentence this PR added ("the largest … is the outer one"). Both are agent-written (commit 21835d7f6ff) and you approved them in passing with a reservation. Replace them with a clause `[mesh.boundary]`:

> A solid's mesh bounds a region when it is closed, no two of its triangles meet but at an edge or corner they share, and each piece is wound outward at even depth and inward at odd. Each patch names its solid; the mesh names its δ. The read is exact, on the coordinates the file holds, per solid as the kernel asks embedding: no ε, no shell's role. `tessellate` does not read it. The STL writers take only a mesh that passed, and refuse typed, naming the two faces.

**Reversible:** yes. It is one read, one label per patch, and one type the writers take.
