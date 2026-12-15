PR 9299 fix pass done. Head 232429d94a (main merged in last). Commits: b23f892499, ee6d973b81, 86eef07790, 2bff68a0bf, a5b5a3c569, then the merge.

GATE on 232429d94a: `gate ok` = failure, and only from main's two known reds.
- slow set: prose_census `one_foot.rs FootUnsettled` (geom; not touched here). It runs in the slow set because the diff edits pncad-py.
- test (kernel): `the_football_revolves::a_thin_lemons_lune_and_half_take_no_row` at eps 1e-12.
- Every other job is green: lint, test (app), python, demos, the tour at 1e-12, corrupt input, wasm and sym. The closure run is green.

LOCAL on the head:
- fmt clean; workspace clippy `--all-targets --all-features -D warnings` clean.
- All 111 `scripts/gates/*.sh` pass.
- nextest `--profile ci` on mesh, stl and sweep: 3540/3540.
- The new and slow rows pass at the default eps, 1e-6 and 1e-12.
- Python suite: 1084 OK (2 skipped as slow).

F1 — refusal location at subnormal scale.
- Candidate sets are now chosen only by enclosures: `arith::bounds_of` and `ratio_bounds` give sound f64 bounds on Dy and on homogeneous points at every magnitude (subnormals, overflow, quotients). The bvh queries run on those bounds.
- Removed: EXACT_PRODUCT_FLOOR, WHOLE, `Held::estimate`, and the 1e-12/1e300/1e-290 clamps.
- `HPoint::estimate`'s doc says it is a float reading, used for reporting only. `BoundaryFailure::at` is documented as a float reading of an exact point.
- New row `a_refusal_says_where_at_subnormal_scale`:
  - at 8·2^-149, `at` must equal the exact point;
  - at 1.12e-44, 1e-40, 3e-42 and 5·2^-149, `at` must lie within the corners.
  - The reviewer's bug reproduces only at non-power-of-two scales. On the frozen head the row is red; now it is green.
- Also added `arith::bounds_hold_at_every_magnitude`, and a cancellation row whose midpoint has the wrong sign.
- Verdict path: touched only in the filter. The interval is now interval-transcendentals' DInterval, and anything it leaves undecided goes to the exact Dy path. Verdicts are unchanged in every row and across the fuzz.

F2 — linear scans fixed.
- `seen` is a `Vec<bool>`; skip and holder lists are sorted and searched by `binary_search`; `count` reads an axis ray by a half-infinite bvh query; grouping uses a HashMap and faces a HashSet.
- Release timings, frozen head → now:

| shape | sizes | frozen head | now |
|---|---|---|---|
| cubes | 4³ / 6³ / 8³ / 11³ | 0.033 / 0.305 / 1.577 / 9.98 s | 0.005 / 0.018 / 0.043 / 0.128 s |
| fan | 500 / 2000 / 8000 | 0.131 / 2.105 / 35.5 s | 0.29 / 4.71 / 75.6 s |
| book | 50 / 200 / 500 | 0.037 / 0.489 / 3.07 s | 0.087 / 1.16 / 7.2 s |

- Fans and books stay quadratic and are now about 2× slower: that is DInterval's constant. `solid.rs`'s module doc says this under "What it costs".
- Item filed: `work/tesslane/the-boundary-read-is-quadratic-in-the-triangles-through-one-point-or-line.md` (P2, cost H). It has both reviews' figures and the after figures, and says an out-of-memory kill is not a typed refusal.
- Trade-off for you to decide: in dev the stl rows run about 3× slower (thin ring 0.57 s, rod 0.33 s, bored ball 0.18 s). This is likely because interval-transcendentals and bvh build at opt 0 while mesh builds at opt 2. Overriding their opt-level is your call; I did not change it.

F3. `crates/bvh` is used (Aabb, Bvh, QuerySite); a dead triangle gets an inverted box. `bounds/bvh.rs` is deleted.

F4 — the exact arithmetic's other homes.
- PR-body paragraphs:
  - `Expansion` cannot serve: the read reaches degree 16, and subnormal underflow breaks its precondition.
  - `geom_core::exact::line_side` takes f64 corners only, not built points.
  - geom-brep's `exact_dyadic::Dy` is test-only and crate-private, so sharing it is a cross-crate change.
  - interval-transcendentals' DInterval can serve and is now used.
- Item filed: `work/tesslane/the-exact-arithmetic-has-two-homes-in-five-copies.md` (P1, M). It is on tesslane because `work.py territory` names no other program for geom-core's `exact.rs`.

F5 — in-unit cleanups.
- One `turning_order` replaces both class closures and `before_in_turn`.
- `holds` (with Holding Closed/Strict), `inside` and `separated` are one free function each.
- `along_diff` and `apart_component` (was `cross_held`) moved to `pred.rs`.
- `Along::Interior` is now `Box<Across{chord, plane}>`.
- Made loud: `unwrap_or(u32::MAX)` and `unwrap_or(0)` are `unreachable!`, and pncad-py's `patch_of` is loud.
- The class-point search is kept and documented. The row `a_class_is_read_from_a_point_on_no_other_triangle` goes red when the search is allowed onto other triangles.

F6 — the "positive volume, so the mesh can be exported" sweep.
- Fixed, 15 sites:
  - docs/GUIDE.md;
  - docs/guide/meshing.md: the positive-volume paragraph and Step 6;
  - docs/guide/fail-loud.md;
  - pncad export.rs scope doc;
  - stl lib.rs comment;
  - export_acceptance: the assert and its doc;
  - the `v > 0` asserts in the tour and wild demos;
  - docs/renders scenes.rs, which now calls read_bounds;
  - pncad-py mesh.rs and the .pyi `triangles` docs;
  - the test_mesh.py docstring;
  - the tags/errors counts and the "boundary's own" wording.
- Not this class:
  - topo's "+V global orientation" (that is B-rep validation);
  - `trimmed.rs` ~5006 (a thick body, where check_volume means something);
  - per-triangle orientation in `types.rs`;
  - the rows asserting `signed_volume > 0` on thick bodies (a necessary condition);
  - stl tests' "watertight export" wording.
- Blind spots: I also searched other phrasings ("positive for a closed", "watertight…export") and the Python tests. What the pattern can't match is a premise implied without being worded, e.g. code that assumes it after a volume check without saying so.

F7 — false sentences fixed.
- `bounds.rs` `# Errors` now gives the real order.
- `validate.rs` and reach_probes: an empty mesh passes once δ·area ≥ V, and an inside-out one once δ·area ≥ 2V.
- `Bounds`' doc says what it proves and what it does not.
- Finer-δ tail: only Edge, Winding and Side carry δ and the tail, and the code, Display and pncad-py `Mesh.chordal` now agree on that.
- The doctest is `compile_fail,E0308`.

F8 — rows.
- reach_probes `geometry_reading` always calls check_volume, so its assertion can go red.
- Snowman:
  - the row is renamed `a_cap_thinner_than_delta_bounds_a_region` and is in the slow filter;
  - its two remaining cells (45°/300°/δ0.3 and 68°/0°/δ0.1) are asserted refused with Winding −1.
- New rows:
  - exactness at mesh level: `a_touch_and_a_crossing_only_exact_arithmetic_tells_apart` and the sheared row (unimodular map; a mutant deciding by midpoint or zero goes red);
  - `a_corner_at_minus_zero_is_the_corner_at_zero`;
  - `a_cavity_passes`;
  - `two_boxes_face_to_face_are_refused` (Side);
  - stl winding +2: `a_rod_in_a_cavity_is_written_only_at_a_delta_that_parts_its_faces` (slow filter). The stl −1 rows were already there;
  - which arm is reported when both fail: Winding, stated in the doc of `a_point_winding_two_fails`;
  - collinear triangle through a writer: `export::a_collinear_triangle_passes_the_read_and_the_writers_refuse_it` (DegenerateTriangle);
  - `f32_narrowing_turns_a_touch_at_a_point_into_a_crossing` (passes at scale 1, winding 2 at scale 0.1). Item filed: `work/tesslane/f32-narrowing-can-turn-a-touch-into-a-crossing.md` (P3).
- Differential oracle: the reviewer's i128 oracle is now `a_solid_mesh_bounds_a_region_fuzz.rs`, gated to the bounds paths.
  - Each soup gets seven variants. Verdicts must agree across all of them; the full report must agree under 2^120, 2^-149 and a shift.
  - At effort 100: 2000 soups, zero findings. At effort 1 it takes 0.17 s.
- Mutants run and restored, each caught:
  - the class point allowed on other triangles;
  - undecided resolved by midpoint, or taken as zero;
  - no −0 matching;
  - the old held_by, which the subnormal row catches.
  - The first pass's M1–M10 still hold.

Argued down, as briefed:
- The `unreachable!`s are kept; empty meshes and the writers' f64 DegenerateTriangle are unchanged; Python's StlError fields are unchanged.
- No row covered the f64/f32 split (I grepped export), so it is filed: `work/export/stl-normals-and-degenerate-triangles-are-read-on-f64-and-the-boundary-on-f32.md` (P3).

For you:
- Five existing work files still cite the old snowman name `a_cap_thinner_than_delta_encloses_its_volume`. I did not edit them (the brief forbids it):
  - work/tesslane/how-few-pieces-a-turn-the-angular-cap-can-allow.md
  - work/tesslane/a-thin-cap-clipped-by-a-third-face-meshes-nearly-flat.md
  - work/tesslane/a-body-thinner-than-delta-meshes-inside-out-and-nothing-refuses-it.md
  - work/tesslane/the-mesh-cures-a-side-two-faces-can-both-make-three-ways.md
  - work/tesslane/a-tilted-circle-near-a-sphere-pole-refuses-at-the-sphere-arm.md
- The head is frozen at 232429d94a until you say otherwise.
