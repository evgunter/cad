## Reconciliation, round 1 (C)

**(1) Position now.** The decision has not changed; three details have. The read is still: from the mesh alone, decided exactly, closed + no two triangles crossing + each connected piece wound to match its nesting depth, which together mean "winds every point 0 or 1". The STL writers take only a mesh that passed it, and `tessellate` does not call it. What changed:
- **(a) The mesh carries its δ**, taken from the other sign-read report (the one that keeps a rounding allowance). The lever named in a refusal is then a fact of the mesh, not an argument nobody reads.
- **(b) A precedent for Ev's reservation**, from the same report: `OverusedSide` already refuses a finished body at a δ.
- **(c) The δ 0.03 rod becomes the worked example.** It is computed, not yet measured.

The writers' input stays a checked type minted from the f32 coordinates actually written. That gives the type-enforced form of the sign-read report and the "check what is written" point of the other mesh-only report.

**(2) What moved me, and what did not.**
- Moved me:
  - The δ 0.03 arithmetic. If the outer ring is a regular 14-gon, its flats sit at radius 0.975 and a cavity corner at 0.99 sticks 0.015 outside. If so, a finished body crosses itself at a δ someone would export at, while every sign read passes it, admesh included. That makes the crossing test the answer rather than an extra.
  - The point that `tessellate` may mint two position ids at the same coordinates. The crossing test must treat "same coordinates" the way it treats "same id", or prove it never happens.
  - `step-export`'s re-read of shell roles as a second "valid, won't export" case. That belongs in an issue.
- Did not move me:
  - **Stamping each patch with its shell and solid, and reading signs per solid.** Once crossings are read, the pieces and their roles follow from the mesh's own connectivity and nesting. The stamps would be a second record kept in step with the body by hand.
  - **Keeping a rounding allowance.** The file's coordinates are exact values. An allowance only creates a band where the verdict is "unresolved".
  - **Shipping the sign read now and measuring crossings first.** A necessary-only check at the export door says "has an inside" when it does not. The rod at δ 0.1 versus δ 0.03 shows that the sign read moves the failure to a finer δ without curing it.

**(3) My arguments the other reports answer.**
- **The body is not needed.** Both other reports agree. Settled.
- **The accepted sentence passes the δ 0.1 rod.** Both agree. Settled.
- **What a refusal says names faces or a point, never "the outer shell".** Both agree.
- **Ev's reservation dissolves because a mesh at a δ is refused, not a body.**
  - The other mesh-only report marks "a fine enough δ always exists" as unsure. I said likely. I lower mine to likely-but-unproven: it rests on faces of a finished body being separated by more than ε, which nothing states as a theorem.
  - The sign-read report adds `OverusedSide`. That strengthens the point.
- **Cost of the crossing test.** Not answered by either report. Both assume a spatial index makes it O(n log n), and so did I. It is still unmeasured.
- **Touching solids and open meshes from picks.** The other mesh-only report raises neither. The sign-read report says only that its read refuses two outer shells under one solid. Still open.

**(4) Where the three still differ.**
1. **Build the crossing test now, or ship a sign read and measure first.**
   - Both mesh-only reports, mine included: build it now. The sign-read report: measure first.
   - Settled by measuring the rod at δ 0.03: does any cavity corner lie outside the outer ring? Then count, over the tour and the suites at their export δ, the meshes that cross while every sign is right. If the rod crosses, the sign read already passes a finished body with no inside, and building now wins.
2. **Rounding allowance or exact predicates.**
   - Sign-read report: allowance. Both mesh-only reports: exact.
   - A ruling on meaning: does "has an inside" describe the file's coordinates as written, or must it survive moving them? A measurement does not settle it. Exact is needed anyway for the crossing test.
3. **Where the shell structure comes from.** Stamped onto the patches by `tessellate` (sign-read report), or derived from mesh connectivity (both mesh-only reports). This only matters if point 1 goes to the sign read.
4. **Read at the writer on narrowed coordinates, or a type the writers take.**
   - Mine combines them: the stl crate narrows, checks and mints the type. The other mesh-only report allows a type only if narrowing is shown harmless.
   - Settled by a ruling more than a measurement; both mesh-only reports accept the combined form.
5. **Whether the mesh carries δ.** Sign-read report and I: yes. The other mesh-only report: the refusal says only "a finer δ".
   - Small. Ruling: is δ part of what a mesh is? `[tolerance.chordal]` makes a mesh a function of (body, δ), which argues yes.

## For Ev (revised, in full)

**Recommendation (likely):** a mesh has an inside when it winds every point 0 or 1. That is the definition the kernel already uses for a solid (topo's check 10), read on the mesh alone. Build that read now and make the STL writers require it, so Python is covered too. Drop the per-shell sign read and the body-taking door.

**Terms:**
- **Winding number of a point:** how many times the oriented mesh wraps it, outward counted +1.
- **Piece:** a connected part of the mesh.
- **Depth:** how many other pieces enclose a piece.
- **Crossing:** two triangles meeting anywhere other than a shared edge or corner.

**The read**, decided exactly on the f32 coordinates the file holds, with no ε, no body and no rounding band:
1. the mesh is closed;
2. no two triangles cross;
3. each piece is wound outward at even depth and inward at odd depth.

For a closed mesh with no crossings, these three together are "winds 0 or 1" (sure).

`tessellate` does not call it: the viewer meshes every body at δ 1e9 and needs no inside. The mesh records the δ it was made at.

**Premise (sure):** no fact about the body is needed. Shell roles follow from depth. And roles are not enough anyway. On the hollow rod (wall 0.01) at δ 0.1, the outer shell is +2.83 and the cavity −2.94, so every sign matches its role, yet the cavity pokes through the outer octagon's flats.

**Why sign reads fail (likely, computed, to be measured):** at δ 0.03 the rod's whole volume is +0.097 and every sign read passes, admesh included. But the outer ring's flats sit about 0.975 from the axis and the cavity's corners at 0.99, so the mesh still crosses itself. Any read of signs moves the failure to a finer δ without curing it.

**What a refusal says:** "at δ = d, a triangle of face F crosses one of face G near point p (or: piece P is wound against its depth), so the mesh has no inside. Faces closer together than δ do this; a finer δ separates them."

**Your reservation:** what is refused is a δ for a body, not the body. `tessellate` already refuses finished bodies at some δ (`OverusedSide`, "a different δ may clear it"). A δ fine enough to pass should exist for every finished body, but no theorem states it (likely). A door that holds the body and refines δ until the read passes can come later, as a thin loop over this read.

**Accepted text to change** (`crates/mesh/README.md`, written by agents, PR 7592, approved in passing with a reservation):
- In the promise paragraph, "reads the sign of each shell" becomes "reads whether the mesh winds every point 0 or 1".
- The last bullet of `[mesh.winding]` is replaced by the read above, its exactness, the writers requiring it, and `tessellate` not calling it.
- This PR's added sentence ("the largest … is the outer one") is removed. It was a decision, not an elaboration.

**Alternatives:**
- **Per-shell signs with the body's roles** (the accepted text, taken literally). It passes the δ 0.1 rod. Reject (sure).
- **Per-solid sign read on stamped shells, crossings measured later.** Cheaper, but necessary only: it passes the δ 0.03 rod. Defensible only as an interim step if the crossing test proves too costly.

Both changes are reversible: each is one read at one door.
