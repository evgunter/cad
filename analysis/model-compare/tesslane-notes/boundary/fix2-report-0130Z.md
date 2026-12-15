PR 9299 delta-review fixes pushed. Head bc66a329b8.

Commits since 232429d94a:
- 1121ca3005: your three later additions plus the memory-kill data point. I wrote it from your earlier message, before the delta read reached me.
- 6440e50f3e: main merged in.
- bc66a329b8: your items 1, 3, 4, 5 and 6.

So it is two commits, not one: the first was pushed before your "ONE more commit" message arrived.

1. Cost, stated truly.
- I ran the second review's `perf` probe in release on both heads, one after the other, on an otherwise idle machine.
- UV sphere at 39,600 / 488,600 / 2,556,800 triangles:
  - frozen head: 0.26–0.28 / 3.16–3.21 / 18.0–18.3 s, about 7 µs a triangle;
  - fix pass: 0.42–0.47 / 5.71–5.72 / 32.6–33.1 s, 11–13 µs a triangle (about 1.7× slower).
- Book (a wedge is a tetrahedron, four triangles, with the shared edge as one of its own):
  - 200 / 1,000 wedges (800 / 4,000 triangles): 0.51 / 10.7 s on the frozen head, 1.10 / 23.7 s on the fix pass;
  - 4,000 wedges (16,000 triangles): allocation failure (abort, exit 134) under a 14 GB cap on both heads.
- The item's book row and header now agree, and there is a sphere row carrying the reader's figures and mine.
- The prose now says ordinary meshes got slower too.
- `solid.rs` "What it costs" states the µs per triangle, the ~1.7×, and the allocation failure.
- The 10M-triangle ball is an unattributed sentence of its own.

2. The three later additions.
- `# Errors`: "The read is of the triangles: a position no triangle names is ignored, finite or not."
- `NotFinite`: it now names NaN, infinity, or a finite f64 beyond f32's range: "What a file of f32 coordinates would hold for it is then not a point."
- Class-failure `faces`: the payload already is the clause's. The class point is chosen so that `held_by(o, Closed) == [t]`, so no triangle but `t` passes through it, and the faces around it are `t`'s face alone. So no walk was needed and no item is filed.
  - I made each `faces` doc say exactly what it holds: the faces of the triangles through the exact point `at` reads, each once, in the order of its first triangle in the mesh. For a class winding that is the one triangle's face.
  - To make "in triangle order" true, the triangle list is now sorted before dedup: the bvh returned tree order. This changes only the payload's order; no row moved.
- The validate.rs cause sentence ("the argument's first order fails there") was already gone in the fix pass. Only the true band sentence remains, and reach_probes has no echo of it.

3. At an overlap, `# Errors` now says the winding named is on the side the first usable ray leaves by. Both sides' windings are true, and which is named follows the ray order, axes first.

4. `ray_bound`'s doc arithmetic now matches the code:
- per live triangle, four planes give 8 rays; each arm's plane gives 2; the three axes may all be degenerate;
- so at most 8·live + 2·arms + 3 rays are degenerate, and 8·live + 2·arms + 4 suffice;
- the bound in the code allows one more.

5. `next` is computed inside `or_insert_with`, so only when a coordinate is added.

6. The two-homes item gained an evidence line:
- `arith`'s `pow2` and `scaled`;
- `geom_core::pow2` (real.rs ~1352);
- geom-brep `polygon_orientation.rs`'s `exponent` (via `libm::frexp`) and its pow2 scaling (~103, ~197);
- `quantity/src/exact.rs`'s `ldexp`.

Checks run on the final tree:
- `cargo fmt --check` clean.
- clippy on mesh, all targets, `-D warnings`: clean.
- mesh `ci` profile: 451/451.
- All of `scripts/gates/*.sh` pass.
- `work.py lint` ok.
- The bounds, export and no-region rows in mesh, stl and pncad-py: 47/47.

One local-only note. `d9_mesh_goldens` (5 tilted bodies' digests) fails in this container on 232429d94a as well, with no edits applied. CI's kernel job passed it on that same head. The main merge touched no mesh, geom or topo file, and this container's host changed when the worker restarted. So I read it as a difference in this machine's environment, not this diff. Hosted CI will settle it.

Worktree and probe target dirs cleaned. Head frozen at bc66a329b8.
