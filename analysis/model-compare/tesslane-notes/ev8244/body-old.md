**Three rulings. The first is the designers' recommendation (three designers, four rounds, agreed). The other two they leave to you.**

### 1. What says a mesh has an inside: the kernel's own definition of a solid, read exactly on the mesh, one solid at a time

This replaces the shell-sign check from PR 7592.

**Why this is back.** Building that check (PR 8233) and reviewing it produced a finished body it gets wrong: a rod (radius 1) with a 16-sided hole, wall 0.01 thick.
- At δ 0.1 the cavity's corners poke out through the outer wall's mesh, and each shell's volume still has the sign its role owes. The sentence you accepted ("has that shell's sign") passes that mesh.
- At δ 0.03 the total volume is positive too (+0.097), so any sign check passes, and the cavity still pokes through by 0.015 (measured).

**Recommended.** For each solid's part of the mesh, three exact facts:
1. every edge is used as often one way as the other;
2. every point off the mesh is wrapped by it 0 times (outside) or once (material);
3. every triangle has material just behind it and none just in front.

That is what `topo` already says of a solid ("every point winds 0 or 1"). Two sheets that cross fail 2. A sheet counted twice fails 3. The rod fails at δ 0.1 and at δ 0.03. It reads no ε, no body and no shell roles. The STL writers take only a mesh that passed, by type, so Python is covered. `tessellate` does not read it, so the viewer is untouched. PR 8233's sign check and its door go.

**Rejected.**
- Any read of a volume's sign: it passes the δ 0.03 rod.
- A read over the whole mesh at once: it would refuse a split's two halves, which share their cut face, at every δ.
- Asking for two triangles at every edge, or forbidding triangles to touch. This was the designers' first agreed answer, and this PR opened on it. Measured, it refuses ordinary finished bodies at fine δ for nothing wrong with them: narrowing to the f32 a binary STL holds brings two triangles of a test body to touch exactly along an edge, and brings points near a cone's apex onto one value. Both have material on one side of every triangle, and a finer δ would not clear either.

**Your reservation** (a body valid in the kernel that will not export). What is refused is a δ for a body, not the body, and `tessellate` already does that (`OverusedSide`). A door that meshes finer until the read passes can be added later; it is sound over this read and not over a sign read. Faces tangent along a shared line were the worry here. Three such bodies are measured from δ 1e9 down to 3e-4 (a slab with two tangent rods standing in it; a block with two tangent bores; a rod with a bore tangent to its wall from inside): none crosses at any δ, and each passes this read.

### 2. One STL holding several solids that touch or overlap

The kernel calls such bodies valid (a split's two halves; an overlap is a finding, never a refusal), and the read passes each solid apart and says nothing between them. The file then has a seam two solids share, or a region wrapped twice. Tools that demand two facets per edge call such a file non-manifold.
- **(a) Write it as it is.** The text in this PR says this. Two designers lean here, and the third leans here unsure.
- **(b) One file per solid.**
- **(c) Refuse at STL.** A valid body that will not export, for a reason the user's own design chose.

*One solid that touches itself along a line* was put beside this until 22:46Z today, and the designers' sections below still treat it as a valid body. It is not one by your own ruling: `[topology.tiers]` says a solid holding a recorded contact between two of its own cells refuses typed at the gate (PR 7068). That gate is `work/embedgate/the-at-rest-gate-certifies-embedding.md`, open and not built, which is why such bodies finish today. The read passes their mesh (one edge of four triangles), so it does not change whichever way `[open.self-contact]` is later answered, and admesh reports nothing wrong with those files.

### 3. The read refuses meshes admesh passes

That follows from 1: a mesh that crosses itself with a positive total, like the rod at δ 0.03. Two designers lean to accepting it.

**Counted** (2026-12-04, on PR 8233's head, by a prototype). 14,131 meshes: `mesh`'s suite 13,528, `stl`'s 500, the tour's 96, `demos/wild`'s 7.
- **The tour and `demos/wild`: nothing is refused.**
- **Nothing a sign check refuses passes the read.**
- **Finished bodies a sign check passes and the read in this PR refuses: two, both real crossings that a finer δ cures.** The thin-walled rod (δ 0.03; it passes at δ 0.01) and a pair of crossing rods at δ 0.5 (six triangle pairs through each other by up to 9e-4). admesh, run on the rod's file, reports nothing reversed and a volume of 0.0967.
- **The three tangent bodies of ruling 1 pass at every δ**, re-read to this PR's wording: one edge of four triangles each, balanced.
- **The five fine-δ meshes that the earlier, stricter wording refused only after narrowing to f32 all pass this wording.** Three are an exact touch along an edge, with material on one side of every triangle. Two are a cone 916 from the origin whose points near the apex land on one f32 value, leaving triangles with two corners at one point, whose edges cancel.
- **The read has to be taken on the file's coordinates, as the text says.** 134 finished meshes in `mesh`'s suite cross on their f64 positions and not on the f32 values a file holds. Recounted to this PR's wording (132 re-read): on f32 all pass. On f64, 82 are touches and pass, and 50 fail: fan triangles at an apex, a pole or a collapsed side that pass through each other by under half an f64 step. No δ cures those, and a file never holds them. Both writers hold the same f32 values (`crates/stl/src/ascii.rs:48`, `crates/stl/src/binary.rs:59`), so one count stands for both formats.
- **Narrowing to f32 can also make a crossing, in no finished body counted.** 17 meshes of unfinished bodies (split cone halves in `split_rulings`) cross only after narrowing, by 1e-7 to 6e-6. For such a mesh a finer δ would not help; the refusal's text promises only that it may.
- **Totals on f32, per solid**: `mesh` 65 refused of 13,528 (1 of a finished body, the crossing rods), `stl` 4 of 500 (the rod at four δ), the tour and `demos/wild` 0. No mesh has an edge used more often one way than the other.
- **Limits**: the touch verdicts rest on sampled windings, not on the exact read; `sweep`'s suite was not run under the read.
- **Cost**: about 5 µs a triangle in a release build (0.4 s on the tour's largest mesh, 79,000 triangles, which takes 3.9 s to tessellate).

---

**A correction** (22:46Z). Until then this body said that `[open.self-contact]` and tier 3's sentence on two edges along one carrier collide on a body the kernel calls sound, and each designer below says so too. They do not collide. `[topology.tiers]` already refuses such a solid at the gate; the gate is not built. Measured: the three tangent bodies each hold a contact record for the tangent line, and the gate as it stands finishes them. The facts are on `work/embedgate/log.md` for that unit. Nothing in the read rests on those bodies: the two f32 cases under ruling 1 are why triangles may touch.

**Text changed**: `crates/mesh/README.md`. The promise paragraph's last sentence, which also now says what "closed" means; the last bullet of `[mesh.winding]` goes; a new clause `[mesh.boundary]`. What it replaces was written by agents in PR 7592, which you approved with the reservation above.

**Evidence** (the rod's δ ladder, the self-touching body, what review found, what is unmeasured): `work/tesslane/log.md`, the 2026-12-04 entry. PR 8233 waits on this answer.

---

## The designers, each as written

Each designer's final `For Ev` section, unedited. "This PR" in them is PR 8233, where the question arose. Each was written before the correction above: where they call the self-touching boss or keel a valid finished body, and where they put it to you as a ruling, read the correction instead. Their counts are the ones known when they wrote; the counts under ruling 3 are later.

### Designer A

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

### Designer B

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

### Designer C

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

https://claude.ai/code/session_01BJC3B1cF4p5C8uaoTcK91p

---
_Generated by [Claude Code](https://claude.ai/code)_
