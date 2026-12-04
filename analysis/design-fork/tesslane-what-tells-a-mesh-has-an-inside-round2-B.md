Reconciliation round 2, from B.

**Whole mesh or per solid: per solid stands, and one part of it is the owner's.**
- A and C anchor the read on check 10, "every point winds 0 or 1". `topo::entity::Solid`'s doc states that of a solid ("A solid: one piece of material ... so every point winds 0 or 1"), and `[topology.tiers]` asks embedding "of each solid against itself and never of two solids' faces". Their own anchor is per solid (sure on the text).
- A body of two overlapping solids winds 2 in the overlap and is a finished body ("a new interference finding ... never a refusal"). No whole-mesh form of check 10 exists to copy.
- C's objection to the stamp (a second record kept in step by hand): connectivity gives shells, not solids, and where two solids touch or overlap no nesting recovers them. A mesh is a snapshot that already names each patch's face.
- Does one STL of two solids lying on each other serve a reader that needs a solid's boundary? Each solid's part does. Whether the file as a whole does is a question about the file, not about an inside. A is right that this is Ev's. A whole-mesh read answers it "no" by accident; a per-solid read leaves it open to rule.
- **What moved me, against my own round 1.** DESIGN's "A solid is one piece of material" clause keeps `(bolt ⊔ plate) ∪ bead` as one solid whose faces lie on each other, held apart by a record. Operators refuse it today (`[open.self-contact]`). When that opens, a strict read inside one solid refuses a valid body at every δ, and the read will need the body's contact records. So "the body supplies only the grouping" is true today, not for good.

**Small ones.**
- **δ on the mesh:** yes (moved by C). A mesh is a function of (body, δ); the refusal then states a fact.
- **Shared corner after narrowing:** by coordinate. An STL file holds no indices, so its reader sees coordinates only. All three parts are read on the narrowed mesh welded by coordinate, inside each solid.
- **Tangent faces:** unsure. To leading order the verdict does not depend on δ: for two tangent circles the meshes cross when the inner arc's angular step is under the outer's. Sagitta sizing gives the opposite, so no crossing; a capped or rounded step could flip it, and then it crosses at every δ. So the refusal says a finer δ "may" separate them, as `OverusedSide` does, and a cusp that crosses at every δ is the join's defect to cure. Measure the suites' cusp bodies down the δ ladder.

## For Ev

**Recommendation (likely).** Decide "this mesh has an inside" on the mesh, exactly, one solid at a time. Stop reading volume signs. For each solid's part of the mesh:
1. **closed**: every edge has two triangles, wound oppositely;
2. **no crossing**: no two of its triangles meet except at an edge or corner they share;
3. **wound by depth**: each piece is wound outward at even depth, inward at odd.

Terms. Piece: triangles joined through shared edges. Depth: how many of the solid's other pieces enclose a piece. δ: the chordal tolerance the mesh was made at.

The read uses no ε, no body and no shell's role. `tessellate` stamps each patch with its solid and the mesh with its δ. The `stl` crate narrows a mesh to the f32 coordinates a file holds, reads the three parts on those, and mints the type its writers take. `tessellate` does not call it. `stl::solid_boundary(body, mesh, δ)` and the per-shell sign check go. Python is covered with no body kept.

**Premise check.**
- Whether a mesh has an inside is a fact about the mesh (sure). A cavity's sign follows from its depth, so no role is needed.
- The accepted sentence ("has that shell's sign") passes the hollow rod's inside-out mesh at δ 0.1: outer +2.83, cavity −2.94, both right, the cavity's corners at radius 0.99 outside the octagon's flats at 0.92 (sure). The PR's rule refuses it by calling the cavity the outer shell.
- No sign read works. At δ 0.03 the rod's whole volume is +0.097, admesh reverses nothing, and the cavity still stands 0.015 outside the outer mesh (likely; arithmetic, not measured).
- This is not the only valid body that will not export at a δ: `TessellateError::OverusedSide` refuses a finished body at a δ today (likely).

**Why per solid.** The kernel says "winds 0 or 1" of a solid, and asks embedding of each solid against itself, never of two solids' faces. A finished body may hold solids that touch or overlap; a split's two halves share their cut face. A whole-mesh read would refuse such a body at every δ.

**For you to rule on.**
- **(i) One file, several solids.** May one STL hold solids whose meshes touch or overlap? The read passes each solid apart and says nothing between them, as the kernel does. Slicers may read such a file as non-manifold. If no: one file per solid, or a refusal between solids.
- **(ii) Admesh.** The read refuses meshes admesh passes: ones that cross with a positive total. A count across the suites is owed first.

**Left possible.** A solid that touches itself by a recorded contact would refuse at every δ. Operators refuse such a body today; when `[open.self-contact]` is answered, this read needs the body's records. Two faces tangent along an edge may cross at every δ (unsure, to be measured). `Mesh`'s fields are public, so a hand-built mesh can lie about its solids.

**A refusal says:** "at δ = d, in this solid, a triangle of face F meets one of face G near p", or "this piece is wound against its depth"; then "faces closer together than δ do this; a finer δ may separate them". Faces go to Python by patch index.

**Your reservation.** What refuses is a δ for a body. A door that holds the body can mesh finer until the read passes. That is sound only over this read: over a sign read it would stop at the δ 0.03 rod and write it. A later convenience, one loop.

**Ratified text I would change** (`crates/mesh/README.md`; agent-written in commit `21835d7f6ff`, approved in passing with a reservation).
- Promise paragraph, last sentence: "A reader that needs a solid's boundary asks whether each solid's mesh bounds a region (`[mesh.boundary]`)."
- The last bullet of `[mesh.winding]` goes, with the sentence this PR added. A new clause:

  > `[mesh.boundary]` **A solid's mesh bounds a region when it is closed, no two of its triangles meet but at an edge or corner they share, and each of its pieces is wound outward at even depth and inward at odd.** Each patch names its solid, and the mesh its δ. The read is exact, on the coordinates a file holds: no ε, no body, no shell's role. It is asked of each solid apart, as the kernel asks embedding. `tessellate` does not read it: a mesh within δ of a body thinner than δ may cross itself, and the viewer draws it. The STL writers take only a mesh that passed, and refuse typed, naming the two faces.

**Reversible:** yes. One read, one stamp, one type.
