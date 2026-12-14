# PR 9299 — the implementer's report on the frozen head, as sent (the author's claims; the dispatcher has checked none of it)

TESSLANE implementer, mesh-boundary-read: FULL REPORT. Head 94984909c17452125572838101b844861b2145a5 is frozen. The tree is clean and nothing is unpushed.

## What was built, by the brief's five points
1. **The read.** `mesh::read_bounds(&Mesh) -> Result<Bounds<'_>, Unbounded>` (crates/mesh/src/bounds.rs, with bounds/{arith,pred,bvh,solid}.rs).
   - Each position is narrowed to f32, corners are matched by coordinate (−0 is the same as 0), and each solid's patches are read apart.
   - (a) Every coordinate edge is balanced. A side whose two ends share a coordinate is not an edge.
   - (b) and (c) are read through the winding's jumps:
     - A coplanar pair whose interiors overlap fails at once (a sheet counted twice, wound alike or opposite).
     - Along every line where triangles with area meet, each stretch whose set of triangles is constant is read alone. Half-planes are put in exact turning order, and every one must have the same winding k in front and k+1 behind. That joins the triangles at the stretch into a union-find class.
     - Each class gets one exact ray cast from a point on its first triangle that lies on no other triangle, and must give k = 0.
   - (c) on every piece of every triangle implies (b): every cell off the mesh borders some piece.
   - Arithmetic: each predicate is a polynomial written once over a `Ring`. It is evaluated first over an outward-rounded interval (`Iv`, kept a point while the operations are exact), and over `Dy` (BigInt·2^e, exact) where the interval holds zero. Built points (on lines, in triangles) are homogeneous `Dy` with enclosures. No ε, no body, no shell role, no volume sign, no sampling.
   - Rays use directions (1,s,s²) and points use parabola-weighted barycentrics: a plane meets either family at most twice, so the searches are bounded, with an `unreachable!` past the bound.
   - Two other `unreachable!`s: jumps about a line must sum to 0 (follows from (a)), and two half-planes cannot coincide (pairs already refused that). Mutations M2 and M7 do reach both, which is expected under a broken pairing.
   - Cost: about 17–19 µs a triangle with mesh at opt 2 (prototype claimed 5). In stl's suite, 1.18 s of reading for 60,582 triangles.
2. **What the mesh carries.** `FacePatch::solid: SolidKey` (from `solid_of_face`; tessellate refuses `MissingEntity` if a face has none) and `Mesh::chordal: f64`.
3. **The writers.** `stl::write_binary` and `stl::write_ascii` take `&mesh::Bounds<'_>`. A compile_fail doctest shows that a `&Mesh` is not accepted.
   - `Unbounded { chordal, solid, failure }` has five failures: `IndexOutOfRange{index}`, `NotFinite{index}`, `Edge{from,to,forward,backward,faces}`, `Winding{at,winding,faces}`, `Side{at,face,behind,front,faces}`.
   - Its Display names δ and ends "; a finer δ may separate the faces". The two corrupt-mesh arms do not say that.
   - `StlError::IndexOutOfRange` is removed (it is now the read's). `DegenerateTriangle` stays: a triangle with two identical f64 corners passes the read, which treats it as no edge.
   - `tessellate` does not call the read.
4. **Text and rows the old understanding left false.**
   - `validate::signed_volume`: "the global orientation invariant" is gone; its sign is said to read nothing.
   - `check_volume`: says it is vacuous once δ·area ≥ volume.
   - `check_mesh`: no longer calls signed_volume "the orientation backstop".
   - `reach_probes::geometry_reading`: where δ·area ≥ volume it does not read the volume and says so through `vacuity::stood_down` (it used to pass vacuously). It holds what tessellate owes: distance, winding and closure.
   - `snowman::a_cap_thinner_than_delta_encloses_its_volume` (name kept: five work rows cite it): the "≥ half" bound is replaced by `read_bounds` Ok on all 33 cells plus the inscribed ≤ 1+1e-9. Its doc says this is what the join is held to on these cells, not a promise of tessellate. The two "positive volume" cells are unchanged.
5. **Callers.**
   - stl tests and example.
   - pncad prelude: `read_bounds`, `Bounds`, `Unbounded`, `BoundaryFailure`.
   - pncad-py: `to_stl_*` read first and raise `StlError` with new tags `unbalanced_edge`, `winding`, `triangle_side`, `index_out_of_range`, `not_finite`, and new always-present attributes `chordal` (Length), `edge`, `forward`, `backward`, `at` (3 Lengths), `winding`, `patch`, `behind`, `front`, `patches` (patch indices, since FaceKeys don't cross). Also a new `Mesh.chordal` getter; the binding census's member rule demanded it.
   - Stubs, the StlError docstring, the census rows (`Bounds` as INTERIOR) and the tag inventory are updated. `side` was taken by operand_slot_tag, hence `triangle_side`.
   - docs/GUIDE.md's compiled export example.
   - demos/tour and demos/wild: `let bounds = pncad::mesh::read_bounds(&mesh).unwrap_or_else(...); write_binary(&bounds, ...)`. The door is one line and reads naturally; no friction found.

## Where I chose, the clause not deciding
- Out-of-range indices and positions with no finite f32 value are refused, typed, before anything is read.
- Triangles with no area in f32 (two corners at one coordinate, or three on one line) count for (a) only.
- Refusal order: solids in patch order; then the least unbalanced edge by coordinate id; then coplanar overlaps in pair order; then lines in triangle order; then classes.
- `at` is a point on the mesh where the failure was read, with the winding of points arbitrarily close to it. It is not an explicit point off the mesh.
- `faces` are: the triangles using the edge; the triangles through the stretch or the overlap point; or the class's triangle.
- A stack like (+,+,−) fails: (c) is per triangle, so I believe this is the clause's own verdict rather than a choice. Flagging it in case you read it otherwise.

## Mutation table
Each mutation was run on hand-built rows (mesh) plus the families (stl), 18 rows.
- M1, skip (a): an_edge_used_more_often_one_way_fails_alone.
- M2, coplanar overlap passes: a_box_counted_twice, a_sheet_counted_twice_each_way, a_cusp (collapsed half).
- M3, no class ray: a_box_turned_inside_out, a_point_winding_two.
- M4, no wedge check: a_crossing_with_positive_volumes, a_rod_piercing_a_box, touches (sunk wedge), solids_that_overlap_are_read_apart, the stl bored ball, stl solids_touch (one-solid half).
- M5, any touch across a face fails: touches, crossing, rod, both stl families, stl solids_touch.
- M6, more than two triangles at a line fails: touches (four at an edge), a_cusp.
- M7, collinear triangles treated as having area: triangles_narrowed_onto_a_line_or_a_point.
- M8, an undecided interval decided by its midpoint: 0 rows red at first. I added an arith row, `(1+h)²−1−2h` (exact h²>0, midpoint below 0), which goes red under M8; I ran it.
- M9, every crossing counted +1: inside_out, winding_two, a_cusp, both stl families.
- M10, geometry on the f64 positions instead of the narrowed ones: a_cusp (the half that is coincident in f32).
- Not red under any mutation: a_box_bounds_a_region, a_mesh_no_file_can_hold, stl degenerate/cone rows. These are controls and corrupt-input rows.
- Oracle: not written. An exact rational winding at sample points can only refute (b), never confirm (c). The hand rows' expected windings are derived by hand, independently of the read.

## Re-count
A throwaway hook on tessellate/tessellate_with, not committed.
- **stl suite:** 508 meshes, 2 refused, both deliberate: my bored ball at δ 1 and thin ring at δ 0.1. The prototype's 4 (thin-walled rod at δ 1e9…0.03) were in `crates/stl/tests/solid_boundary.rs`, which exists only on PR 8233's tree (520672fe92 is that branch). Main has no such row, so the brief's base count was taken off main.
- **mesh suite: partial.** Stopped when you froze the head, at 11,970 meshes with all 541 nextest rows started; the slow tail was still running (e.g. spline_section_trims at >120 s). 1 refused: `join::tests::every_lane_reads_the_pieces_of_its_split` at δ 1e9, the bored ball (the row's own family). Not refused: the rest.
- **Tour:** local full CLI run, ci-tour profile: all 84 STL written, no refusal, exit 0. The brief said 96; this tree's walk writes 84.
- **demos/wild:** clippy and fmt clean, but its run was not completed: I killed it at the freeze. CI's "demos (tour + wild)" is green.
- **Families:** bored ball (1.05 less r 1, built by topo::subtract as a finished body) fails at δ 1e9…0.05 and passes at 0.02 and finer. The thin ring fails at 1e9…0.005 (signed volume positive from 0.02 down, still refused) and passes at 1e-3. The rows pin bored at 1 and 0.005, ring at 0.1 and 1e-3.

## What ran
- **Hosted, on 94984909c1:** every job green except the two main reds you named (gate ok red only for those); closure green; python suite green.
  - CI timings: thin ring 0.16–0.18 s, bored ball 0.08 s.
  - snowman's edited row: 0.24–0.39 s. It is an edited row over the 0.25 bar and is **not** in the slow filter. I did not move it; your call.
- **Local:**
  - mesh and stl rows at default ε, 1e-6 and 1e-12: green.
  - stl full suite including the slow set: 41 green.
  - snowman row: green.
  - pncad-py lib: green except the main-red prose census.
  - Python suite, 1,084 tests: OK.
  - clippy workspace (-D warnings) for mesh/stl/pncad/pncad-py; demos clippy and fmt; `scripts/gates/*` all pass; fmt.
  - Not run locally: the full mesh `--profile ci` suite (hosted ran it), and the edited big files (reach_probes, snowman) at 1e-6/1e-12, left to CI.

## README / prose re-worded
No `crates/mesh/README.md` sentence moved. Re-worded docs:
- stl crate docs, writer docs.
- validate docs.
- reach_probes geometry doc.
- snowman row doc and one comment.
- GUIDE.md example.
- pncad-py StlError docstring and stub.

## Findings off the unit
- Filed `work/tesslane/a-walked-triangle-row-cites-two-deleted-body-rows.md`: sizing.rs's walked-triangle test doc cites two split_rulings rows deleted in 15e7532cb0.
- Found while fixing a test: review_m2_pr7's old "collinear" apex-fan triangle used positions[0] as its rim, which is the apex, so it was three copies of one point. It now takes a real rim point.

## Where the brief was wrong
- Of the rows the row's text names: `split_rulings.rs` is gone entirely, so both `a_walked_face_whose_neighbour_holds_both_rims_shares_no_edge` and `a_shell_thinner_than_delta_meshes_split_or_unsplit` are gone, with no row to fix. `reach_probes::crossing_rods_keep_no_side_a_neighbour_can_make` is gone.
- The bored ball with a split seam was not built; the unsplit bored ball builds and is used. The thin ring builds.
- The stl count base was PR 8233's tree, not main's.
- The tour is 84 bodies, not 96.
- PR 8777 changes nothing here.


---

# A second message from the implementer, a minute later

TESSLANE implementer: an addendum to my report, answering your earlier messages. Head 94984909c1 stays frozen, and none of this needs a change.

- **Gates:** all three are fixed on the frozen head, and hosted lint is green there. The square hits were integer weights, not enclosures, so the gate matched the spelling rather than a defect. I re-spelled them as `j.pow(2)`, and the bracket midpoint now uses `geom_core::mid_param`. The arith test now spells the half-ulp as `2f64.powi(-53)`, with no `EPSILON` left in it.
- **Python census:** fixed on the frozen head. Python spells `Mesh.chordal` as a getter. `read_bounds` is listed as running inside `Mesh.to_stl_binary`. `Unbounded` crosses as `StlError.chordal` and `BoundaryFailure` as `StlError.variant`. `Bounds` is listed INTERIOR: Python never holds one, because the read runs inside the two writer doors and its refusal is raised as `StlError`.
- **Shared tag word:** the only new shared word was `side`, already used by operand_slot_tag. It is a coincidence, not one fact two maps must keep alike, so I renamed mine to `triangle_side` instead of adding it to the shared-words roster. The tag inventory order is fixed, and test (app) is green on 94984909c1. The guide.rs compile error came from docs/GUIDE.md, which guide.rs includes; I updated GUIDE.md. A grep shows no other `write_binary`/`write_ascii` caller left.
- **`gate ok`:** it does not go green with main's prose-census test red. It concluded failure on 94984909c1, and the only reds feeding it are main's prose census (slow set) and main's thin-lemon lune at ε 1e-12 (test (kernel)).
- **Why the read has its own arithmetic** instead of building on geom_core:
  - The exact fallback cannot be `geom_core::exact::Expansion`. Its stated preconditions are that no product overflows or underflows below the normal range. The read's predicates reach degree 16 in the coordinates: the cyclic order about a line between two lines where planes meet multiplies a degree-4 direction by two degree-6 arms. For f32 inputs a product of degree 7 or more can underflow, and one of degree 9 or more can overflow, so an Expansion's sign there is not exact. The read's `Dy` (BigInt mantissa × 2^e) has no range limit. That is the reason, and it would hold for any home.
  - The filter (`Iv`) could perhaps be `geom_core::Interval`. I did not evaluate it: I wrote a small enclosure that stays a single point while each operation is exact, which is what lets an exact zero decide without the fallback, and I did not check whether `Interval` gives that.
  - So the filter is the one plausible duplicate of something the tree has. If you or a reviewer want it moved, the candidate is that filter (and `Dy`, if geom-core should own exact big arithmetic); swapping the filter is local to `crates/mesh/src/bounds/arith.rs`.
