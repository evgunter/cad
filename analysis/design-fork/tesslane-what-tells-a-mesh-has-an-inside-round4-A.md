## Round 4 (A)

**Verdict: allow the touch, as A and C do (likely). B's meeting rule should not be in the clause.**

- **What a reader of the file is owed.** An inside that is well defined: every point is either in or out, and every facet has material on exactly one side. A touch that does not cross gives exactly that. "No meeting except at shared corners" is manifoldness, and STL carries no topology a reader could check it against. Readers weld vertices by coordinate.
- **What the kernel calls valid.** Check 10 asks that every point wind 0 or 1, and it allows a solid to touch itself where the gate admits the touch. Example: two edges between one vertex pair, which `work/tesslie/two-coincident-edges-between-one-vertex-pair-mesh-non-manifold.md` calls "a legal pseudomanifold edge". The mesh read should not be stricter than the body it stands for.
- **What an exact decision on f32 coordinates makes of a touch.** Take two coincident curved edges chorded apart by less than ε. After narrowing, their chord points land in one of three states:
  - strictly apart: every rule passes;
  - exactly touching: B refuses;
  - crossing: the winding refuses.

  Under B, two files a single ulp (unit in the last place) apart get opposite verdicts on the same body, at every δ that happens to narrow that way. That is the rounding-dependent verdict this design set out to remove. Under A and C, the verdict changes only where the inside itself changes (sure).
- **B's counter-example** (two sheets cut along their shared line, winding 0, 1, 2, 1 around it) is refused by "winds 0 or 1", so B's meeting rule adds nothing there.
- **The T-junction case** (a corner of one triangle inside another's edge) is already refused by the balance condition when edges are compared by coordinate: one side has edge AB, the other has AC + CB, and they do not cancel. So it needs no meeting rule either.
- **What a refusal says.** Name the witness:
  - "faces F and G cross near p: points there wind 2 (or −1)"; or
  - "the triangle of face F near p has the same winding on both sides: a sheet counted twice"; or
  - "the edge p–q is used n times one way and m times the other".

  Each then adds that a finer δ separates faces closer than δ.
- **A against C.** C's "no two interiors cross" is implied by the winding condition (a transversal crossing always forces a winding outside {0,1}, sure). Stating it twice gives two descriptions of one fact to keep in step. In the code it can be the algorithm's first step without being part of the definition. I would sign A. C is equivalent, and I would not object to it.

**Clause I would sign:**

> `[mesh.boundary]` **A solid's part of a mesh bounds a region when, its corners compared by coordinate, each edge is used as often one way as the other, every point off it winds 0 or 1 about it, and each triangle winds 1 just behind it and 0 just in front.** This is check 10's definition, read on the mesh; triangles may meet along a line or at a point anywhere, as a solid may touch itself where the kernel admits it. Each patch names its solid, and the read is asked of each solid apart, as the kernel asks embedding. It is decided exactly on the coordinates the file holds and reads no ε, no δ, no body and no shell's role. `tessellate` does not read it. The STL writers take only a mesh that passed, and refuse typed, naming the faces and a point of the failure, or the unbalanced edge.

**`tessellate`'s stated promise.** I withdraw my round-3 change: `crates/mesh/README.md` has no "manifold". The "closed manifold" wording came from the brief, and I did not check it against the README. The README's promise (distance, and "returns any closed mesh that keeps the promise") stands, read as "closed: edges cancel". Docs elsewhere that say more than that are already tracked by the filed issue above:
- `tessellate`'s doc ("watertight");
- `check_mesh`'s doc ("the mesh of a solid", "a solid's boundary"), since `check_mesh` refuses a mesh that `tessellate` returns `Ok`.

Those docs should say "edges cancel" and leave "has an inside" to `[mesh.boundary]`.
