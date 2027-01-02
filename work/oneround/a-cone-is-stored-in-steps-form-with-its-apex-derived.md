---
id: a-cone-is-stored-in-steps-form-with-its-apex-derived
kind: unit
title: a cone is stored in STEP's form (an axis point, its radius there, its slope) with its apex derived
status: dispatched
opened: 2026-12-19
priority: P1
cost: H
branch: oneround/cone-held-at-its-circle
---


From the reach-lengths design fork on `[ev]` PR 9580 (both designers agree; `analysis/design-fork/oneround-reach-lengths` @ `a87a18e38ff`).

**The class it lifts (N1).** A cone nearly parallel to its axis stores an apex at about r·L/δ, which passes the run's rounding reach. PR 9580 refuses it, pinning `sweep revolve_axis_gaps::a_kink_in_a_pocket_has_the_outer_loops_reading` (default ε, apex about 4.0e6 m) and topo's `a_seamless_frustum_band_does_not_hold_its_apex` (least ε, apex 10 km) to the refusal; this unit turns them back. At the default ε the class arises only from a revolve profile transformed in float32 or at 6–8 digits (a wall 10–200 nm off parallel). Precision alone tilts no wall.

Since 2026-12-22 PR 9580 asks no cone's apex, so it refuses neither; the exception waits on this unit, which is why it is P1 (a gap that a design page discloses).

**What main refuses for the same cause** (PR 9580's second delta read, `review/PR-9580/delta-1.md` @ `2fe6531365`; measured on main `d110898afe`): a slender cone cut in half by a plane that holds its axis. A tank of radius 100 m narrowing 0.3 mm over 10 m at ε 1e-9, and a column of radius 1 m narrowing 1 mm over 2 m at 1.37e-12, both refuse with the apex's stand-off from the plane undecided: the apex is derived 3,300 km (2 km) away, and its rounding there passes the band. The whole bodies build. The cut's rulings need no apex; they are read at the piece once the cone is stored there.

**What this unit has to win back at import** (PR 9580's import rule, `at_its_stored_point` in `crates/step-import/src/build.rs`, against main's). PR 9580 holds a slender cone's ruling in the session box where main holds it at the apex. Main's ruling rounds as the cone's own chart does from there, and one held in the box does not, so some seamed frusta that main imports are refused by a residual the size of ε:

- At the least ε, of six families of 200 frusta with apexes 1 to 240 km off, main imports 504 of the 1,200 and PR 9580 313.
- At 1e-9, of a grid of 588, one frustum (its apex 5,000 km off, at two of the three declared coincidences) imports on main alone. Over that grid PR 9580 imports more than main: 465 against 389, and 261 against 183 at the least ε.

A cone stored at the piece has its chart and its rulings round alike there. The generator is `seamed_frustum(r, r − taper, h, false)` in `crates/step-import/tests/a_seamless_frustum_wall_stands_at_the_origin.rs`, in mm, each file imported and counted if it is `Ok`:

- The families, at the default import options: `(r₀, h, taper)` of (20000, 100, 0.3), (5, 10000, 0.05), (100, 1000, 0.01), (1000, 10000, 1), (500, 1000, 0.05) and (10000, 10000, 0.5), with `r = r₀·(1 + i/1000)` for `i` in 0..200.
- The grid: `r` of 1, 5, 25, 100, 500, 1000, 5000, 20000, 100000 and 400000; `h` of 100, 1000, 10000 and 100000; `taper` of 1e-4, 1e-3, 5e-2, 0.3 and 3, where less than `r`; `eps_in` of 1e-9, 1e-7 and 1e-6.

**The state** is `crates/geom-core/README.md`, "Where a carrier is held": `Surface::Cone` stores a point of its axis, its radius there and its slope, and its apex is derived. It stores the slope already (PR 10890). From the design fork (`design/where-a-carrier-is-held/` on `oneround/design-carrier-{726132bd,bbc298c6,581626f1}`), where all three designers agree:

- **The distance** is `(ρ − r − k·h)/√(1 + k²)` and a line's quadratic is formed from `ρ² − (r + k·h)²`, a polynomial in what is stored, so `ConeCharge` and `ConeRootSlack` have nothing left to charge. For a wall that narrows by 0.1 µm over 1 m, uncharged line roots err by 14 mm from the apex and by 1.4e-14 m from the held circle.
- **Storing the apex moves the surface itself** (7e-10 m at that wall), which no re-posed reading recovers.
- **A mint** holds the cone at the end of its generator nearer the apex, so a wall that ends on the axis is held at its apex, at radius zero. An import keeps the file's point, radius and slope, also where the face reaches the apex. A point outside the box moves to the nearest to the world's origin on the half that the faces use, the apex being its end. A file whose face lies on the half opposite its stated circle is held on the face's half.
- **An offset** by `d` moves the held circle along the normal, `c − axis·d·sin α` and `r + d·cos α`, which keeps every (u, v). Where the circle passes the apex the offset is held at its new apex.
- **Two cones as one carrier** compare axes, radii and slopes over the pair's own extent, never apex against apex.
- **The readers that want the apex as a point** (apex rulings, apex vertices, mesh fans) act where the piece reaches it. A closed form that used it as a datum is formed from the held circle.
- **The radius's sign** follows `[ev]` PR 10985 (HONEONE's: a cone is one nappe). On a yes the radius is a length, and a narrowing wall turns its axis. On a no it is this unit's to weigh, and the designers would take a length then too: the sign and the axis's sense say one thing twice. The two units edit the same mints, so their order is agreed with HONEONE first.
- **To pin:** the union of two coaxial frusta of one wall (radius 1 m, narrowing 1 mm over 2 m) refuses at 1e-9, where cylinders build. That the far apexes cause it is likely and not isolated. A whole frustum of radius 1 m narrowing 0.05 mm over 1 m does not revolve at the least ε.

**The size**, as the floor lane scoped it (unchecked): cones are matched at about 850 source sites, and about 1,500 lines in about 200 files name the apex (topo 805, geom-brep 478, mesh 117). L to XL.

**In steps:** first the radius beside the apex, every mint at radius zero and every apex read through one accessor, which changes no behaviour. Then the readers, family by family. Then the mints. Then the box asks a cone like a cylinder, and the *Not yet* leaves both README sections. `geom-brep`'s O1 and "The consumed extent"'s example of an apex are re-worded with it.

## The readers of the apex

Step 1 gave the cone its held point and radius (`geom::Cone`, `crates/geom/src/surfaces/cone.rs`) and one accessor for the apex (`Cone::apex`, with `apex_frame` and `apex_v`), which every reader below asks. The families cut step 2.

**A. The apex as a point of the piece** (a ruling, an apex vertex, a fan). These keep the accessor, over a region that reaches the apex:

- geom: `cover::readings::Apex::with`, the tip of a cover whose face holds the apex.
- geom-brep: `SurfaceCurve::from_apex`, `section_side_as`, `chart_singularity::analytic_points`, `ssi::enclose::cone_apex`; in `props/curved.rs`, the material sign, `iso_rectangle_sides`, `require_one_chart_branch` and `curved_face_read`.
- topo: `sector_face::resolve`, `face_normal`'s `cone_point` and outward normal at a foot, `link` (`of_tangent`, `chord`), `boolean::join` (`segment_arm`, `two_rulings`, `cone_apex_plane`, `pair_section_straight_at`), `boolean::face_run`, `ruled_region::of`, `cell_region::cuts_in_one_piece`, `cover` (`cone_face_reach`, `cone_hull_may_miss_apex`, `face_ends`, `minted_face_cover`, `face_cover_in`), `injective` (`face_nappe`, `singular_ends`), `props::quad_lane::rim_face`, `pcurves::decision::apex_nappe`.
- step-import: `build` (`choose_by`, `generators_through`, `singular_point`), `normalize::singularity::of`.

Of these, `face_nappe`, `face_ends`, `generators_through` and the covers also run on walls that stop far from the apex. There they want the held circle.

**B. A datum that the held circle can give:**

- *Distances and curvature* (geom-brep): `carrier_distance` (with `cone_reach`), `curve_face::pose` (`culled`, `line`, `conic_quadric`, `quadric_harmonics`, `conic_quadric_noise`, `within_reach`), `implicit` (`one_sheet_radius`), `ssi::jet::implicit_path_jet`, `boundary_move::face_excess`, `contact` (`gradient`, `along`), `pcurve_cache::line_incidence::critical_fractions`; sweep's `blend::reach` (`surface_distance`, `sheet_fn_own`, `sheet_fn`) and `blend::arms::trace`.
- *Pairs and sections* (geom-brep): `intersect` (cone against plane, sphere, torus and cylinder), `section_bounds::of`, `pair_section` (`coaxial`, `cones`, `cone_torus`, `plane_cone`, `ruling::coverage`, `spline_implicit::faces` and its `patch`; `cones` and `ruling::coverage` are being moved on `oneround/cone-rulings-beside-the-region`, to a circle beside the region, whatever the cone's hold), `shared_ruling::of`, `coaxial_cones::cone`, `carrier_resolution`, `patch_carrier`; topo's `boolean::section_cert`, `boolean::trace::on_nappe`, `lean::of`, `ring_path::of`, `solid_contain::face_geo_arms`.
- *Offsets*: geom-brep's `offset` (`ConeOffset`, which mints at the new apex); topo's `offset_axial`, `offset_derive::holds_the_move`, `offset_nappe` (`face_nappe_reading`, `read_group_nappe`), `replace_face` (`transport_curve`, `offset_charts_staged`), `readback::face_pose`. `ConeOffset::shift` changes meaning with its mint: an offset that moves the held circle along the normal keeps `v`, and its shift is zero.
- *Mass* (geom-brep): `props::cone_shape`, whose heights and slants stand on the apex.
- *One record*: step-import's `one_record::round_gap`, topo's `pcurves::decision::axis_distance`. step-import's `snap::datum` gives a cone's held point, and each of its callers reads a cone by its axis instead, so nothing turns on it. Every comparison of stored numbers reads one cone held at two points as two: `Surface::shares_content_by` (`locus_certificate`, `contact`, `pcurve_cache`, `ssi::pose`), `Surface::paired_with` (topo's `chart_region::surface_bits_equal`), and the folds of `Surface::data` that key or compare by it (mesh's memo key, and what `topo::validate` and `ssi` read of it). An identity missed so is a refusal or a second reading, and never a wrong answer: each says here whether it keeps that or compares by the wall.

**C. Conic and line roots on a cone**, which wait for `oneround/conic-root-slacks`: `implicit::conic_cone_form` and `conic_form_sup`, `line_quadric` (`line_method`, `line_cone_roots`), `conic_quadric` (`conic_quadric_method`, `off_the_apex`), and the `ConeCharge` and `ConeRootSlack` that go with them. `conic_cone_form` misses its bound at `f64` on a cone held at a circle, so it moves before any mint holds one: `work/oneround/a-cone-sections-form-derives-its-apex-at-f64-as-if-it-were-exact.md`.

**D. Certified readers.** The apex derived at `f64` carries a rounding that nothing bounds, so a reader that lifts it as an exact point is wrong for a cone held at a circle: `ssi::enclose` (three enclosures), `ssi::crossing::of`, topo's `section_cert::Cone::new` and `cone_torus`. Each builds a form of its own about the apex. The pattern for them is F's: the origin is the held point, a stored number that lifts exactly, and the axial part carries the held radius.

**E. Readers that take `v`, or a height, as measured from the apex.** They name no apex, so no search for the accessor finds them, and at radius zero nothing shows them. Each has to be moved before a mint holds a circle:

- geom-brep: the closed forms of `pcurve_cache` (a ruling, a rim, a focal section: their derivation, incidence, images and envelopes), `chart_singularity`'s `ShapeKind::Cone`, `row_contact::row_clear_of_singularities` (the sign of `v`), and `pcurve_cache::projected`, below (F).
- topo: `injective` (`singular_ends`, `chart_regular`, `present_chart` and `face_nappe`), `chart_region`'s lever in `v`, `pcurves::decision::axis_distance`, `chart::Chart::poles` and `clearance::singular_lines` (the apex's `v`), `clearance::window_of` (the window that a face's cells are cut from, which off the face drops a touching pair and answers `Holds`), `cell_region::path_on_face` (which nappe a path's places lie on, read as the sign of `v`: from a circle a head runs through the apex onto the other nappe), `replace_face`'s apex window and `transport_curve` (slants from the apex moved by `ConeOffset::shift`, now by its `slide`).
- **Not moved yet:** topo's `ruled_region::RuledFaceRegion::aimed`. It takes `|v|` for the target's reach from the apex, so from a circle the two legs of an aimed path can part, and `p` is given another point's side with no refusal (found by the review at `73403e919ca`, by reading). It goes with family D, before any mint.
- mesh: `sizing::cone_face_rho_max`, `cert::cert_cone`, `chart_table` (`Analytic::Cone`, its rows, their ends and the development), `trimmed` (`CdtPlane`, `reach_graded`), and the memo's `ProjectedChart::Cone` key.
- step-import: `normalize` (`mint_band`'s and `seam_vertex_on_loop`'s nappe, and the seam's generator), `normalize::singularity`'s nappe.

`Cone::radius_along(v)` stands for `v·sin α`, `Cone::above_apex` for the height and `Cone::slant_from_apex` for the slant, and a row for each reader holds it to one answer from the apex and from two circles. Mesh's `Apex::slant` keeps a copy of the slant: it carries the apex's `v` through its chart table.

**F. The projected image and its composite readers** stand where the cone is held. `projected::chart_frame` gives the held frame, the image's second channel is `z·cos α + (σ·ρ − r)·sin α`, and every place that read `z·sin α` reads the axial part `z·sin α + r·cos α` (`canonical_form::cone_axial`). The frame and the metres (`Meters::of`) always go together, so what moved with them is every reader of the pair: `curve_face::composite::chart` and `curve_face::end_root::composite`, check 4's second limb and its twin, `Placement::over`, `patch_carrier`, and `ssi::residual::ImplicitForm` with `ssi::certify::chart_partner_form` on it, which derives no apex now. The apex is read from the held circle in three places only, each about the apex itself: an image's end on it, a nappe's points behind it, and `ImplicitForm::off_apex`. Nothing needs `chart_frame` to hand out the apex. A slender wall's spline image certifies from a circle beside it (`a_projected_image_is_one_or_a_refusal_wherever_the_cone_is_held`). Its conic image waits for family C's form.

**The mutant that finds a missed reader** is a build that holds every revolved wall at a circle of its own, and beside it one that holds every cone built at its apex a stated height up. The circle stands at a wall's far end in one run and inside the wall in another: only from inside does `v` change sign over the wall, which a reader that takes the sign of `v` for the nappe needs before it shows. The switches are on `oneround/cone-mutant-never-merge`, so that each step runs the same build. The run with the circle inside the wall is on `honeone/cone-mutant-interior-never-merge`, one commit on those switches. The fast rows that it reds and that E leaves are of family B (the mass readers' `CircleOffAxis` on a slender wall), state a `v`, an apex or a stored cone themselves, or meet the cost below.

**What a circle costs: the rounding of its distance.** At the apex a carrier's place against the wall is a difference of stored numbers. From a circle it is that less the held point, so it carries a rounding of the distance between the two. A reading beside the apex that needs more digits than that refuses, and answers nothing wrong. Three rows show it with the circle 0.75 m from the apex, and each reads again with the circle nearer: `near_a_narrow_apex_the_windings_refuse_before_the_winding` (at `Interval`, a rim 1.1e-8 m from the axis; reads at 0.1 m), `a_chamfer_section_admits_while_its_inputs_are_narrow_against_the_band` (at 0.3 m) and `a_sliver_beside_the_apex_reads_it_by_its_orientation` (at 1e-5 m). So a mint's choice of circle matters where the face runs down to its apex or near it.

**Four rows for the step that mints circles** pin a last digit on a cone held at its apex, and a circle inside the wall rounds past the pin. Each takes a bound of its own when its cone is minted at a circle:

- sweep `a_frustums_zero_pad_carries_its_closed_forms_rounding`: the volume is 4.16 roundings off, where the row allows 4.
- geom-brep `cone_residual_covers_both_nappes_and_apex`: the residual at the apex is an exact zero from there, and 9.6e-17 from a circle.
- geom-brep `a_cone_image_at_a_steep_sample_certifies`: pins the bits of the widest read, 2.5e-15 from the apex and 4.4e-15 from a circle.
- geom-brep `a_ruling_on_a_narrow_cone_encloses_its_envelope_tightly`: 26.9 roundings wide, where the row allows 26.

**A cone's frame has its origin at the held point**, and `Surface::frame`, `Surface::axis_line`, `Cone::held_frame`, `Cone::held_point`, `Cone::axis_line` and `ChartInverse::frame` compile unchanged for a reader that takes it for the apex. Every production call of them that a cone reaches (listed by the compiler, with the accessors marked deprecated) takes the origin for one of these:

- *A point of the axis, any one doing* (a distance or a foot off the axis, an azimuth, a side): `curvature_arm`, `chart_singularity`'s loop axis, `shared_ruling`, `pair_section::winds::channels`, `cones`' loop axis, `on_surface`'s mirrored circle, `ruled_region`'s frame, `face_normal::cone_point`, `link`, `slit::bend_across`, `clearance::support_separation`, `offset_axial`'s seed, `pcurves::decision::half_turn_off`, `snap`, `pair_section::coaxial`'s meridian, step-import's ring sweeps and azimuths.
- *Its directions alone*: `intersect`'s `ApexFan` and seam, `SurfaceCurve::from_apex`, `chart_singularity`'s edge shapes.
- *The held point, with the held radius beside it*: `implicit`, `circle_distance`, `edge_wedge`, `closed_bound`, `section_circle`, `cover` (`carrier`, `readings`), `along`, `part_distance::off_round_along`, `on_surface`'s parallel and nappe, `farthest_at`, mesh's `join`, `step-export`, and every reader that places the cone again (`blend`'s junction and surgery, `transform`, `quad_lane`, `limb2_twin`, `ssi::pose`).
- *A point to pose a search about*: the `Anchor`s of `ssi` and `spline_implicit`. Any point is sound there, and one near the wall is better.
- *A candidate direction*: `separation`'s `touching_axes`, between two origins. The proof along it is its own, so another origin can only lose or gain a candidate.
- *The apex*: `mint_band`'s seam and the coaxial doors' lever (`DoorReach::about`), both mended in E. The others that want the apex ask `apex_frame`.

**The order:** E, F, then D, each before any mint holds a circle, and family C's `conic_cone_form` with them.

## Which readers a body reaches past the rounding reach

**A body can hold an apex past the reach, and it need not be an odd one.** At the least admitted ε (1.37e-12) the reach is 3.5 km. A boss 100 m in radius and height that narrows by 2.5 cm in a metre has its apex 4 km off, and revolves, as does one of 1 m that narrows by 0.15 mm in a metre, 6.7 km off. What stops a body is its own certificate, when it is made, and not the reach: of 1 m at 0.1 mm in a metre (10 km) the revolve refuses at `ChartResidual`, of 400 m at 10 cm in a metre (4 km) at the cone's analytic rung, and one of 100 m by 20 m at 1 cm in a metre (10 km) builds. At 1e-9 the reach is 2,533 km, and a wedge whose apex is 10,000 km off builds.

**A line's two readers ask for the reach** (`geom_brep::implicit`'s `apex_within_reach`, for an edge and for a ray), and refuse past it. None below asks.

**For whoever reads this later: a boss of 100 m with 2.5 cm of draft a metre is an ordinary body at the least ε, and no answer on it was found wrong.**

**Reached.** Eight such bosses at 1.37e-12, their apexes 3.5 to 10 km off, went through every operation named here, and each ask of a cone's numbers was logged by its caller. *Most* stands for eight operations or more, the revolve that makes the boss among them, so every such body reaches the reader. The splits are by a plane, the rim blends a fillet and a chamfer, `STEP` a round trip, `separation` the least distance from a second boss, `stacked` a union with the next length of one wall, and the rest are tools cut from the boss.

*From a circle* says what each reads once a cone is held at a circle beside its wall. It is told from the code and the families above, and nothing was run for it.

- **held** (24): the held point, or a radius there, and no apex. The mint alone takes it off the far apex.
- **moves** (32): the apex as a datum that the circle can give (families B, C and D). It asks a derived apex until the reader is moved.
- **apex** (22): the apex itself, as a point of the piece or as where a height's sign turns (family A, and the nappes). It still reads a derived one after the mint, so these are the ones to read then. Those that ask only which nappe a height is on have that from `Cone::radius_at`, but decide it as a length from the apex.

| Reader | Reached by | From a circle |
|---|---|---|
| `geom-brep/chart_singularity`: `analytic_points` | most | apex |
| `geom-brep/chart_singularity`: `g` | STEP | held |
| `geom-brep/chart_singularity`: `nappe_at` | STEP | held |
| `geom-brep/chart_singularity`: `step_bound` | STEP | held |
| `geom-brep/contact`: `gradient` | most | moves |
| `geom-brep/contact`: `gradient_piece` | ball, split off-axis | held |
| `geom-brep/curvature_arm`: `arms_along` | most | held |
| `geom-brep/curve_face/carrier_distance`: `cone_reach` | coaxial ball, torus | moves |
| `geom-brep/curve_face/conic_quadric`: `conic_quadric_method` | ball, coaxial ball, torus | moves |
| `geom-brep/curve_face/pose`: `conic_quadric` | ball, coaxial ball, stacked, torus | moves |
| `geom-brep/curve_face/pose`: `culled` | ball, coaxial ball, stacked, torus | moves |
| `geom-brep/curve_face/pose`: `quadric_harmonics` | most | moves |
| `geom-brep/curve_pair/on_surface`: `from_apex` | most | apex |
| `geom-brep/curve_pair/on_surface`: `parallel` | most | held |
| `geom-brep/curve_pair/on_surface`: `section_side_as` | most | apex |
| `geom-brep/implicit`: `cone_elevation` | most | held |
| `geom-brep/implicit`: `cone_gradient` | most | held |
| `geom-brep/implicit`: `implicit_hessian_form` | most | held |
| `geom-brep/intersect`: `cone_cylinder_section` | cross rod, upright rod | moves |
| `geom-brep/intersect`: `cone_sphere_section_read` | ball, coaxial ball | moves |
| `geom-brep/intersect`: `cone_torus_section_read` | torus | moves |
| `geom-brep/intersect`: `plane_cone_section_read` | STEP, ball, bar, coaxial cone, cross rod, crossed cone, split flat, split oblique, split off-axis, split upright, stacked, upright rod | moves |
| `geom-brep/intersect/section_bounds`: `of` | ball, split off-axis | moves |
| `geom-brep/offset`: `apex` | shell | moves |
| `geom-brep/offset`: `cone` | shell | held |
| `geom-brep/pair_section/cone_torus`: `coaxial_touches` | torus | moves |
| `geom-brep/pair_section/cone_torus`: `decide` | torus | moves |
| `geom-brep/pair_section/cones`: `carrier` | ball, coaxial ball, coaxial cone, cross rod, crossed cone, stacked, upright rod | moves |
| `geom-brep/pair_section/ruling`: `of` | ball | moves |
| `geom-brep/pcurve_cache`: `azimuth_lever` | most | held |
| `geom-brep/pcurve_cache`: `azimuth_lever_inf` | ball, split off-axis | held |
| `geom-brep/pcurve_cache`: `cone_conic_incidence` | most | apex |
| `geom-brep/pcurve_cache`: `derive_class_zero` | most | apex |
| `geom-brep/pcurve_cache`: `focal_cone_vertex_envelope` | split oblique | held |
| `geom-brep/pcurve_cache`: `focal_section_envelope` | split oblique | held |
| `geom-brep/pcurve_cache`: `incidence` | most | held |
| `geom-brep/pcurve_cache/closed_bound`: `chart_image` | most | held |
| `geom-brep/pcurve_cache/line_incidence`: `critical_fractions` | most | moves |
| `geom-brep/pcurve_cache/projected`: `nappe_of` | ball, fillet, revolve, separation, split oblique, split off-axis | apex |
| `geom-brep/pcurve_cache/projected`: `projected_envelope` | ball, split off-axis | held |
| `geom-brep/props/curved`: `boundary_material_sign_holding` | most | apex |
| `geom-brep/props/curved`: `curved_face_read` | most | apex |
| `geom-brep/shared_ruling`: `of` | STEP | moves |
| `geom-brep/ssi/crossing`: `of` | ball | moves |
| `geom-brep/ssi/enclose`: `cone_apex` | ball, split off-axis | apex |
| `geom-brep/ssi/enclose`: `implicit_enclosure` | ball, split off-axis | moves |
| `geom-brep/ssi/enclose`: `implicit_gradient_enclosure` | ball, split off-axis | moves |
| `geom-brep/ssi/enclose`: `implicit_sign_enclosure` | ball, split off-axis | moves |
| `geom-brep/ssi/jet`: `implicit_path_jet` | ball | moves |
| `geom-brep/tangent`: `circle_span_bounds` | fillet, stacked | held |
| `geom/chart_point`: `channels` | most | apex |
| `geom/chart_point`: `foot` | most | held |
| `geom/cover/readings`: `with` | most | apex |
| `mesh/chart_table`: `of` | tessellate | apex |
| `step-import/build`: `generators_through` | STEP | apex |
| `step-import/build`: `posed` | STEP | moves |
| `step-import/normalize/singularity`: `of` | STEP | apex |
| `sweep/blend/arms`: `trace` | chamfer, fillet | moves |
| `sweep/blend/reach`: `sheet_fn` | chamfer, fillet | moves |
| `topo/chart`: `poles` | tessellate | apex |
| `topo/clearance`: `cone_slants` | separation | held |
| `topo/clearance`: `singular_lines` | separation | apex |
| `topo/cover`: `cone` | separation | held |
| `topo/cover`: `cone_hull_may_miss_apex` | most | apex |
| `topo/cover`: `cone_region_reach` | split flat, split oblique, split off-axis, split upright | apex |
| `topo/cover`: `face_cover_in` | most | apex |
| `topo/face_normal`: `carrier_desc_on` | most | moves |
| `topo/face_normal`: `cone_point` | most | held |
| `topo/offset_axial`: `classify` | shell | moves |
| `topo/offset_axial`: `rigid_shift` | shell | moves |
| `topo/offset_axial`: `surface_residual` | shell | moves |
| `topo/offset_nappe`: `face_nappe_reading` | most | moves |
| `topo/pcurves/decision`: `azimuth_rate_at` | most | held |
| `topo/props/quad_lane`: `rim_face` | ball, split off-axis | apex |
| `topo/props/quad_lane`: `translated_surface` | most | held |
| `topo/replace_face`: `tips_outside` | shell | apex |
| `topo/ruled_region`: `of` | most | apex |
| `topo/solid_contain`: `face_geo_arms` | most | moves |

**What came of it.** No wrong answer was found. Volumes, meshes, a point in a solid (12 and 100 ε to either side of the wall) and a STEP round trip answered on each, and the volumes agree with the closed form. Flat splits built up to 6.7 km, and shells and every rim blend up to 4 km. Four bosses, of 3.5 and 4 km, took a ball out of the wall, and each volume agrees with an integral taken outside the kernel. Oblique splits and those through the axis, rods, bars, coaxial balls and cones, tori and the stacked union were refused on every one. Main (4abfca0055) refuses each of these too, and answers no point in a solid there.

**Not reached in those runs**, so that nothing is shown of them either way. The bodies exist, so what would keep one from being reached is a refusal ahead of it:

- *Behind a cut's crossings*, which a line past the reach refuses: topo's `sector_face::resolve`, `link`, `boolean::join`, `boolean::face_run`, `boolean::fan`, `boolean::vtxfac`, `boolean::insert`, `boolean::recl`, `boolean::trace::on_nappe`, `boolean::section_cert` with its cone pairs. A cut whose edges are all curved asks no line, as the ball's did not, and can come to these.
- *Of a cone pair*: geom-brep's `coaxial_cones::cone`, `pair_section::coaxial`; topo's `lean::of`, `ring_path::of`, `touch_at_rest`.
- *Of a spline beside a cone*: `spline_implicit::faces`, `patch_carrier`, `carrier_resolution`.
- *Of a moved or read face*: `boundary_move::face_excess`, `replace_face::transport_curve`, `readback::face_pose`, `injective`, `cell_region::cuts_in_one_piece`, `chart_region`, step-import's `recognize` and `one_record::round_gap`.

**What the log does not see**: a chart's own evaluation (a point, a normal or a foot at `(u, v)`), which reads the stored point with no accessor and is reached by everything above, and a call made through a function passed as a value.
