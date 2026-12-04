## 1. The clause

Signed, with one change. In the last bullet, after "naming δ, a point, its winding and the faces around it", add: "or an edge used more often one way than the other". The reason: that is the one failure that has no point and no winding to name. The balance condition is what catches it (a corner of one triangle lying on another's edge, compared by coordinate). Without this, the refusal's contents would not cover all three conditions.

## 2. For Ev

**Recommendation (likely):** decide "this mesh has an inside" exactly, on the mesh, one solid at a time, using `topo`'s own definition of a solid (check 10). Stop reading volume signs. A solid's part of the mesh passes when three things hold:
1. **Its edges cancel.** Each edge is used as often one way as the other.
2. **It winds 0 or 1.** Every point off the mesh has winding 0 or 1.
3. **Every triangle has material on exactly one side.** Along each triangle, the winding is 1 just behind it and 0 just in front.

The **winding** of a point is how many times the oriented mesh wraps it: material is 1, outside is 0.

Who does what:
- `tessellate` stamps each patch with its solid, and the mesh with its δ (the chordal tolerance).
- The read takes the mesh alone. It decides exactly, on the f32 coordinates the STL file holds, and matches corners by coordinate.
- The STL writers accept only a mesh that passed, enforced by type. So Python's `to_stl_*` is covered with no body kept.
- `tessellate` and the viewer do not call the read.
- The per-shell sign check and `stl::solid_boundary(body, mesh, δ)` go.

**Premise check (sure, measured).** Whether a mesh has an inside is a property of the mesh. Neither a shell's role nor any volume sign decides it.
- **Hollow rod, δ 0.1** (radius 1, a 16-sided cavity at 0.99, wall 0.01). The outer shell is +2.83 and the cavity −2.94, so every sign matches its role, yet the cavity pokes through the outer octagon.
  - The accepted sentence ("each shell has that shell's sign") passes this mesh.
  - This PR's rule ("the largest shell is the outer one") refuses it for a false reason. On a near-tie, that rule's verdict follows the order the shells are stored in.
- **The same rod, δ 0.03.** The total volume is +0.0967, every sign read passes, and so does admesh. But 14 of the cavity's 16 corners lie outside the outer 14-gon, by up to 0.0151.
- **A 64-sided cavity at 0.999.** The signs pass from δ 0.01 down, and the cavity still pokes through down to δ 0.002.

Any sign read moves the failure to a finer δ without curing it.

**What the read catches (sure):**
- A crossing, because some point winds 2 or −1.
- A sheet counted twice, because its two sides wind the same.
- Dropped faces, because the edges no longer cancel.
- A near-tie between two shells, decided exactly, so storage order no longer matters.

**What it passes (sure):** a solid that touches itself along a line or at a point. `sweep`'s boss united over a hole meets itself along a run of short arcs: two edges between one vertex pair, four triangles at one mesh edge, at every δ. The kernel calls that body SOUND. Its mesh has an inside, and the read passes it.

**Why one solid at a time (sure).** The kernel asks whether a boundary meets itself only of each solid against itself, never between two solids. A finished body may hold solids that touch (a split's two halves) or overlap (reported as a finding, never refused). A read over the whole mesh would refuse those bodies at every δ.

**What a refusal says.** For example: "at δ = d, near point p, the mesh winds 2: faces F and G cross." Or: "the triangle of face F near p has the same winding on both sides." Or: "edge p–q is used unevenly." Each adds: "faces closer together than δ mesh so; a finer δ separates them."

**Your reservation (likely).** You worried about a valid body that won't export. What is refused is a δ for a body, never the body itself, and `tessellate` already refuses finished bodies at some δ (`OverusedSide`). I expect every finished body to pass at a fine enough δ, but no theorem says so. A door that holds the body could tighten δ until the read passes. That can come later, as a loop over this read. It is sound only over this read: a loop over a sign read would stop at δ 0.03 and write the rod.

**For you to rule:**
- **(i) An STL of a body with several solids.** STL has no solids, so where solids overlap the file winds 2. The options are one file read per solid (slicers take the union), one file per solid, or refusing overlaps. I lean towards one file read per solid (unsure).
- **(ii) A solid that touches itself.** Its STL is not a 2-manifold, and some readers want one. The options are to write it or to refuse it, which would mean that body never exports. I lean towards writing it (likely).

**Found, not settled.** `[open.self-contact]` says a solid touching itself "along a line" refuses at the gate (your ruling on PR 7068), yet the boss-over-hole body passes as SOUND. Which gate path admits it, and whether it holds a contact record, is being read now and will be filed against `topo`.

**Left possible or unmeasured:**
- Faces tangent along an edge may cross at every δ. Unmeasured; if they do, the mesher owes them a fix.
- What the exact read costs at export. Unmeasured; a spatial index should make it about n log n.
- `Mesh`'s fields are public, so a hand-built mesh can name the wrong solids.

**Ratified text I would change** (`crates/mesh/README.md`). Agents wrote it in PR 7592, and you approved it in passing, with your reservation.
- The promise paragraph: "reads the sign of each shell" becomes "asks whether each solid's mesh bounds a region". It also gains: "closed is every edge used as often one way as the other".
- The last bullet of `[mesh.winding]` is replaced by a new clause, `[mesh.boundary]`, stating the read above.
- The sentence this PR added ("the largest … is the outer one") is removed. It was a design rule, not an elaboration.

**Reversible:** yes. The change is one read, one stamp, and one type the writers take.
