## For Ev

**Recommendation (likely):** decide "the mesh has an inside" from the mesh alone. The test is that the mesh winds every point 0 or 1, which is the same thing the kernel already asks of a solid (topo's check 10). Drop the per-shell sign read against the body. Put the check in front of the STL writers, so every STL export goes through it, Python's included, and no body or δ is needed to ask it. `tessellate` still does not call it.

Terms:
- **Winding number of a point**: how many times the closed, oriented mesh wraps around that point, counted +1 for outward and −1 for inward. A solid's boundary winds every point 0 (outside) or 1 (material).
- **Piece**: a connected component of the mesh, meaning triangles joined by shared edges.
- **Crossing**: two triangles that meet anywhere other than a vertex or edge they share.
- **Depth of a piece**: how many other pieces enclose it.

**Premise check (sure).** The brief asks which facts about the body a reader needs. It needs none. Whether a mesh has an inside is a property of the mesh: its winding numbers. The body's shell roles were brought in because a cavity's shell is rightly negative. But a cavity's sign follows from the mesh itself, from how deep its piece sits inside the others. The rest of what the brief asks follows from this:
- A role read costs ε, a finished body and a volume certificate (`topo::props::classify_shells`). That cost buys a fact the question does not need.
- The roles are also not enough. On the hollow rod at δ 0.1, each shell has the sign its role owes: the outer octagon is +2.83 and the cavity is −2.94. Yet the cavity's 16-gon, circumradius 0.99, pokes through the octagon's flats, which sit 0.924 from the axis. The points in those slivers wind −1. The accepted sentence ("has that shell's sign"), with the body's roles, **passes a mesh with no inside**. What the PR built instead (largest piece is the outer one) refuses that mesh for a false reason: it calls the cavity the outer shell. Its verdict on a near-tie also depends on the order the body stores its shells in. Neither form is right, because per-shell sign is necessary for an inside but not sufficient.

**The decided text, as a final state** (replacing the last bullet of `[mesh.winding]` and the promise paragraph's last sentence):
- "A mesh bounds a solid where it winds every point 0 or 1. A reader that needs a solid's boundary asks that of the mesh."
- One public check in `mesh::validate`, decided exactly, with no allowance, on the positions as they will be written. It requires three things:
  1. the mesh is closed (`check_mesh`);
  2. no two triangles cross;
  3. each piece is wound positive when its depth is even and negative when its depth is odd.
- For a closed mesh with no crossings, (3) is equivalent to "winds 0 or 1" (sure: the standard result for surfaces that do not intersect).
- It reads no ε, no δ and no body. The roles are derived from the mesh, as topo derives them from orientation and stores none.
- STL writers take only a mesh that passed it. They refuse with a typed error naming what failed: the two faces whose triangles cross and a point of the crossing, or the piece wound against its depth.
- `tessellate` does not call it. The viewer meshes every body at δ = 1e9 and needs no inside.

**What a refusal says, truthfully:** "at the δ this mesh was made at, faces F and G meet each other near point p, so the mesh has no inside; a finer δ separates them."
- For a body that has passed the kernel's checks, the faces do not intersect, so every crossing is an artifact of the chords. A small enough δ removes it (likely; this assumes features above ε, which the kernel's validity checks guarantee).
- So what refuses is a mesh at a δ, never a body. This answers your reservation that a valid body won't export. Every valid body exports at some δ, and the refusal says which faces need a finer one.
- Auto-refining δ until the check passes would be a later convenience on top of this check. It is not needed now.

**Accepted text I would change** (PR 7592: agent-written text you approved in passing, with a reservation, so it carries little weight):
- "reads the sign of each shell" becomes "winds every point 0 or 1".
- "takes the body … has that shell's sign" becomes "takes the mesh … closed, no crossing, sign by depth".
- "resolved above the rounding of its own sum" becomes "decided exactly on the positions as written". The file holds those positions exactly. A rounding band only creates a zone where the answer depends on shell order.
- "The export path calls it" becomes "the STL writers take only a mesh that passed it".
- The sentence this PR added ("the largest … is the outer one") goes. It is a new design rule, not an elaboration.

**Worked cases under the recommendation:**
- **Hollow rod at δ 0.1:** refused as a crossing between the outer cylinder face and a cavity side face. True, and it names the lever. (sure)
- **Both shells inverted, the cavity's mesh the larger and enclosing the outer one, no crossings:** passes, with the outer shell's mesh reading as the cavity. The mesh's inside is the wall between the two surfaces, which is where the material is, within δ. That is a correct mesh at that δ. If the cavity's mesh does not enclose the outer one, the check refuses. (likely)
- **Hollow cube within 2e-13:** passes or refuses on the exact positions. It no longer depends on shell order. (sure)
- **Mesh with faces dropped:** refused as not closed. (sure)
- **Admesh:** every mesh the check passes has positive total volume, so admesh's orientation fix leaves it alone. Admesh reverses everything when the total volume is negative (likely). The check refuses some meshes admesh accepts: self-crossing ones with positive total volume. That is intended, because slicers mis-fill those.

**Options weighed:**
- **A: winds 0 or 1, from the mesh alone, at the STL writer** (recommended).
  - Pros: sufficient as well as necessary; needs no body; Python is covered with no extra wiring; the roles are derived, not stored.
  - Cons: needs an exact triangle–triangle crossing test with a spatial index, which costs more than a sum (likely still cheap at export).
  - Reversible: yes.
- **B: per-shell sign, roles read from the body** (the accepted text, taken literally).
  - Pros: none that A lacks.
  - Cons: needs a finished body, ε and a certificate; Python cannot ask it; and it still passes the hollow rod.
  - Reject. (sure)
- **C: total signed volume positive** (admesh's own test).
  - Pros: from the mesh alone, trivial to compute, matches the nightly admesh gate exactly.
  - Cons: necessary only; it passes self-crossing meshes whose crossing regions wind −1.
  - The fallback if A's crossing test is judged too costly. A stays better.
- **D: the PR as built.**
  - Cons: misnames the outer shell, depends on shell order, never checks closedness, needs a body Python lacks.
  - Reject. (sure)

## For the orchestrator

**Checked in the tree:**
- topo's `Solid` doc defines a solid by "every point winds 0 or 1 (check 10)". That is the anchor for A.
- `[tolerance.chordal]` names STL's f32 narrowing as part of the promise. So "the positions as written" means the f32-narrowed ones. Recommend the check run on the narrowed coordinates (f32 values are exact f64 values, so exact f64 tests apply).
- `geom_core::exact` has an expansion type (`add`, `times`, `dot`), enough for an exact orient3d and an exact volume sign.
- Provenance: the `[mesh.winding]` bullet comes from commit 21835d7f6ff (PR 7592, agent text). The "winds 0 or 1" line in topo's `Solid` doc comes from 22ac8a1ea7f; I did not trace who ratified it.

**Assumed and not measured:**
- That admesh reverses everything when the total volume is negative.
- What a crossing test with a spatial index costs on the suites.
- That no at-rest body is refused at every δ (it follows from faces not intersecting plus features above ε).
- Whether the hollow rod still crosses at δ 0.03: it depends on whether the outer polygon's vertices line up with the cavity's. Measure the rod across the δ ladder under A.

**Sub-questions for the implementer, not for Ev unless they bite:**
- **Two solids of one body that only touch** (topo allows them). Their meshes may meet outside shared indices, or `check_mesh` may already refuse an edge used four times. Decide whether such a touch counts as a crossing. Measure whether any tour or suite body has one.
- **The writers would now refuse open meshes.** `NodePick.mesh` (`pncad::export::pick_mesh_in_space`) reaches the writer from Python. Check whether any caller writes an open surface to STL. I assumed none does.
- **Shape of the checked mesh.** Suggest a newtype the stl crate mints by narrowing and checking, which the writers take. That makes an unchecked write impossible to express.
- **Python errors.** The refusal names faces by arena key, which cannot cross to Python. Python needs a `StlRefusal` arm whose payload is the point and the faces as Python face handles if those exist; the pydoor issue lists the census rows. Three of that issue's design questions go away: Plain versus Held body, keeping the body, keeping δ.

**Defects to fix alongside, or file:**
- `check_shell_signs`' doc claims the order rule refuses exactly what it should.
- `stl::solid_boundary`'s doc says "each shell of the body has an inside in it".
- Python's `Mesh.triangles` doc says outward winding makes the volume positive (already noted in the pydoor issue).
- `check_shell_signs` never calls `check_mesh`, though its doc requires a closed mesh.
- The unit's rows `split_rulings::a_walked_face_whose_neighbour_holds_both_rims_shares_no_edge` and `reach_probes::geometry_enclosing` need re-pinning to the new refusal.

**Process:** the sentence this PR added to the README is a design choice (a rule for deciding roles), not an elaboration. Under CLAUDE.md it waits for Ev. Recommendation A replaces it anyway.
