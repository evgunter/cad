**1. The clause: signed.** No words to change. The promise paragraph's added sentence on "closed" is signed too.

**2. Final section, replacing my earlier ones.**

## For Ev

**Recommendation (likely).** Decide "this mesh has an inside" on the mesh alone, exactly, one solid at a time, by the kernel's own definition of a solid: every point winds 0 or 1. Read no volume's sign and no shell's role. The STL writers take only a mesh that passed, by type, so Python is covered and no body is kept for it. `tessellate` does not read it. `stl::solid_boundary(body, mesh, δ)` and the per-shell sign check go.

**Terms.** δ: the chordal tolerance a mesh is made at. Winding of a point: how many times the oriented mesh wraps it; material is 1, outside is 0. Shell: one connected closed piece of a solid's boundary.

**The read**, for each solid's part of the mesh, on the f32 coordinates the file holds:
1. every edge is used as often one way as the other;
2. every point off the mesh winds 0 or 1;
3. along each triangle the mesh winds 1 just behind and 0 just in front.

**Premise check.**
- Whether a mesh has an inside is a fact about the mesh (sure). A cavity is where the winding drops back to 0, so no role is needed, and none of a role's costs (ε, a finished body, a certificate).
- The sentence you accepted ("has that shell's sign") passes the hollow rod's inside-out mesh at δ 0.1: outer +2.83, cavity −2.94, both signs right, the cavity's corners through the outer octagon's flats (sure). The PR's rule refuses it by calling the cavity the outer shell.
- No sign read can work (sure, measured). At δ 0.03 the rod's whole volume is +0.0967 and admesh reverses nothing, yet 14 of the cavity's 16 corners lie outside the outer mesh, the worst by 0.0151. With a 64-sided cavity at radius 0.999 the signs pass from δ 0.01 and the cavity pokes through down to δ 0.002.
- The body supplies one stored fact: which patches make one solid (sure). `tessellate` stamps it on the mesh, with the mesh's δ.

**Why each solid apart.** `topo` says "winds 0 or 1" of a solid, and asks embedding of each solid against itself, never of two solids' faces. A finished body may hold solids that touch or overlap; a split's two halves share their cut face. A whole-mesh read would refuse such a body at every δ (likely).

**Why not "two triangles per edge".** A finished solid may touch itself along a line, as two edges through one pair of vertices (a boss over a hole tangent inside; the split's keel ring). Its mesh has four triangles on that line at every δ, two each way, and winds 0 or 1 everywhere (sure). A two-per-edge rule would refuse that body for good.

**A refusal says** only what was measured: "at δ = d, in this solid, a point near p winds 2 (or −1); the triangles around it are of faces F and G", or "this triangle of face F winds the same on both sides: a sheet counted twice". Then: "faces closer together than δ do this; a finer δ may separate them". Faces reach Python by patch index.

**Your reservation.** What refuses is a δ for a body, never a body. That already exists: `TessellateError::OverusedSide` refuses a finished body at a δ, in words "a different δ may clear it" (likely). A door that holds the body can mesh finer until the read passes. That is sound only over this read: over a sign read it would stop at the δ 0.03 rod and write it. It is a later convenience, one loop.

**For you to rule on.**
- **(i) A boundary that touches itself in the file.** The read passes a solid with four triangles on a line of self-touch, and says nothing between two solids that touch or overlap, because the kernel calls both valid. Tools that demand two facets per edge call such a file non-manifold. Write it, or refuse in those words? I lean write (likely): the file is true to the body.
- **(ii) Admesh.** The read refuses meshes admesh passes: ones that cross with a positive total, the δ 0.03 rod among them. I lean that this is right (likely). A count across the suites is owed before you rule.
- **(iii) `[open.self-contact]`, as found, not settled.** It lists "a slit or a keel along a line" among what refuses at the gate. The gate passes the keel ring and the tangent boss. Which gate path admits them, and whether they hold a contact record, is being read now.

**Left possible, or unmeasured.**
- Two faces tangent along a shared edge may cross at every δ (unsure). The refusal says "may" for that reason.
- Two coincident curved edges long enough to get chord points of their own could chord apart by less than ε, and the exact read would then decide by noise. The mesher owes them the same points (likely; no witness yet).
- That every finished body passes at some δ has no theorem (likely).
- What the exact read costs on a large mesh is unmeasured.
- A solid touching itself over an area refuses in the kernel today; if that opens, this read needs the body's contact records.
- `Mesh`'s fields are public, so a hand-built mesh can lie about its solids.

**Ratified text I would change** (`crates/mesh/README.md`; both passages were agent-written in commit `21835d7f6ff` and approved in passing, with your reservation attached).
- Promise paragraph: "reads the sign of each shell" becomes a pointer to `[mesh.boundary]`, and "closed" gains its meaning: every edge used as often one way as the other. The page never said "manifold"; that was the problem statement's word.
- The last bullet of `[mesh.winding]` goes, with the sentence this PR added to it ("the largest … is the outer one"), which was a decision and not an elaboration.
- The new clause `[mesh.boundary]`, as it stands in this PR.

**Reversible:** yes. One read, one stamp, one type the writers take.
