**A face whose chorded loops do not bound it now refuses, typed, where before it could come back meshed wrong with nothing said.** Closes `work/tesslane/a-hole-inside-an-outer-chords-lens-is-filled-and-nothing-refuses.md` (P1).

## The defect

The mesh draws a boundary circle as chords. A small hole that sits between a rim's arc and its chord (the chord's lens) is inside the face, and outside the polygon the chords draw. The planar and chart lanes decide which triangles are face by an even-odd fill of those polygons (`crates/mesh/src/region.rs`), and the fill is blind to a loop's direction: a hole's polygon outside its outer loop's polygon is filled as an island. `tessellate` returned `Ok` with the hole filled, and only `check_mesh` said anything (`MismatchedWinding`). Measured on main: a unit disc plate with a hole of radius 0.01 at 0.97 from the centre, at δ 1e9, 1 and 0.1; and a cone with a small pocket just inside a rim chord, at the same three δ.

## The change

- **`region.rs`.** The boundary is now recorded with the direction each loop runs each side (`Sides`, which replaces the bare crossing counts at both call sites). The direction is read off the path of constraint edges from one polygon vertex to the next, never off a coordinate. After the fill, `classify_faces` reads every side that is traversed exactly once: the filled side must be on the same hand of the traversal for all of them. Where two differ, the face refuses.
- **Why that is the test.** A face lies on one hand of each of its loops, the same hand for every loop, and a chart keeps or reverses that hand everywhere at once. A ring filled as an island has the fill on the other hand of its sides. The check is relative (side against side), not against either lane's own orientation read, so it decides only what the fill decided.
- **What is not read.** A side traversed more than once (a slit, a seam, two loops' coincident sides) has no single direction and is skipped.
- **`TessellateError::ChordedLoopsDoNotBoundFace { face }`**, with a Display text that names the lever: a finer chordal tolerance chords the loops closer to their curves. The Python binding's tag table and census gain the variant.
- **Both lanes** call the check at the one point each already classified (`planar::triangulate_chart`, `TrimmedFace::emit`).
- **Docs made true:** the comment in `planar.rs` and the doc of `TessellateError::Triangulation` called a crossing boundary constraint "corrupt input geometry"; a valid body reaches it at a coarse δ (a flat shoulder ring, measured in the tracker's trace 7a), and they now say so.

## What it does not do

It mends nothing: the same bodies mesh at a finer δ, and at a coarse one they now refuse where they were wrong. The cure is the chord-pass rule before Ev in `[ev]` PR 8761, which cuts the chord so the hole lands inside; this refusal then stays as the backstop. Both designers of that fork placed the refusal here and held that it cannot refuse a mesh that is right, so it does not wait on that decision.

## Tests

`crates/mesh/tests/a_ring_outside_its_face_refuses.rs`:
- the disc plate with the hole in a rim chord's lens refuses at δ 1e9, 1 and 0.1 and meshes at 0.01;
- the same hole further in (0.90) meshes at every δ;
- a hole in the lens of a crescent hole's concave arc refuses (a ring inside another ring's chords);
- the cone pocket in a rim chord's lens refuses at the three coarse δ and meshes at 0.01; the pocket placed clear of the lens meshes at every δ.

`errors.rs` pins the new variant's words.

## Runs

- **Hosted CI on 5abf6826d58 is red, and the red is this PR's**: `mesh planar::tests::crossed_corners_at_a_pinch_refuse_typed` gets the new refusal where its row requires `PinchWedge` (the new check runs before the read that names a pinch). The implementer is fixing the order so an existing refusal keeps its name; nothing merges before that.
- Hosted `probe` (every row of `mesh` and `sweep`, slow sets included) on the commit that carries the source change: running (run 47978566512; `sweep`'s slow set takes close to three hours). The claim it tests: no face that passes `check_mesh` on main refuses under the new variant. This body is updated when it lands.

## Review

Single review, FULL, per the tier logged at dispatch (`work/tesslane/log.md`).

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B1cF4p5C8uaoTcK91p
