## Round 2 (A)

**The point: one read over the whole mesh, or one per solid. The argument for per solid is right, and it changes my final state** (sure on the tree, likely on the consequence). I checked it against the tree:
- `docs/DESIGN.md` `[topology.tiers]`: each solid's boundary of a finished body is certified as "embedded", meaning it meets itself only along its own edges. That certification is "asked of each solid against itself and never of two solids' faces".
- A solid that holds a recorded contact between two of its own cells refuses at the gate.
- Between solids, a touch is a contact record (tier 3′, the at-rest tier for bodies whose solids touch through distinct entities). Where material a door added overlaps another piece, that "is a new interference finding at that door, never a refusal".
- `pncad::export::export_document_step` names "a split's two halves" as a product.

So within one solid, embedding is a fact the kernel already guarantees. Across solids it is not, by design. A whole-mesh read would refuse a valid body at every δ. That is exactly the case Ev's reservation objects to, and my "nothing left possible" missed it. Allowing touches everywhere instead would pass a sheet counted twice. So the read must be scoped per solid.

The mesh alone cannot tell which pieces belong to one solid: a cavity is a separate piece, and overlapping solids make nesting ambiguous. So each patch must record its solid. `tessellate` copies that from `face.shell.solid` when it builds the mesh. That is not a second record kept in step by hand, because a mesh is an immutable function of (body, δ). An ordinal crosses into Python. I drop "the read needs nothing of the body". It needs one stored fact, no ε, no role and no certificate.

**What is Ev's to rule, not the design's: what an STL of a multi-solid body is.** STL has no notion of solids. If the solids overlap, the file winds some points 2, and readers then take the union (nonzero rule) or misfill. The choices:
- (a) one file whose region is the union of solids that each passed;
- (b) one file per solid;
- (c) refuse an overlap at STL, which brings "valid but won't export" back for a reason the user's own design created.

I lean (a). Each solid's mesh is honest, and the overlap is already the user's interference finding. Confidence: unsure. Measurement that bears on it: the multi-solid finished bodies in the tour and suites that touch or overlap.

**Small points, one line each:**
- **Does the mesh record its δ?** Yes, conceded. `[tolerance.chordal]` makes a mesh a function of (body, δ), and the refusal and Python then name the lever as a fact (likely).
- **"Shared corner" after f32 narrowing:** by coordinate, and closedness re-read by coordinate too. The file carries no indices and readers weld by coordinate. Two ids that narrow to one point are either a real shared corner or a touch that the read must refuse (likely). Measure how many suite meshes have such a pair.
- **Faces tangent along a shared edge (a cusp):**
  - Near the edge the two faces are closer than any δ, so triangles not adjacent to the edge can cross at every δ (unsure; nobody has measured).
  - If they do, the read truthfully refuses, and the defect is the mesher's: it would owe a cusp a strip that does not cross. The refusal names the two faces, and the cause is filed against `mesh`, not against the read.
  - Measure cusp bodies in the suites down the δ ladder.

**What moved me:** the scope argument above, and δ on the mesh. **What did not:** nothing else is still contested. Exact predicates, coordinates as written, a type minted by the stl crate, and no sign read are now common ground.

## For Ev

**Recommendation (likely):** decide "this mesh has an inside" exactly, on the mesh, one solid at a time, and stop reading volume signs. For each solid's part of the mesh, three things must hold:
1. **closed:** every edge has two triangles, wound oppositely.
2. **no crossing:** no two of that solid's triangles meet except at an edge or corner they share.
3. **wound by depth:** each piece is wound outward when an even number of the solid's other pieces enclose it, and inward when odd.

Together these mean the solid's mesh winds every point 0 or 1. That is the kernel's own definition of a solid (check 10), read on the mesh (sure, for closed meshes that do not cross).

- The read uses no ε, no δ, no shell role, and one fact from the body: which solid each patch belongs to. `tessellate` stamps that on the mesh, along with the δ the mesh was made at.
- It is decided on the f32 coordinates the STL file holds, with corners compared by coordinate.
- The STL writers take only a mesh that passed, by type, so Python's `to_stl_*` is covered with no body kept.
- `tessellate` does not call the read: the viewer meshes at δ 1e9 and needs no inside.
- The per-shell sign check and `stl::solid_boundary(body, mesh, δ)` go.

Terms:
- **δ:** the chordal tolerance the mesh is made at.
- **Piece:** a connected part of the mesh.
- **Depth:** how many other pieces of the same solid enclose a piece.
- **Winding number:** how many times the oriented mesh wraps a point. Outside is 0, material is 1.

**Premise (sure).** Shell roles are not needed, because depth gives them. They are not enough either. On the hollow rod (wall 0.01) at δ 0.1, the outer shell is +2.83 and the cavity −2.94, so every sign matches its role, yet the cavity's corners (radius 0.99) poke through the outer octagon's flats (radius 0.92). The accepted sentence ("each shell has that shell's sign") passes that mesh. The rule this PR added ("the largest shell is the outer one") refuses it for a false reason, and on a near-tie its verdict follows the order the shells are stored in.

**No sign read can work (likely, computed, to be measured).** At δ 0.03 the rod's total volume is +0.097, so admesh and every sign read pass it. But the outer ring's flats sit about 0.975 from the axis, so the cavity still crosses the outer wall.

**Why one solid at a time (sure).** The kernel certifies that each solid's own boundary does not cross itself, and never asks this between two solids. A finished body may hold solids that touch, like a split's two halves sharing their cut face, or that overlap, which is reported as a finding and never refused. A read over the whole mesh would refuse such bodies at every δ.

**For you to rule: an STL of a multi-solid body (unsure).** STL has no solids, so overlapping solids wind some points 2 in the file. Options:
- (a) one file, read per solid, which slicers take as the union;
- (b) one file per solid;
- (c) refuse overlaps at STL, which makes a valid body that won't export, for a reason your own design chose.

I lean (a).

**What a refusal says:** "at δ = d, in solid k, a triangle of face F crosses one of face G near point p (or: piece P is wound against its depth). Faces closer than δ do this; a finer δ separates them."

**Your reservation.** What is refused is a δ for a body, never the body itself. `tessellate` already refuses finished bodies at some δ (`OverusedSide`). I expect a fine enough δ to exist for every finished body, but no theorem states it (likely).
- The case to watch is two faces tangent along an edge: their meshes might cross at every δ (unsure, to be measured). If they do, the read is right to refuse, and the mesher owes those faces a way to mesh them that does not cross.
- A door that holds the body and tightens δ until the read passes can come later, as a loop over this read. It is sound only over this read: over a sign read it would stop at δ 0.03 and write a mesh that crosses itself.

**Text to change** (`crates/mesh/README.md`, written by agents in PR 7592, approved in passing with a reservation):
- The promise paragraph's last sentence becomes "A reader that needs a solid's boundary asks whether each solid's mesh bounds a region (`[mesh.boundary]`)."
- The last bullet of `[mesh.winding]`, and this PR's added sentence, are replaced by a new clause `[mesh.boundary]` stating the three-part read above:
  - exact, on the coordinates written;
  - per solid, as the kernel asks embedding;
  - the STL writers require it, by type;
  - `tessellate` does not read it.

**Alternatives:**
- **Per-shell signs with the body's roles:** passes the δ 0.1 rod. Reject (sure).
- **Whole-mesh crossing read:** refuses valid split or touching bodies at every δ. Reject (likely).
- **Per-solid sign read:** passes the δ 0.03 rod. Reject (likely).

**Reversible:** yes. It is one read, one stamp, and one type the writers take.
