## Round 3 (C)

**Read:** `united_at_the_run` and its doc; `docs/DESIGN.md` `[topology.tiers]` item 3 (the "coincidence" sentence, commit 4ab20dbc107) and `[open.self-contact]`; `topo::boolean::sectors::coincident_run`'s doc; `crates/topo/README.md`'s "Manifold solids only"; `mesh::validate::check_mesh`.

**1. What this body is in the kernel's terms (likely).**
- It is not one edge shared by four faces. topo is manifold only ("Non-manifold (radial-edge) topology is added only if …").
- It is two distinct edges with the same two end vertices. One is the boss's short arc, the other the hole's. They lie on each other within the band, and `coincident_run` admits the pair when each arc is at most a half-turn.
- Each edge bounds two faces: four faces in all. The solid therefore touches itself along a short line.
- The mesh lays each edge's chord between the same two vertex indices. The arc is far shorter than any practical δ, so it gets no interior chord point. Both edges become the one mesh edge (v0, v1): four triangles, balanced two each way.
- The text that admits it is tier 3's: "two edges leaving a vertex along one carrier … are not a tie but a **coincidence** … the at-rest gate reads its two material wedges as tier 3′ reads a touch's sides".
- Beside `[open.self-contact]` the two texts collide. That clause says a solid touching itself through a recorded contact "refuses typed at the gate", and reads two faces meeting "off any shared edge or vertex" as a crossing. Here the boss wall and the hole wall meet each other along the run, and they share only its two vertices. Yet the body is called SOUND.
- Either the coincidence clause is a deliberate exception that `[open.self-contact]` should name, or the gate admits something the open question says it refuses. That is the kernel's question and the owner's to rule on, not the mesh's. I did not trace which gate path admits it (unsure).

**2. What the agreed read says of its mesh.**
- At every δ where the run has no interior chord point, which is every practical δ: "not closed" (four triangles at an edge). It refuses a SOUND finished body at every δ it is likely meshed at.
- Below the arc's sagitta (about 1e-10), the two edges get separate chord points lying on each other within the band. Their triangles may then cross or overlap (unsure, unmeasured).
- Either way the refusal's "a finer δ separates them" is false. A finer δ does not help, and may hurt.

**3. My final state changes.**
- Parts 1–3 of the agreed read were stricter than the definition they stood for. The definition is check 10's: every point winds 0 or 1, and the mesh is the oriented boundary of the region that winds 1.
- That definition admits a line where a solid touches itself: an edge used four times, balanced, with no triangle crossing another.
- It still refuses a sheet counted twice. There the winding behind each triangle is 0, not 1, which answers the earlier objection that allowing touches would pass such a sheet.
- So "closed" becomes **balanced**: every edge is used as often in each direction.
- "No two triangles meet but at a shared edge or corner" becomes **no two triangles' interiors cross**. Meeting along an edge or corner is allowed, however many triangles share it.
- "Depth parity" becomes **each triangle winds 1 just behind and 0 just in front**. Depth parity remains a way to compute this where the pieces are separate, but it is not the definition: at a four-triangle edge the pieces are not separate.

Clause, as I would now write it:

> `[mesh.boundary]` **A solid's mesh bounds a region when it is the oriented boundary of the points it winds 1: every edge is used as often in each direction, no two triangles' interiors cross, and each triangle winds 1 just behind it and 0 just in front.** Each patch names its solid and the mesh names its δ. The read is exact, on the coordinates the file holds, corners matched by coordinate, per solid as the kernel asks embedding, with no ε and no shell's role. An edge used by more than two triangles is a place the solid touches itself, as tier 3's coincidence admits, and it passes. `tessellate` does not read it. The STL writers take only a mesh that passed, and refuse typed, naming the two faces and the point. Where the faces meet along a place the body itself touches, the refusal does not name a finer δ as the lever.

**4. What goes to the owner changes.**
- Ruling (i) is reworded and widened.
- One kernel question is added for the orchestrator to route.

## For Ev, changed paragraphs only

**Recommendation, item 1** now reads "**balanced**: every edge is used as often in each direction". Item 2 reads "**no crossing**: no two triangles' interiors cross". Item 3 reads "**inside behind**: each triangle winds 1 just behind it and 0 just in front".

**Terms, add:** a *touch* is a line where a solid meets itself between two distinct edges that lie on each other. Tier 3 admits it as a coincidence; its mesh has an edge used by four triangles.

**Premise, add (likely):** `sweep`'s short-arc union is a SOUND finished body that touches itself along a short run. Its mesh has an edge of four triangles at every practical δ. A read requiring two triangles per edge would refuse it at every δ, and "a finer δ" would be false there. The read above passes it, and still refuses a sheet counted twice (its winding behind is 0).

**What a refusal says, add:** where the crossing lies along a place the body itself touches, the refusal names the faces and the point, not δ.

**For you to rule on, (i) reworded:** a body whose solids touch or overlap, **or a solid that touches itself along a line**, is accepted by the kernel and by this read. Its STL then holds an edge of four triangles, or a region wrapped twice, which slicers call non-manifold. Should STL write such a body as it is, merge it, or refuse?

**For you to rule on, (iii) new (kernel side):** `[topology.tiers]` calls two edges lying on each other "a coincidence" the gate admits. `[open.self-contact]` says a solid touching itself refuses at the gate. The short-arc union passes the gate as SOUND. Is the coincidence an intended exception that the open question should name, or should the gate refuse it? The mesh read follows whichever you choose.

## For the orchestrator

- Measure the two short-arc rows down the δ ladder to the run's sagitta. When do the two edges get chord points, and do their triangles then cross?
- Check what admesh does with a balanced four-triangle edge.
- Find which gate path admits the run, to state ruling (iii) precisely.
