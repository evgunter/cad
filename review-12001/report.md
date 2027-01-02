# Review G: PR 12001 (`lathe/boolean-elliptic-wall`) at 03c3c22d06, against merge base dc0b022271

**Verdict: APPROVE WITH FIXES.** No wrong body, no panic and no flip across a rounding was found. Fix 1 and 2
(a fifth reader; a claim on Interval that is false) before the merge. Main was merged at 7cd67c9262 while I read; I did not read that merge.

## Findings

1. **MAJOR, seen. A fifth reader: `pose_kind`, `crates/editor-core/src/checks/at_rest.rs:943-959`.** It gives no axis for an elliptic
   cylinder. Its doc's reason, "no pair of faces is decided on one's axis or centre, so no row names it", stops being true with this PR,
   which mints `AxesMeet` rows over such pairs. Case: a post of r 0.5, 2.4 high, slid 0.6, united with a level rod of r 0.5 through its
   middle. `Distance = 0` between the two axes holds (measured 0), and the finding stays loud, its only recourse "build them as one
   construction". With no lean the same assertion quiets it. The loud round finding also refuses at `Error`; the leaned one never does,
   so the check is weaker too. The table at `:1029` promises `Distance`. Fix: `S::EllipticCylinder` in the `Axis` arm, the doc, and a
   leaned twin of `crossing_axes_are_quiet_under_their_distance_and_a_radius_is_not`.
2. **MAJOR (a false claim; the refusals are named), seen. Interval does not hold "at 1e-11 and wider".** The PR body, the row
   `equally-wide-leaned-posts-refuse-at-interval-under-1e-11` (title, body) and the doc of `posts_of_one_circle_combine_at_the_enclosure_scalar` say so.
   The row's own fourth pair, leans (0.2, 0) and (0.7, 0), seams 0.7 and 1.1, refuses all four operations at 1e-11 and 1.5e-11, and
   builds from 2e-11. Random leans to 0.8, union and meet: 64 of 70 refuse at 1e-11, at least 5 at 1e-10 (run cut short), 0 of 70 at 1e-9, 1e-8
   and 1e-6. `f64` builds every one. The test reads `LEANS[1]` alone, which happens to pass.
   **The stated cause is doubtful.** The undecided residual follows eps: 1.47e-12 at 1.37e-12 (pair 1), 1.015e-11 at 1e-11 and 1.529e-11 at 1.5e-11
   (pair 4), so a part about eps wide goes in, and the 1e-13 noise tips it over. I suspect the crossing's own bracket; not traced.
   The normals are 1e-13 to 4.7e-13 wide by the widest component (full width), not 5e-14 to 6e-14. Checks that fail: `MappedSource`,
   `EndpointEnd`, `SurfaceResidual`, and `Escalated` at seams. Fix: correct the three texts, run all four pairs in the row; P2 may be too low.
3. **MINOR, seen. What is cut from such a pair often takes no third body.** A rod of r 0.3 through a node after `cut`/`rcut`: round pairs 96 of 96
   build, elliptic ones refuse in about half. Two causes, each with an open row that does not name this reach:
   - two pieces that share a wall: `SolidsOverlap { unread: CurvedPierceUnsupported }`, 28 of 120 third operations on general pairs refuse so even by a box
     (`carrier_eq` has no elliptic rung: `two-elliptic-cylinder-faces-are-not-read-as-one-surface`, P2);
   - a round rod on drawn posts: `EdgeInFace { gap: CarrierUnread }` (seed 1, cases 20, 28, 29, 32, 36, 42). With a box all 120 build, so I
     take the unread edge to be the rod's spline section (`a-round-edge-that-meets-an-elliptic-cylinder-has-no-roots`, P2); read, not traced.
   It is not the node alone: case 28 refuses with the rod 0.5 m from it. Fix: name this in both rows and the PR's "Not yet".
4. **MINOR, seen. The reason given for `k` is wrong; the rule itself holds.** "Stands off the two conics by up to d times its farthest reach
   over its half-width" (`cylinders.rs:598-601`), "that is how far a wall ... stands from the conics" and "leaves the flat ends 25 eps off the
   two conics" (`an_elliptic_cylinder_crosses_a_cylinder.rs:339-340`, `:388-390`). The conics stand at most 0.5 d from either wall at any k:
   with `k` taken out the worst was 0.50007 d. What stands off by about k d is a point of one wall in the section's plane from the other wall (6.55 d at k 5.6, so 1.17 k d).
   The refusal is justified for the readers that go by planes. Say that.
5. **MINOR, seen, older than this PR. `JoinDesync` "a crossing at a node the section's value does not list"** (`topo/src/boolean/node.rs:760`) where a seam
   runs through a node that stands outside the operation's region: `node_at` is asked before the landing (`factored_crossing.rs:223`, `:229`).
   12 of 640 operations at each eps, 28 of 800 with short posts, 32 of 1600 for round rods, and on main (seed 21, case 172). A kernel-fault refusal for
   a plain pose, now within reach of drawn posts. No tracker row found; file one.
6. **NOTE, seen.** With widths and axes' miss both near eps the conics stand up to 1.75 eps from a wall, as round pairs' do.
7. **NOTE, read.** `Relation::AxesMeet` is documented as "axes of revolution" (`topo/src/coincidence.rs`); an elliptic cylinder has none.

## The seven questions

1. **Section: holds.** Oracle from the two walls alone, 9000 pairs (circles drawn and leaned, ellipses, ratios to 20, axes 0.03 rad to square, 40 m off the
   origin, both orders): 0 bad. Points within 1e-14 of the coordinates, normals 4e-11, node lines 3e-12; spans and sector sides right.
   The lever never fell short (claim 4), and is up to 20 times loose.
2. **Round pairs: hold.** Full debug dump of 942 operations on main and head at the three eps (widths and misses 0 to 30 eps, seams at nodes and off):
   0 differ, the reading that the PR names included.
3. **Widths: hold as stated** at 1e-9 and 1e-6; both orders agree, nothing flips. No zone where the conics stand further than eps by width alone (finding 4).
4. **Bodies: hold.** 160 pairs, four operations, three eps, post and bore, seams free, one and both through nodes, against my quadrature: no wrong volume. Refusals: finding 5, and
   8 `PierceCurvature` at 1e-6, which round rods have too. Every split by a plane through a node is right (240 checks, 96 more on round pairs). Third body: finding 3.
5. **Readers:** editor-core finding 1; topo finding 3. Mesh: 128 of 128 results tessellate and check. STEP: 48 of 48 results, seams through nodes
   included, come back with one volume and the same cells, and mesh, at each of the three eps.
6. **`SameWidth`** is cited only where an elliptic wall is in the pair, and is true there. It reaches `tags.rs`, `pncad.pyi:9082`, both Python docs and the words in
   `coincide.rs`. I found no ratified page that lists the relations (`docs/DESIGN.md` `[coincidence]`, `INTENT-STAGE6-SPEC.md:107` name some, none all).
7. **Interval:** refuses by name, never wrong; the threshold and the place are not as stated (finding 2).

## Style

- `cylinders.rs:478-479`: `decide` still documents `RoutesToGeneralRung` "for a pose of an elliptic wall that has no reading yet (module docs)". Nothing it calls returns that now, and
  the module docs no longer say so. Sure. Q4.
- `at_rest.rs:943-947`: finding 1's doc. Sure. Q4.
- `walls_as_wide_as_each_other_cross_at_two_nodes.rs:108-130`: one pair stands for a claim on four. Sure. Q3, Q5.
- `SameWidth` / `CylinderWidths`: no test names either, so citing `SameRadius` for an elliptic pair in `glue.rs` would turn no row red; `bisector_lane_stubs.rs:104-131` is where the round pair's is read. Likely (searched, not mutated). Q3.
- `elliptic_wall.rs`, `conjugate_conic`: repeats the round-or-ellipse ending of `plane_elliptic_classified` (the read, the circle of half the sum, the ellipse) after
  sharing only `PrincipalAxes`. Unsure, as the two hold different anchors. Q1, Q7.
- `topo/src/boolean/node.rs`, `type Bisector = NodePlane`, with `bisectors`, `lying_in_bisector`, `InBisector`: names for planes that, as the docs beside them say, bisect nothing. Likely. Q8.
- `factored_crossing.rs` docs at the `lying_in_bisector` lever, `EndOnPartner` and the seam: edited lines left unwrapped mid-sentence. Likely. Q8.
- Q2, Q6: nothing. Both "Not yet" items have rows.

## What ran

Head built at opt level 1, one build at a time. The PR's four sweep rows and `a_post_beside_a_leaned_one_as_wide_combines`: pass at the three eps.
Probes: `probes-d/g/` (`probe-edits.diff` has the editor-core and Interval ones).
**Not checked:** the author's mutants, the hosted runs, the merge 7cd67c9262, Interval results against `f64` beyond the PR's row, the Python suite, clippy.
