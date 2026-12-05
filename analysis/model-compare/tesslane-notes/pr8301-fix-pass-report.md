PR 8301 fix pass — head 78f1a5f333 (one push, 3 commits over 5b65b270bed). main had not moved under crates/mesh or the test file: no merge.

ITEMS
1 done. walk::loop_polygon returns walk::LoopPolygon {points, wrap_strip} (wrap_strip = the walk's own wrap_strip(..).is_some()); its three callers are curved.rs, a curved test and a walk test (the trimmed lane's loop_polygon is its own fn). The polygon re-derivation and its float equality are gone. The two-edge meridian takes the floor through the same flag (row 4 is red without it). WrapStrip's doc now says "its meridian … from one singular point to another", and the lift paragraph "each of its meridian's edges once each way"; it no longer says "one edge".
2 done. The floor is now the spindle arm's alone (meridian_rows inside that arm). Cylinder, cone and torus arms debug_assert!(!wrap_strip). The sphere arm debug_assert!s that the floor has nothing to do: its wrap strip spans π, so the MAX_ANGULAR_STEP cap gives nv ≥ 4. pole_columns' "(nu, 1) by construction" and the cone row's "at any column count" are true again unedited. grid_counts' doc says the same per arm. So "floor on the spindle arm only" is now the code, and the sphere's case is held by that assert (it runs in mesh's suite on every one-face ball).
3 done. The KNOWN SIBLING CLASS paragraph is rewritten as a present-tense list: which nv/nu == 1 members get a boundary-only triangulation held by the certificate (cylinder and cone always; torus between rims; sphere/torus at nu 1; spindle lune; apex-to-rim band); the wrap strip, which gets none, takes meridian_rows; trimmed::lattice_candidates is the trimmed lane's own.
4 done. New row a_thin_lemon_drawn_as_two_arcs_meshes_closed_and_wound: football_halves at (−0.99999,1) and (−9.9999,10), full revolve, exactly one Spindle patch (band_rows asserts one), δ 10h and 2h, check_mesh and check_winding, triangles > 0. Floor removed → red with the census stop.
5 done, w/10 argued down. Cells are 10h, 2h, w/2 (w = r + R). The w/10 cells cost 0.45 s locally (0.56 s total vs 0.12 s), pushing the witness out of the fast set; w/2 is under w and makes the leg live. Shown live with a wrong reference (centre moved 0.6w): reds at δ = w/2, "R −0.99999, r 1, δ 5e-6: a sampled point lies 6e-6 off", and passes the 10h and 2h cells before it. The doc lists which legs can fail in which cells.
6 done. At (−0.99999,1), δ 10h, 2h and 1e9: band_rows == (7 points off the boundary, 16 triangles). Floor at 3 → red (14, 30).
7 done. thin_lemon skips only ProfileError::Escalated; any revolve error panics. Each skip asserts !thin_lemon_admitted((R,r), ε) = ε < 1e-7 || w > 5e-5, so a refusal of an admitted scale is red. The doc says the door refuses the two w = 1e-5 scales at 1e-6 and admits all four at 1e-9 and 1e-12. The 1e-12 revolve refusal no longer needs a skip: the r = 1 lemon builds at 1e-12, and r = 10 is never read there.
8 done. The doc says a forced row would be margin, not a wrong mesh (it still meshes closed, wound and within δ), and that the row reads the first of (−0.99999,1), (−9.9999,10) the door admits.
9 done. revolve_common::half_length is the one home for h (football, football_halves, the rows). The new half_lemon sits beside football_halves on apex_angle; the `half` closure is gone.
10 done: "builds one spindle face bounded by its wrap meridian alone".
11 done: a dated line on the unit with the reviewer's numbers and the two-arc lemon.

MUTANTS (each red only on its row)
M1 floor removed → witness and two-arc row, census stop "chord segment Some((0, 2)) …"
M4 floor at 3 → witness, (14, 30) ≠ (7, 16)
M2 floor on both-rows-singular without wrap → lune/half row, "the lune …: took a row of 2 points"
M3 floor on wrap without both rows → same row, "the half lemon …: took a row of 7 points"
Wrong distance reference → witness at w/2 only.

RAN on 78f1a5f333 (local)
fmt --check ok; clippy mesh+sweep --all-targets --all-features -D warnings clean (one too-complex type fixed in the last commit); run-gates exit 0; mesh --profile ci 489/489; d9_mesh_goldens 2/2; sweep --profile ci 3047/3047 (on 063ea5a, before the type-only refactor); the football file whole 17/17 at default, 1e-6, 1e-9, 1e-12. Local times: two-arc 0.02 s, witness 0.07–0.12 s, lune/half 0.17–0.26 s.
MOVED: nothing pinned; no golden or count re-baselined.

PR BODY — changed/new sections

### The class
Without the floor, every lemon with (r+R)/r ≤ 1e-2 panicked at δ ≥ 2h (R = −0.99 included: 310 of the reviewer's 878 cells), and so did the lemon drawn as two arcs (one band, its wrap meridian two edges). "Narrower than δ" undersells it: the trigger is the band's angular span under the spindle's lattice step.

### The fix
The walk already decides whether a loop is the wrap strip: all spurs, with tips on two singular points (`walk::wrap_strip`). It now hands that answer to the lane (`LoopPolygon::wrap_strip`). The spindle arm of `grid_counts` floors nv at 2 for it (`meridian_rows`). The cylinder, cone and torus arms assert they never see one. The sphere arm asserts its wrap strip already has rows (π span, nv ≥ 4).

### What the mesh is where the floor fires
An octagonal bipyramid: nu = 8, one ring of 7 points plus the seam's chord point, 16 triangles, the same up to δ = 1e9. It is within δ (both distances under 0.05 δ) but encloses 0.563 of the lemon's volume, which `tessellate` does not promise (`crates/mesh/README.md`, "δ does not bound volume").

### The two-edge meridian, and why "fewest chords" was one loop's argument only
`chords::short_loop_floors` gives the one-edge, two-traversal loop two chords, so its meridian always carries a chord point. A meridian of two edges walks four traversals and gets no floor; its off-apex point is the junction vertex. Both are the wrap strip, the walk reads both, and each has a row that reds without the floor.

### Timings
Hosted, on 5b65b270bed: witness 0.016–0.023 s, lune/half 0.065–0.098 s (the 0.17–0.26 s earlier was local). The witness's new cells raise it locally from 0.03 to about 0.12 s.
