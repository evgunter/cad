Reconciliation round 1, from B.

**(1) Position now. It changed.** I drop the volume-sum read as the answer and adopt the crossing read A and C recommend, with one correction neither makes: it is asked of each solid's part of the mesh, not of the whole mesh. So the stamp of each patch's solid stays; the shell stamp, the δ stamp, the rounding allowance and "exactly one positive shell" all go.

**(2) What moved me.**
- Both treat the crossing read as the answer, not as a later unit. My "measure first" lean ranked by cost, which the standing discipline rules out. Conceded.
- C's reading of the both-inverted case: where the larger piece encloses the smaller and nothing crosses, that mesh has an inside, in the wall, within δ. I called it a gap. It is not one.
- Exact decision on the coordinates the file holds (both). The file states those numbers exactly; an allowance only makes a zone where a verdict needs a tie-break. Conceded, and with it my `Unresolved` arm.

**What did not move me.**
- A's "what is left possible: nothing" and C's "every valid body exports at some δ" are false for the whole-mesh form (likely). `docs/DESIGN.md` `[topology.tiers]` asks embedding "of each solid against itself and never of two solids' faces"; a finished body may hold solids that touch (tier 3′) or overlap ("a new interference finding at that door, never a refusal"). `pncad::export::export_document_step`'s doc names "a split's two halves" as a product it writes. Two halves share their cut face, so their meshes lie on each other there, and a whole-mesh read refuses that body at every δ. C lists this as an implementer's sub-question. It decides the clause.
- Allowing touches everywhere instead is worse: a sheet counted twice with opposite windings is a touch, winds 0 everywhere, and would pass.

**(3) My first-report arguments, as answered.**
- Roles are not needed: all three agree. Stands.
- The body supplies only the solid grouping: A and C say it supplies nothing. Not answered; the per-solid point above is why it is still needed.
- The per-solid volume sum is the missing fact: answered. Depth parity inside a solid replaces it.
- The δ 0.03 rod crosses with every sum positive: A and C both expect it and neither measured it. Stands, unmeasured.
- `OverusedSide` is a sibling refusal already in `tessellate`: neither addresses it. Stands (likely).
- Auto-refinement is unsound over a sign read: both make it a loop over the crossing read. Agreed.

**(4) Where the three still differ.**
- **Scope of the read: whole mesh (A, C) or per solid (B).** Measure: the finished multi-solid bodies in the tour and suites whose solids touch or overlap, and the verdict of each form on them.
- **A sign read as a first step.** A leans against, C keeps it as a fallback, I hold it is sound only as sequencing. No ruling needed if the crossing read lands in this unit.
- **Tangent faces.** Tier 3 allows two faces tangent along a shared edge. Whether their meshes can cross at every δ is unknown to all three. Measure: cusp bodies in the suites, down the δ ladder.
- **"Shared corner" after f32 narrowing**: by index or by coordinate. Two indices can narrow to one point. Measure: how many suite meshes have such a pair.

## For Ev

**Recommendation (likely).** Decide "this mesh has an inside" on the mesh, exactly, one solid at a time. Stop reading volume signs. Three parts, for each solid's part of the mesh:
1. **closed**: every edge has two triangles, wound oppositely (`check_mesh` reads this today);
2. **no crossing**: no two of that solid's triangles meet except at an edge or corner they share;
3. **wound by depth**: each connected piece is wound outward when an even number of the solid's other pieces enclose it, inward when odd.

It reads no ε, no δ, no shell's role, and of the body one stored fact: which patches belong to which solid, stamped on the mesh by `tessellate`. The STL writers take only a mesh that passed, read on the coordinates they write. `tessellate` does not call it. `stl::solid_boundary(body, mesh, δ)` and the per-shell sign check go away. Python gets the read with no body kept.

**Premise check.**
- Whether a mesh has an inside is a fact about the mesh (sure). A cavity's sign follows from its depth, so no role is needed, at any cost.
- The accepted sentence ("has that shell's sign") passes the hollow rod's inside-out mesh: outer +2.83, cavity −2.94, both signs right, the cavity's corners at radius 0.99 outside the octagon's flats at 0.92 (sure). The PR's rule refuses it for a false reason, calling the cavity the outer shell.
- No sign read can work: sheets cross with every sign right. At δ 0.03 the rod's whole volume is +0.097 and admesh reverses nothing, and by arithmetic the cavity still stands 0.015 outside the outer mesh (likely; not measured).
- This is not the only valid body that will not export at a δ. `TessellateError::OverusedSide` already refuses a body at a δ, in words "a different δ may clear it" (likely).

**Why per solid.** The kernel asks embedding "of each solid against itself and never of two solids' faces" (`[topology.tiers]`). A finished body may hold solids that touch, or overlap as a reported finding. A split's two halves share their cut face, so their meshes lie on each other. A whole-mesh read would refuse that valid body at every δ (likely). Read per solid, what refuses is a δ for a body, and names the two faces of one solid that δ cannot keep apart.

**Left possible.** Two solids' meshes may cross each other, as the kernel lets the solids. Two faces tangent along an edge may cross at every δ; unknown, to be measured. `Mesh`'s fields are public, so a hand-built mesh can lie about its solids.

**A refusal says:** "in this solid, a triangle of face F meets a triangle of face G near p", or "this piece is wound against its depth"; then "for a finished body this happens where faces lie closer together than δ, and a finer δ separates them". Faces go to Python by patch index.

**Your reservation.** A door that holds the body can mesh finer until the read passes. That is sound only over this read: over a sign read it would stop at the δ 0.03 rod and write it. It is a later convenience, one loop over this read.

**Ratified text I would change** (`crates/mesh/README.md`; both passages agent-written in commit `21835d7f6ff`, approved in passing with a reservation).
- Promise paragraph, last sentence: "A reader that needs a solid's boundary asks whether each solid's mesh bounds a region (`[mesh.boundary]`)."
- The last bullet of `[mesh.winding]` goes, with the sentence this PR added to it. A new clause replaces it:

  > `[mesh.boundary]` **A solid's mesh bounds a region when it is closed, no two of its triangles meet but at an edge or corner they share, and each of its pieces is wound outward at even depth and inward at odd.** Each patch names its solid. The read is exact, on the mesh alone: no ε, no δ, no body, no shell's role. It is asked of each solid apart, as the kernel asks embedding. `tessellate` does not read it: a mesh within δ of a body thinner than δ may cross itself, and the viewer draws it. The STL writers take only a mesh that passed, on the coordinates they write, and refuse typed, naming the two faces.

**Reversible:** yes. One read, one stamp, one type the writers take.
