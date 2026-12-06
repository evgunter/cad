# M25 — what main loses if `Real::chosen_point` is taken out

`origin/main` 2faa5ce153. **Arm X** = `surface_anchored_at` reads `at` as it is (`probe/m25/armX.diff`). The `Interval` and `Sym`
overrides stay, so no row pins `chosen_point` itself. Hosted CI's build flags (opt-level 1, LTO off); `--profile ci
--ignore-default-filter`; local, 3 test threads. **Measured** unless marked "read". Data: `probe/m25/`.

## Arm X is not green, but it moves only PR 7659's rows

| ε | rows run | red under X | red under X, green on main |
|---|---|---|---|
| default | 17,906 (geom-core, geom-brep, topo, sweep, editor-core; fast and slow) | 62 | **1** |
| 1e-12 | 712 (the rows PRs 7659/8270 name + every props / volume / mass / anchor / frame-cost / band-mixed / seam-pose row) | 11 (3 killed for memory, 1 out of time, as on main) | **4** |
| 1e-6 | the same 712 | 5 | **1** |

### The rows that turn red under arm X
- `geom-brep extent::anchor_rows::a_face_anchor_is_read_at_a_point_and_keeps_the_carrier`, at every ε. It is PR 7659's own row
  (its mutant (a)): "the anchored origin" is up to 2.7e-9 wide.
- **At 1e-12 only:**
  - sweep `parallel_cylinder_join::a_rod_tipped_off_parallel_over_a_long_wall_is_read_as_skew` and
    `…::a_tipped_rod_reads_alike_in_both_operand_orders`: "the tipped rod is not a finished body: VolumeUncomputable face 3v1
    `props_cylinder_circle_off_axis` [0, 1.3074e-12]".
  - editor-core `union_fold_face_face_touch::a_carrier_whose_origin_stands_far_off_hands_on_the_pass_s_line`: back 300 refuses
    `props_cylinder_circle_off_axis` at hi 1.5357e-12, outside its pin (1e-12, 1.15e-12].
  - These are PR 7659's table, to the digit (1.3074e-12, 1.5357e-12).

### Unchanged under arm X
- `torus_touch_off_faces::the_off_face_touches_build_at_every_scale`: green under both arms at all three ε.
- PR 8270's row, `volume_premises_door_bodies::walked_and_lifted_agree_bitwise…`: green under both arms at all three ε.
- **The other 61 default-ε reds are red on main too**, re-run on main and compared row by row. 58 print the same text, two
  differ only in a path or a fuzz seed, and one (`topo boolean::section_cert::square_search…`) is a flaky fuzz row red in one run
  of each arm. Main at this commit is red here on, among others, revalue_corpus ×10, the seat4/7/8 digests, m10_p_lift, sym_9,
  and several sweep germ and spiric rows.
- **Rows that run out their time on both arms:**
  - sweep `reach_cone_root_lane::every_op_on_a_cone_wall…` (default ε) and `verbs_germarms2::a_rod_through_a_drum_wall…`
    (1e-12): still running at 44 min.
  - `germ_plane_torus_frame::a_general_pose…` (1e-12): run alone, it fails identically on both (`RingHoming Uncrossable`).
  - the two `torus_doors_join` rows (1e-12): run alone, they pass on both.

## Box lane: drives unchanged, but one curved-face measure is lost
- **The plates (M22e's document) drive identically on main and arm X.** Every drive certifies whole: ± 0.05, one leaf each
  for the three pairs and the triple; ± 0.1, 1 / 6 / 1 / 12 leaves (r,depth / r,x / depth,x / triple). About 0.1 to 0.7 s a drive.
  These numbers are not comparable with the probe tree's.
- The tour was not run. Arms 4 and 4b were not run: they live on the probe tree's `m16` module, not on main.
- **The member check (item 4).** Volume of the plate's body over the certified leaf, at `Sym<Interval>` with the drive's own
  dials, against `f64` members at every corner and five interior points:

  | box | main | arm X |
  |---|---|---|
  | r ± 0.02 / 0.05 | [1.860, 1.942] / [1.796, 2.000]; 7 of 7 members contained | identical, bit for bit |
  | x ± 0.02 / 0.05 | [1.875, 1.928] / [1.835, 1.968]; 7 of 7 contained | identical |
  | **depth ± 0.02** | **[0.873, 2.931]**; 7 of 7 contained | **unread**: VolumeUncomputable, face 7v1, `props_chart_junction_closed`, margin Invalid |
  | **r,depth ± 0.02** | **[0.815, 2.972]**; 9 of 9 contained | **unread**, the same |
  | depth ± 0.05, r,depth ± 0.05 | unread (the same junction) | unread |

  - No member falls outside any enclosure, in either arm.
  - Plain `Interval` reads no volume over any box, in either arm.
  - **So the chosen point is what lets a depth-varying curved-face measure be read at ± 0.02 on this plate.** Without it the
    junction's margin goes invalid, the open issue's row, at a narrower box than it does on main.

## Read, not run: who reads the re-anchored origin
- `topo::props::rounding_bound` (`props.rs` ~1854): reads `frame.origin()` **as a point**, the lever `reach = |origin − about|₁` in
  a stated rounding bound. A wider origin only widens the bound.
- `topo::props::closed_form_of` → `geom_brep::props::curved_face_holding` (`curved.rs` ~1961):
  - the cylinder arm passes `origin` into `cylinder_face`;
  - it is read in arithmetic: the predicates `props_cylinder_circle_off_axis` (`Line{origin, axis}.offset(centre)`) and the rim
    incidence (`w = centre − origin`), and the flux terms;
  - each is a quantity of the axis as a set (a distance to the line, a flux), so the point choice changes its width, never its
    value;
  - the cone, sphere, torus and spindle arms read intrinsic datums, which are not re-anchored.
- **Nothing stores, compares, keys on or reports the re-anchored origin**: the anchored surface is local to the measure and
  dropped after it.

## Not run
- Full five-crate runs at 1e-12 and 1e-6: only the 712-row set above.
- The tour. Arm X with 4b.
