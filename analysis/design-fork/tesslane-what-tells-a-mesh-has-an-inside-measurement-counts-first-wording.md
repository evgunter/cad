Shell-sign lane, FULL REPORT on the exact read (the interim and the item-4 note stand; this adds the mesh suite, wild, and items 3, 5, 6). Tree 520672fe92; the scratch is removed from it and kept in my container (`read-signprobe.rs`, `read-hook.diff`, `read-cusp-test.diff` in the scratchpad; say if you want the source pasted). Nothing committed or pushed, nothing running. Default ε. Prototype as described in the interim: orientation signs exact (`geom_core::exact::triple_product` under an f64 filter), piece volumes exact, enclosure depth by an f64 winding number (0 verdicts near a tie anywhere).
One choice of mine to know: a triangle with two corners at one f32 coordinate is counted as NOT CLOSED.

ITEM 1: refused by the read (per solid, f32, welded by coordinate)
| instrument | meshes | not closed | crossing | against depth | of those at rest |
| mesh, whole suite | 13,528 | 68 | 21 | 31 | 6 |
| stl, whole suite | 500 | 0 | 4 | 0 | 4 |
| the tour | 96 | 0 | 0 | 0 | 0 |
| demos/wild | 7 | 0 | 0 | 0 | 0 |
At rest, each:
- thin-walled rod (stl), δ 1e9, 0.3, 0.1, 0.03: crossing, Cylinder × Plane (76, 76, 76, 156 pairs).
- `reach_probes::crossing_rods_keep_no_side_a_neighbour_can_make`, δ 0.5, 280 triangles, one solid: crossing, Cylinder × Cylinder, 6 pairs, on f64 positions too.
- `sizing_theorem_rows::round_inputs_never_refuse`, δ 2.5e-4, 5e-4, 1e-3, 308 triangles: crossing, Plane × Plane, 1 pair each, IN F32 ONLY (the f64 read passes).
- `reach_probes::a_cone_face_through_its_apex_meshes_at_every_scale_and_pose`, δ 2e-4, 19,528 triangles, 2 meshes: not closed IN F32 ONLY: 94 and 89 position ids weld, 186 and 178 triangles lose a corner; one of the two also has 3 edges not used twice once those are dropped, the other none.
- and, built for item 4, the three cusp bodies: not closed at every δ.
Not at rest (110): the 31 reverted bodies (depth; the sign check's `Inverted`), the 2 hand-built lens meshes (not closed), 14 split-ball cells (crossing: the 8 the sign check refuses and 6 it passes), and 63 split cone bodies of `split_rulings` (60 not closed, 3 crossing, all f32 only).

ITEM 2: the two checks against each other
| instrument | sign passes, read refuses | of those at rest | read passes, sign refuses |
| mesh | 79 | 6 | 0 |
| stl | 1 | 1 | 0 |
| tour, wild | 0 | 0 | 0 |
At rest, sign passes and read refuses, by kind: (a) a true crossing a finer δ cures: the thin-walled rod at δ 0.03, the crossing rods at δ 0.5; (b) an artefact of narrowing to f32, at FINE δ, absent on the f64 positions: `round_inputs_never_refuse` ×3 and the cone through its apex ×2; (c) a cusp along an edge, at every δ: the three built bodies. admesh passes (c) and reads (a)'s thin rod as clean but for its part count; I did not run admesh on (b) or on the crossing rods. Everything the sign check refuses, the read refuses.

ITEM 3: several solids
| instrument | bodies of several solids (meshes) | per solid | whole mesh at once |
| mesh | 23 (2 solids) | 23 pass | 23 pass |
| stl | 4 | 4 pass | 3 pass; `m3_pr6_exports::tangent_edge_assembly_exports` (2 solids sharing an edge) NOT CLOSED |
| tour | 5 | 5 pass | 2 pass (3 solids); the 4-solid body's 3 exports (δ 4e-3, 48 triangles) CROSSING |
| wild | 1 | pass | pass |
| built: two rods tangent along a ruling; a ball on a slab; a rod on a slab | 3 bodies × 8 δ | all pass | not closed at every δ; crossing at every δ; crossing at 5 of 8 δ and passing at 0.03, 3e-3, 3e-4 |
So touching solids are refused by a whole-mesh read and passed per solid, and for the rod on a slab the whole-mesh verdict flips with δ. I did not identify which solids of the tour's 4-solid body touch.

ITEM 4: as sent. A cusp along an edge inside one solid is never a crossing and never closed by coordinate, at every δ, f64 and f32 alike; admesh passes it.

ITEM 5: f64 against f32
| instrument | meshes | f64 refuses, f32 passes | f32 refuses, f64 passes | meshes with ids welded by narrowing | with a triangle flat in f32 |
| mesh | 13,528 | 137 (134 at rest), all crossing | 71 (5 at rest) | 68 | 8 |
| stl, tour, wild | 603 | 0 | 0 | 0 | 0 |
The 137 are in `reach_probes` (84), `sizing_theorem_rows` (29), `trimmed` (14) and seven others. The one I opened is a fixture with 1e-45 of noise in z (`r2_mesh2_probes::r2_annular_cap_with_subfloor_noise`): the exact read sees four real crossings at that scale and f32 flushes them to a plane. I did not open the other 136; that they are the same kind (crossings at f64 rounding that narrowing removes) is my guess.

ITEM 6: cost (box sweep on x, not all-pairs; the read timed is three passes: per solid f32, whole mesh, per solid f64)
| build | triangles | tessellate s | read s |
| release (tour) | 79,234 | 3.97 | 1.19 |
| release | 79,234 | 3.91 | 1.11 |
| release | 61,242 | 2.25 | 0.84 |
| release | 43,640 | 0.03 | 1.14 |
| release | 24,786 | 3.05 | 0.21 |
| debug (mesh suite) | 552,044 | 1.04 | 58.7 |
| debug | 258,268 | 0.52 | 35.9 |
| debug | 206,798 | 1.16 | 60.2 |
One pass in release is then about 5 µs a triangle on these; in debug the read is 30 to 60 times `tessellate`. The mesh suite took 4,165 s with the read against 1,216 s without.

WHAT RAN: `cargo nextest run -p mesh` (573 passed) and `-p stl` (20 passed; the one-caller guard red on the scratch hook, as it should be) in debug; the tour and demos/wild in release; the cusp ladder as a scratch test in mesh's suite; admesh 0.98.5 on the cusp bodies and the thin rod. All at default ε only.
NOT DONE: admesh on the f32-artefact meshes and the crossing rods; the other 136 f64-only crossings unopened; sweep's rows not run with the read; no exact enclosure test (the winding number is f64).
