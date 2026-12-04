## Round 4 (C)

**I now take A's clause.** It has no middle condition, and mine adds nothing that the other two conditions do not already decide.

**Why (sure).** A transversal crossing cannot pass the winding condition.
- Where two sheets cross, the winding numbers of the four surrounding regions step by ±1 across each sheet: w, w+a, w+a+b, w+b.
- If a = b, the regions span three values (w to w+2). If a = −b, they include both w+1 and w−1. Neither fits in {0, 1}.
- So my "no interiors cross" is implied by "winds 0 or 1". B's example (two sheets cut along their line of intersection, winding 0, 1, 2, 1) is refused by the winding condition too.
- What B's meeting rule adds is therefore only the refusal of touches.

**Why touches should pass.**
- **What the kernel calls valid.** Tier 3 admits two edges lying on each other as a coincidence. At a fine enough δ those edges get chord points of their own, chorded apart by less than ε, and their triangles then touch off any shared corner. B's rule would refuse a SOUND body (the filed class `work/tesslie/two-coincident-edges-…`) at fine δ, exactly where "a finer δ" is the advice. That is the false lever again.
- **What a reader of the file is owed.** STL holds no topology. A slicer or admesh reads which points are inside (winding) and which way each facet faces. A touch leaves both well defined. It is non-manifold in the file either way, the same as the four-triangle edge already accepted. Whether that output is acceptable is ruling (i), not a matter for this clause.
- **What an exact decision on f32 coordinates makes of a touch.**
  - The narrowing can turn a touch into a gap, which is fine, or into a hair-thin crossing.
  - The winding conditions see the crossing exactly (a region winding 2 or −1) and refuse it.
  - A touch that survives narrowing exactly passes, as it should. No meeting rule is needed to decide anything.
- **What a refusal says.** The read's witness is either a region winding 2 or −1, or a triangle whose inner or outer side winds wrong. The refusal names that triangle's face, the other face involved, and a point.
  - It names δ as the lever only where the two faces do not meet in the body itself.
  - Where they do meet (the coincident run), it says the body touches itself there and a finer δ may not clear it. That case goes to ruling (iii).

**Clause I would sign:**

> `[mesh.boundary]` **A solid's mesh bounds a region when its triangles' oriented edges cancel, every point off it winds 0 or 1, and every triangle winds 1 just behind it and 0 just in front.** This is check 10's definition read on the mesh. A crossing fails it (a region winds 2 or −1), and so does a sheet counted twice (its triangles wind 0 behind). A line or point where the solid touches itself, as tier 3's coincidence admits, passes, however many triangles meet there. Each patch names its solid, and the mesh names its δ. The read is exact, on the coordinates the file holds with corners matched by coordinate, and is asked of each solid apart, as the kernel asks embedding. It reads no ε and no shell's role. `tessellate` does not read it. The STL writers take only a mesh that passed, and refuse typed, naming the faces and a point. δ is named as the lever only where those faces do not meet in the body.

**The "closed manifold" phrase.** The README on main promises distance and says `tessellate` "returns any closed mesh that keeps the promise". It does not say manifold, so the report that quoted "a closed manifold" was wrong. What changes is one word's meaning:
- The README should define "closed" as "every edge used as often one way as the other". That is what `tessellate`'s own census accepts and what the coincident run produces.
- `check_mesh`'s two-triangles-per-edge rule (its `NonManifoldEdge` refusal) is then stricter than the promise. Either it accepts balanced edges, or its stricter test is named as a separate question nothing in export asks.
- No other part of `tessellate`'s promise changes.
