**A face whose chorded loops do not bound it now refuses, typed, where before it could come back meshed wrong with nothing said.** Closes `work/tesslane/a-hole-inside-an-outer-chords-lens-is-filled-and-nothing-refuses.md` (P1).

## The defect

The mesh draws a boundary curve as chords. A small hole that sits between an arc and its chord (the chord's *lens*) is inside the face and outside the polygon the chords draw. The planar and chart lanes decide which triangles are face by an even-odd fill of those polygons (`crates/mesh/src/region.rs`), and the fill is blind to a loop's direction: a hole's polygon outside its outer loop's polygon is filled as an island. `tessellate` returned `Ok` with the hole filled, and only `check_mesh` said anything (`MismatchedWinding`). Measured on main, each at δ 1e9, 1 and 0.1 unless said:

- a unit disc plate with a hole of radius 0.01 at 0.97 from the centre (planar lane);
- a cone with a small pocket just inside a rim chord (chart lane);
- a cylinder cut obliquely, with a pocket in the lens of the cut rim's chord, at δ 1e9 and 1 (chart lane; the reviewer's witness). A rim square to a cylinder's axis is a line of its chart and has no lens there; an oblique rim is a sinusoid and has one.

## The change

- **`region.rs`.** The boundary is recorded with the direction each loop runs each side (`Sides`, which replaces the bare crossing counts at both call sites; its fields are private). The direction is read off the path of constraint edges from one polygon vertex to the next, never off a coordinate.
- **The check, `region::require_fill_bounds_face`.** A face's interior lies on one hand of every half-edge of its loops (the interior-left rule of `crates/topo/README.md`), and a chart keeps or reverses that hand everywhere at once. So in a fill that bounds the face, every side traversed exactly once has the filled side on the same hand of its traversal. A ring filled as an island has it on the other hand; where two sides differ, the face refuses. The check is relative (side against side), so it decides only what the fill decided. A side traversed more than once (a slit, a seam, a notch sharing part of a side) has no single direction and is skipped.
- **Where it is read.** Last in each lane, where the lane would otherwise accept the face (`planar::triangulate_chart` after its emit loop; `TrimmedFace::attempt` after the correction verdict), so every refusal a lane already made keeps its name. The first head read it straight after the fill and turned a `PinchWedge` row red; that is fixed by this placement.
- **`TessellateError::ChordedLoopsDoNotBoundFace { face }`**, with a Display text that names the lever: a finer chordal tolerance chords the loops closer to their curves. The Python binding's tag table and census gain the variant.
- **One ruling of mine, from the review.** The planar lane has no read of its rings' orientation, so the check also fires on loops wound against each other, where "a finer δ" would be false advice. Where the check fails on the planar lane and a ring's signed area has the outer loop's sign, the refusal is the existing `TrimLoopOrientation`. Nothing more is refused than the check refuses; only the name differs.
- **Kernel-bug arms are loud** (`unreachable!`, `assert_eq!`, `assert_ne!`), per DESIGN `[failure.taxonomy]`: the constraint edges of a segment not forming a path, a recorded side that is no edge of the triangulation, a once-traversed side with the fill on both hands. Each lane refuses a crossing constraint (`Triangulation`) before any of them can be reached.
- **Docs made true:** the comment in `planar.rs` and the doc of `TessellateError::Triangulation` called a crossing boundary constraint "corrupt input geometry"; a valid body reaches it at a coarse δ (a flat shoulder ring, the tracker's trace 7a), and they now say so.

## What it does not do

- **It mends nothing.** The same bodies mesh at a finer δ; at a coarse one they refuse where they were wrong. The cure is the chord-pass rule before Ev in `[ev]` PR 8761, which cuts the chord so the hole lands inside; this refusal then stays as the backstop.
- **On a valid body it refuses only a fill that is not the face** (argued from the interior-left rule; the full `mesh` and `sweep` suites are the measurement, below). On loops that are not a valid face's it is not a validator: a ring wound with its outer loop and lying outside it still meshes on the planar lane, and a clockwise island inside a clockwise ring refuses under the chord words. Filed as `work/tesslane/the-planar-lane-reads-no-ring-orientation.md`, with the reviewer's finding that the planar renaming above is a second spelling of the ring rule `trimmed::trim_orientation` holds.
- **A face it will refuse still pays for its fold and correction rounds on the chart lane**, and may refuse there first under those rounds' own names. That is the order chosen (existing names keep); reading the check once on the first attempt is noted in the same row.

## Tests

`crates/mesh/tests/a_ring_outside_its_face_refuses.rs`:
- the disc plate with the hole in a rim chord's lens refuses at δ 1e9, 1 and 0.1 and meshes at 0.01; the same hole further in (0.90) meshes at every δ;
- a hole in the lens of a crescent hole's concave arc refuses (a ring inside another ring's chords);
- the cone pocket in a rim chord's lens refuses at the three coarse δ and meshes at 0.01; placed clear of the lens it meshes at δ 1e9, 1, 0.1 and 0.01;
- the obliquely cut cylinder's pocket refuses at δ 1e9 and 1 and meshes at 0.1, 0.01 and 0.001; placed clear of the lens it meshes at all five.

`crates/mesh/src/planar_fill_rows.rs`: a ring wound with its outer loop refuses as `TrimLoopOrientation` (both windings); a notch sharing part of a side with its outer loop meshes, which is the guard of the traversed-once filter (the reviewer dropped the filter: that row alone goes red).

`errors.rs` pins the new variant's words.

## Runs

@@RUNS@@

## Review

Single review, FULL, per the tier logged at dispatch (`work/tesslane/log.md`).

- **First review, on 5abf6826d58: APPROVE-WITH-FIXES.** One MAJOR, demonstrated by hosted CI: the red `PinchWedge` row above, and with it the class (the new refusal stood in front of every later one). Six further findings and nine style notes; nine fixes taken. One suggestion not taken (an absolute hand instead of a relative one): it would pass the same invalid ring the relative one passes, and the reviewer withdrew it on the delta.
- **Delta review, on 2513a7ab1f2: APPROVE, no MAJOR.** The reviewer ran `mesh`'s ci set (504 of 504) and three mutations: the check switched off reds the refusing rows; the planar renaming switched off reds its row; the traversed-once filter dropped reds the notch row. Three MINOR (two sentences, one second spelling) and style notes: the sentences and an assertion's strength are fixed in the last code commit; the second spelling and the invalid inputs are the filed row.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B1cF4p5C8uaoTcK91p
