## 1. The clause

Signed, with one change, to the last bullet. As quoted it names δ in every refusal, which reads as "a finer δ is the lever". On the coincident run that is false: the faces meet in the body itself, and a finer δ only gives the two edges chord points of their own. I would write:

> - **The STL writers take only a mesh that passed**, by type, and refuse typed, naming δ, a point, its winding and the faces around it; they name a finer δ as the lever only where those faces do not meet in the body.

## 2. For Ev

**Recommendation (likely):** decide "this mesh has an inside" from the mesh alone, using `topo`'s own definition of a solid (every point winds 0 or 1), read exactly and per solid. The STL writers take only a mesh that passed, by type. Python is covered with no body kept. The per-shell sign check and `stl::solid_boundary(body, mesh, δ)` go. `tessellate` does not call the read.

**Terms.**
- **δ:** the chordal tolerance a mesh is made at. The mesh records it.
- **Winding of a point:** how many times the oriented mesh wraps it. Material is 1, outside is 0.
- **Balanced:** every edge is used as often in one direction as the other. This is what "closed" means here.
- **Touch:** a line or point where a solid meets itself, which tier 3 admits as a "coincidence".
- **Shell:** a closed piece of a solid's boundary, either its outside or a cavity's wall.

**The read.** For each solid's part of the mesh, three conditions hold:
1. it is balanced;
2. every point off the mesh winds 0 or 1;
3. along each triangle, the mesh winds 1 just behind and 0 just in front.

A crossing fails it, because some point winds 2 or −1. A sheet counted twice fails it, because it winds the same on both sides of its triangles. A touch passes. The read is exact on the f32 coordinates the file holds, with corners matched by coordinate as a file reader matches them. It reads no ε, no body and no shell role, only which solid each patch belongs to. (sure that the three conditions decide what they claim; likely that this is the right test)

**Premise check (sure, measured).** No fact about the body is needed, and no volume sign is enough.
- The hollow rod (wall 0.01) at δ 0.1: outer shell +2.83, cavity −2.94, so each shell has its role's sign. Yet the cavity pokes through the octagon. The accepted sentence ("has that shell's sign") passes this mesh. The PR refuses it for a false reason: it calls the cavity the outer shell.
- At δ 0.03 the whole volume is +0.0967, and every sign read passes, admesh included. 14 of the cavity's 16 corners lie outside the outer 14-gon, the worst by 0.0151.
- With a 64-sided cavity at radius 0.999, the signs pass from δ 0.01 down, and the cavity pokes through down to δ 0.002.

**Why per solid (likely).** The kernel asks embedding "of each solid against itself and never of two solids' faces" (`[topology.tiers]`). A finished body may hold solids that touch or overlap, such as a split's two halves sharing their cut face. A whole-mesh read would refuse such a body at every δ.

**Why touches pass (likely).** `sweep`'s short-arc union is a SOUND finished body: two edges lie on each other between one pair of vertices. Its mesh has an edge of four triangles at every practical δ. At fine δ the two edges get chord points of their own, and their triangles touch off any shared corner. A rule refusing touches would refuse this body at every δ, with "finer δ" as false advice.

**What a refusal says.** It gives δ, a point, its winding (2 or −1, or the wrong side of a triangle) and the faces around it. Where those faces do not meet in the body, it adds that a finer δ separates them.

**Your reservation** ("the only thing valid internally that won't export"). What refuses is a mesh at a δ, never a body.
- `tessellate` already refuses finished bodies at some δ (`OverusedSide`, "a different δ may clear it").
- For a finished body I expect some δ always passes (likely; no theorem).
- A door that refines δ until the read passes is a later convenience. It is sound only over this read: over a sign read it would stop at δ 0.03 and write the rod with its cavity through its wall.

**For you to rule on.**
- **(i)** Several solids that touch or overlap, or one solid that touches itself: the read passes them, as the kernel does. Their STL then holds an edge of four triangles or a region wrapped twice, which slicers call non-manifold. Should STL write such a body as it is, merge it, or refuse? I lean towards writing it as it is, since the file is honest about the body.
- **(ii)** The read refuses meshes admesh passes: ones that cross themselves while their total volume stays positive, such as the rod at δ 0.03. I lean towards accepting this, since those files mislead slicers.
- **(iii), found, not settled:** `[open.self-contact]` says a solid touching itself refuses at the gate, yet the short-arc union passes the gate as SOUND under tier 3's coincidence. Which gate path admits it, and whether it holds a contact record, is being read and will be filed on `topo`'s slate. The mesh read follows whichever way you rule.

**Left possible or unmeasured.**
- Two solids' meshes may cross each other, as the solids may.
- Faces tangent along an edge may cross at every δ. This is unmeasured; if they do, the cure belongs to the mesher.
- How often the read refuses across the suites and the tour has not yet been counted.

**Ratified text I would change**, in `crates/mesh/README.md`. Both passages were written by agents (commit 21835d7f6ff) and approved by you in passing with a reservation.
- The promise paragraph's last sentence changes, and the paragraph defines "closed" as balanced.
- `[mesh.winding]`'s last bullet goes, with this PR's added sentence ("the largest … is the outer one"), which was a decision, not an elaboration. A new clause `[mesh.boundary]` states the read above.
- `check_mesh`'s two-triangles-per-edge rule then becomes stricter than the promise, and either accepts balanced edges or is named as a separate test.

Everything here is reversible: one read, one solid label per patch, one δ on the mesh, and one type the writers take.
