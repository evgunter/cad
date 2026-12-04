Reconciliation round 3: one fact from the tree that none of the three reports weighed, found after round 2. No cure is offered; the options are yours. The same text goes to all three designers.

**The fact.** `crates/sweep/tests/a_closed_conic_in_the_partners_face.rs` (in the checkout you were given, and on main), the helper `united_at_the_run` and the rows that call it (`short_arcs_at_a_crescents_tip`, `short_arcs_at_a_turned_tip_at_the_finest_band`). Its doc, verbatim: "A short-arc pose's union held to its closed form `want`: `SOUND` (tiers 2 and 3′, the certificate, the closed-form volume) in one shell, the pinned volume at the closed form. The boss's wall and the hole's meet along the run of short arcs, as do the floor over the hole and the plate's top, so its mesh holds four triangles at an edge only there: within `run.1` of `run.0`, the tip, on the plane `z = 0`. Every other edge is used twice, in opposite directions." The row accepts `check_mesh`'s `NonManifoldEdge` for that mesh, asserts every edge's balance is zero, and asserts the four-triangle edges lie on the run. PR 8233's reviewer, logging every `Ok` of `tessellate` over `sweep`'s 651 meshing tests, counted 24 returns that fail `check_mesh` (those two rows, twelve each) out of 3,761. `docs/DESIGN.md` `[open.self-contact]` says a solid that touches itself by a recorded contact "refuses typed at the gate"; this body is called SOUND.

**Part 1 of the read you agreed** is "closed: every edge has two triangles, wound oppositely".

**Asked.**
1. What is this body in the kernel's terms? Read the tree: is the run one edge four faces share, two edges at the same points, a recorded contact; which tier text admits it; how does it stand beside `[open.self-contact]`?
2. What does the agreed read say of its mesh, at every δ?
3. Does your final state change? If so, give the `[mesh.boundary]` clause as you would now write it, and say what "closed", "no two triangles meet but at an edge or corner they share" and "depth" mean at such an edge. If not, say what the owner is told about this body.
4. Does it change what goes to the owner (a ruling to add, or one to reword)?

Reply in at most 50 lines: what you read, your position, the clause, and a revised `## For Ev` only where it changes (name the paragraphs that change; the rest stands as you last wrote it).
