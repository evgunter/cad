## For Ev

**Recommendation (likely):** stop reading signs, either per shell or for the whole mesh. A mesh has an inside when it is the boundary of a region, and that is a fact about the mesh alone. The test has three parts:
1. **closed**: every edge has two triangles. `check_mesh` already checks this.
2. **embedded**: no two triangles meet anywhere except at an edge or corner they share.
3. **every point off the mesh winds 0 or 1 about it.** The winding number counts how many times the surface wraps a point, with sign: 1 is inside, 0 is outside. This is the same definition the kernel already uses for a body (tier 3's check 10 and `topo::Solid`'s doc, "every point winds 0 or 1"), applied here to the mesh.

On the f64 positions, all three can be decided exactly with the kernel's existing exact arithmetic (`geom_core::exact`, Shewchuk-style expansions). The test reads no ε, no δ and no body. The STL writers run it on the coordinates they actually write, and refuse with a typed error when it fails. So every door gets it, Python's `Mesh.to_stl_*` included, and no body has to be carried to the writer.

**Premise check.** The question as asked ("what must a reader know about the body to say the mesh has an inside") assumes the body's shell roles are needed. They are not (likely).
- Under the rule the owner accepted ("each shell has that shell's sign", roles taken from the body), the hollow rod's inside-out mesh **passes**. Its outer octagon is +2.83 and its cavity is −2.94: each sign is correct. Its trouble is that the cavity's triangles stick out through the outer shell's flat sides. In the octagon the middle of each side is at radius cos 22.5° ≈ 0.92, and the cavity's corners are at 0.99. So the mesh crosses itself. (sure)
- Sign readings stand in for "doesn't cross itself", and they can't be made to work. Whatever role rule is used, two sheets can cross while every sign stays correct. The rule the PR built (the largest shell is the outer one) fails in both directions: it refuses the rod by misnaming the cavity as the outer shell, and it passes the cavity-larger-and-both-inverted mesh and the 2e-13 tie, where the verdict depends on the order the shells are stored in. (sure)
- The body adds nothing to "has an inside". The only thing it could add is "this is *that* body's boundary", and the δ distance promise already covers that. (likely)

**Ratified text I would change.** The bullet in `crates/mesh/README.md` `[mesh.winding]` ("The sign of a shell is read where a solid is needed"), and the promise sentence that points to it ("reads the sign of each shell"). Provenance: agents wrote this text after a design weighing (commit 21835d7f6ff). You approved it in passing ("ok sure, i think that works"), with a reservation about refusing at export. The sentence the PR added ("the largest volume … is the outer one") was never approved; it should go.

Replacement, as a new clause `[mesh.boundary]` with its own heading:
> **A mesh is a solid's boundary when it is closed, no two of its triangles meet but at a shared edge or corner, and every point off it winds 0 or 1 about it.** It is read from the mesh alone and exactly: no ε, no δ, no body. `tessellate` does not read it. A mesh within δ of a body thinner than δ may cross itself, and that is a correct answer to distance. The STL writers read it on the coordinates they write, and refuse typed, naming where the mesh crosses itself.

The promise paragraph's last sentence becomes "A reader that needs a solid's boundary reads whether the mesh bounds a region (`[mesh.boundary]`)."

**The three answers, each as a final state:**
- **A, mesh-only boundary read in the writers (recommended).**
  - It makes true that every STL file the kernel writes encloses a region that a slicer reads the same way everyone else does.
  - It catches everything review found: the rod; a sheet counted twice (two triangles lying on each other); both shells inverted; the near-tie, which is decided exactly, so the order shells are stored in can't matter; faces dropped (not closed).
  - What is left possible: nothing, as far as I can tell (likely).
  - Consequence: it refuses meshes that admesh passes, namely meshes that cross themselves but still have positive total volume. On the rod at δ 0.03 the outer polygon's flat sides sit at radius about 0.97, and the cavity's corners at 0.99 probably still stick out. If so, today's check and admesh pass that mesh, and this read refuses it. I think that refusal is right, but it is a change you should know about (likely, not measured).
  - The "no rounding allowance" concept disappears. Exact predicates leave nothing in doubt, so the "Unresolved" refusal goes too.
  - Reversible: yes. It is one read at the writer.
- **B, per-shell signs with the body's own roles.** This is the accepted text, built faithfully by reading roles through `topo`, which costs ε and a finished body. It passes the rod's inside-out mesh, which is the very case it was meant to stop. It needs a body at every door, so Python stays blind. Reject (sure).
- **C, sign of the whole mesh's volume.** Cheap, needs only the mesh, and it is roughly what admesh tests. It catches the rod at δ 0.1. It passes the larger cavity with both shells inverted, and it passes any crossing whose net volume is positive. It still needs a rounding allowance, which brings the near-tie back. Defensible only as a stopgap, and I lean against it.

**What a refusal says, truthfully.** "This mesh crosses itself: a triangle of face F meets a triangle of face G at point p." Or: "this closed piece of the mesh is wound inside out for its depth", where depth is how many other pieces of the mesh enclose it. Then: "a body thinner than δ meshes like this; a finer δ is the lever." It names triangle indices and a point, and those can be shown to a Python user. It does not name arena shell keys, and it does not falsely call a cavity "the outer shell".

**Your reservation** ("the only thing valid internally that won't export"). Under A, what is refused is a mesh, not a body. A body that is valid at rest has a mesh that bounds a region at a δ fine enough. I expect such a δ exists, but no theorem says so, and I have not proven it: unsure. A door that holds the body could pick that δ itself, by refining until the read passes. That stays the separate later decision you described. Under A it becomes a thin loop over the same read, because the read no longer needs anything beyond the mesh.

**What goes away:** `check_shell_signs`, `shell_volumes`, `ShellSignError`, the rounding helper, and `stl::solid_boundary` along with its `AtRestBody` parameter. Each of them answers a question nothing needs. The Python issue's three open sub-questions (a `Plain` versus `Held` body, the pick mesh, shell keys that can't cross into Python) dissolve. What remains is one refusal variant on `to_stl_*`.

## For the orchestrator

- **Assumed, not checked:**
  - `tessellate` never mints two position ids at the same coordinates where faces meet. If it does, the embedded test refuses where triangles touch at a corner that only looks shared. Check that the corner point of an edge's chord is shared by id.
  - No exact triangle–triangle intersection test exists yet. `geom_core::exact` has Shewchuk-style expansions and a filtered orient3d-like determinant, near the line "Filtered as Shewchuk's `orient3d`". Build the test from those and a bounding-volume hierarchy (BVH), at O(n log n).
  - Winding 0 or 1 on an embedded closed mesh comes down to one rule per connected piece: the sign of its volume must match the parity of its nesting depth. Nesting depth needs a point-in-piece test, which should be exact, with symbolic perturbation for degenerate rays.
- **f32 narrowing:** STL stores f32 (`crates/stl/src/lib.rs`, "The f32 narrowing…"). A claim about the file is a claim about the f32 coordinates. That is why I put the read in the writer, on the narrowed positions, rather than minting a checked-mesh type from the f64 mesh. The other way, a type the writers take, is fine if the narrowing is shown not to matter. It could matter for walls near 1e-7 relative to the coordinates.
- **Measurement owed before Ev rules, so he sees the consequence in numbers:**
  - how many meshes in the `mesh`, `stl`, sweep and tour suites the embedded read refuses that admesh passes, especially at-rest bodies;
  - the rod's δ ladder: at which δ the mesh stops crossing, compared with 0.03, where the whole volume is already positive.

  If at-rest bodies the tour exports today are refused, that is the headline.
- **Files to change under A:**
  - `crates/mesh/README.md`: the promise and the `[mesh.winding]` bullet → `[mesh.boundary]`;
  - `validate.rs`: the docs of `signed_volume` and `check_volume`, which point at `check_shell_signs`;
  - `crates/stl/src/lib.rs` "A solid's boundary";
  - `crates/stl/src/solid.rs`, removed;
  - the unit's "Built" section;
  - the pydoor issue, rewritten as wiring;
  - `reach_probes::geometry` and the bored-ball row, which assert `Inverted`.
- **Possible defect, off the question, not verified:** `check_volume`'s bound `δ·area` is also not first-order where faces are tangent at an edge. That is low priority.
- **Brief:** accurate. I read no `analysis/` branch and no PR thread. `git log --all` was refused by the permission system, so provenance comes from the current branch's history only.
