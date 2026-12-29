# A loft that ends at a single point

**What Ev asked** (in chat, 2026-12-29, while using the viewer): "another possible ux thing: can a loft go to a single point, rather than a loop?"

**Today it cannot.** Every section of a loft is a profile with at least one loop. An author who wants a pyramid, a cone off its axis, or a spike from any outline draws a tiny outline at the tip, which leaves a small flat there.

**What has to be decided:** what a loft that ends at a point *is*, for the kernel, for the document and for the author, and how an author writes it. The answer has to hold for the whole path: the viewer's Loft tool, the document and its Python door, the kernel's loft, names, and the finished body.

**What any answer has to say something about**, whether or not it is part of the design:
- how the point is written and placed, what may move it (a dimension, a mate, a parameter), and what happens to it when the loft is edited from an outline to a point and back;
- which point joins which, the correspondence every loft must carry (`in_order`, `wrap`, `struts`);
- what the walls are for a polygon, for arcs and for splines, and what the loft is at more than two sections and at v-degree 2 or more;
- what the end is named, where today there are a cap and its rims, and what selections that held those do;
- sections with holes; a point between two sections; both ends a point; a point in the plane of the other section;
- what a tip is to the gate that every finished body passes (`crates/topo`), to the mesher, to export, and to the operations after it.

**Where to look:**
- `work/loftmatch/a-loft-cannot-end-at-a-point.md`, the row. Its lists were written by whoever filed it. They are neither a proposal nor a frame that you have to keep.
- `crates/sweep/README.md`: "Walls: one per run", "A loft's correspondence is written on the loft", "What `wrap` decides", "A wall that comes to a corner", "What a loft's wall is".
- `crates/sweep/src/loft*`, and the skin that it uses; `crates/editor-core/src/node.rs` (`LoftSection`, `LoftMatch`, and how other nodes take a point or a datum); the Loft tool in `crates/viewer` and `crates/viewer/README.md`; `crates/pncad-py`.
- How the kernel already holds a point where a face ends: a revolve that meets its axis, a cone's apex, a spline chart's collapsed side.
- Neighbours: `work/loftmatch/a-wrapped-loft-needs-walls-whose-rim-is-one-point.md`, `work/embedgate/two-walls-of-a-loft-beside-a-walls-point-refuse-departure.md`.
- `docs/DESIGN.md`, and whatever else on main bears on it. The tree is main of 2026-12-29.
