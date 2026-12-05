# source: /home/user/rm-data/re-mesh-suite; bodies (distinct by base digest and chart-lane outcome): 7194; body rows 21600; face rows 26220; fine-δ skips 0

## 1. triangles, chart lane over curved lane, per face (both lanes meshed the face)
| chart | δ | faces | median | p90 | max | min | total/total | =1 | >1 | <1 |
|---|---|---|---|---|---|---|---|---|---|---|
| Cone | base | 1735 | 11.538 | 51.286 | 6151.000 | 1.000 | 29.026 | 96 | 1639 | 0 |
| Cone | coarse | 1735 | 8.500 | 35.500 | 6151.000 | 1.000 | 20.633 | 123 | 1612 | 0 |
| Cone | fine | 1735 | 15.853 | 70.000 | 6151.000 | 1.000 | 40.960 | 76 | 1659 | 0 |
| Cylinder | base | 3472 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 3472 | 0 | 0 |
| Cylinder | coarse | 3472 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 3472 | 0 | 0 |
| Cylinder | fine | 3473 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 3473 | 0 | 0 |
| Sphere | base | 1527 | 1.000 | 1.000 | 1.333 | 1.000 | 1.000 | 1442 | 85 | 0 |
| Sphere | coarse | 1527 | 1.000 | 1.000 | 1.333 | 0.806 | 1.001 | 1404 | 122 | 1 |
| Sphere | fine | 1527 | 1.000 | 1.000 | 1.333 | 1.000 | 1.000 | 1477 | 50 | 0 |
| Spindle | base | 23 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 23 | 0 | 0 |
| Spindle | coarse | 23 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 23 | 0 | 0 |
| Spindle | fine | 23 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 23 | 0 | 0 |
| Torus | base | 1880 | 1.000 | 1.000 | 6.173 | 0.670 | 1.000 | 1871 | 2 | 7 |
| Torus | coarse | 1879 | 1.000 | 1.000 | 2.460 | 0.671 | 1.000 | 1859 | 2 | 18 |
| Torus | fine | 1880 | 1.000 | 1.000 | 7.583 | 0.670 | 1.000 | 1872 | 3 | 5 |

## 2. where the ratio is not 1 (base δ): what differs
| chart | faces ≠1 | nu differs | rows≠nv-1 | chart corr added>0 | curved corr added>0 | off-lattice bdry pts>0 | laid<cand | bverts differ |
|---|---|---|---|---|---|---|---|---|
| Cone | 1639 | 73 | 1639 | 0 | 0 | 1112 | 0 | 0 |
| Cylinder | 0 | | | | | | | |
| Sphere | 85 | 85 | 0 | 0 | 0 | 0 | 0 | 0 |
| Spindle | 0 | | | | | | | |
| Torus | 9 | 3 | 4 | 0 | 0 | 3 | 0 | 0 |

### 2b. the base-δ faces with the largest |log ratio| (up to 12)
- Cone revolves::apex_wedges_never_size_to_a_single_azimuth_column face 2: 2 → 12302; curved {'nu': 2.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 4.0, 'rows': 2050.0, 'hu': 0.7853981633974483, 'hv': 0.0007853981633974483, 'bpts': 5.0, 'off_rim': 0.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 6150.0, 'laid': 6150.0, 'corr_rounds': 0.0}; bverts 4/4
- Cone split_rulings::a_split_side_adds_one_triangle_per_point face 0: 8 → 16458; curved {'nu': 9.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 8.0, 'rows': 1175.0, 'hu': 0.7853981633974483, 'hv': 0.0013707797809184713, 'bpts': 11.0, 'off_rim': 0.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 8225.0, 'laid': 8225.0, 'corr_rounds': 0.0}; bverts 9/9
- Cone sizing_theorem_rows::cone_frusta_mesh_within_delta face 2: 2 → 1838; curved {'nu': 2.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 4.0, 'rows': 306.0, 'hu': 0.12659122022962072, 'hv': 0.12659122022962072, 'bpts': 5.0, 'off_rim': 0.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 918.0, 'laid': 918.0, 'corr_rounds': 0.0}; bverts 4/4
- Cone sizing_theorem_rows::cone_frusta_mesh_within_delta face 0: 71 → 61251; curved {'nu': 71.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 71.0, 'rows': 437.0, 'hu': 0.08950603768166296, 'hv': 0.08950603768166296, 'bpts': 74.0, 'off_rim': 0.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 30590.0, 'laid': 30590.0, 'corr_rounds': 0.0}; bverts 72/72
- Cone sizing_theorem_rows::cone_frusta_mesh_within_delta face 2: 28 → 23626; curved {'nu': 28.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 28.0, 'rows': 437.0, 'hu': 0.08950603768166296, 'hv': 0.08950603768166296, 'bpts': 31.0, 'off_rim': 0.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 11799.0, 'laid': 11799.0, 'corr_rounds': 0.0}; bverts 30/30
- Cone sizing_theorem_rows::cone_frusta_mesh_within_delta face 2: 6 → 4376; curved {'nu': 6.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 6.0, 'rows': 437.0, 'hu': 0.08950603768166296, 'hv': 0.08950603768166296, 'bpts': 9.0, 'off_rim': 0.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 2185.0, 'laid': 2185.0, 'corr_rounds': 0.0}; bverts 8/8
- Cone split_rulings::a_ruling_split_within_two_to_the_minus_27_of_its_slant_meshes face 0: 42 → 29890; curved {'nu': 42.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 42.0, 'rows': 364.0, 'hu': 0.15143950007854634, 'hv': 0.5288383874188429, 'bpts': 45.0, 'off_rim': 0.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 14924.0, 'laid': 14924.0, 'corr_rounds': 0.0}; bverts 43/43
- Cone revolves::apex_wedges_never_size_to_a_single_azimuth_column face 2: 2 → 1232; curved {'nu': 2.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 4.0, 'rows': 205.0, 'hu': 0.7853981633974483, 'hv': 0.007853981633974483, 'bpts': 5.0, 'off_rim': 0.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 615.0, 'laid': 615.0, 'corr_rounds': 0.0}; bverts 4/4
- Cone revolves::apex_wedges_never_size_to_a_single_azimuth_column face 2: 2 → 1232; curved {'nu': 2.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 4.0, 'rows': 205.0, 'hu': 0.7853981633974483, 'hv': 0.007853981633974483, 'bpts': 5.0, 'off_rim': 0.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 615.0, 'laid': 615.0, 'corr_rounds': 0.0}; bverts 4/4
- Cone sizing_theorem_rows::cone_frusta_mesh_within_delta face 0: 50 → 30038; curved {'nu': 50.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 50.0, 'rows': 306.0, 'hu': 0.12659122022962072, 'hv': 0.12659122022962072, 'bpts': 53.0, 'off_rim': 0.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 14994.0, 'laid': 14994.0, 'corr_rounds': 0.0}; bverts 51/51
- Cone sizing_theorem_rows::cone_frusta_mesh_within_delta face 2: 3 → 1751; curved {'nu': 3.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 3.0, 'rows': 437.0, 'hu': 0.08950603768166296, 'hv': 0.08950603768166296, 'bpts': 6.0, 'off_rim': 0.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 874.0, 'laid': 874.0, 'corr_rounds': 0.0}; bverts 5/5
- Cone sizing_theorem_rows::cone_frusta_mesh_within_delta face 2: 20 → 11648; curved {'nu': 20.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 20.0, 'rows': 306.0, 'hu': 0.12659122022962072, 'hv': 0.12659122022962072, 'bpts': 23.0, 'off_rim': 0.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 5814.0, 'laid': 5814.0, 'corr_rounds': 0.0}; bverts 22/22

## 3. refusals and folds
### chart lane refuses or panics where the curved lane meshed (faces kept on the curved lane to measure the rest)
| δ | chart | variant | faces | example test | payload (first 220 chars) |
|---|---|---|---|---|---|
| base | Cone | SphereTrimShape | 2 | split_rulings::a_cone_band_shorter_than_the_developments_resolution_meshes | `SphereTrimShape { face: FaceKey(5v1), edge: EdgeKey(8v1), cause: DevelopedMerge }` |
| base | Cylinder | DomainUnread | 1 | patch_memo::the_curved_lane_misses_when_its_chart_or_sense_changes_and_nothing_else_does | `DomainUnread { face: FaceKey(4v1), cause: Gap(LiftGap { half_edge: HalfEdgeKey(36v1) }) }` |
| base | Cylinder | TrimLoopOrientation | 1 | patch_memo::the_curved_lane_misses_when_its_chart_or_sense_changes_and_nothing_else_does | `TrimLoopOrientation { face: FaceKey(4v1) }` |
| base | Torus | FoldedTriangle | 1 | review_m2_pr6_errors::survives_certificate_exceeded_unreachable_over_body_sweep | `FoldedTriangle { face: FaceKey(4v1) }` |
| coarse | Cone | SphereTrimShape | 2 | split_rulings::a_cone_band_shorter_than_the_developments_resolution_meshes | `SphereTrimShape { face: FaceKey(5v1), edge: EdgeKey(8v1), cause: DevelopedMerge }` |
| coarse | Cylinder | DomainUnread | 1 | patch_memo::the_curved_lane_misses_when_its_chart_or_sense_changes_and_nothing_else_does | `DomainUnread { face: FaceKey(4v1), cause: Gap(LiftGap { half_edge: HalfEdgeKey(36v1) }) }` |
| coarse | Cylinder | TrimLoopOrientation | 1 | patch_memo::the_curved_lane_misses_when_its_chart_or_sense_changes_and_nothing_else_does | `TrimLoopOrientation { face: FaceKey(4v1) }` |
| coarse | Sphere | DomainUnread | 1 | loops_the_meridian_guard_admits::a_strutted_cap_outside_the_contract_and_the_valid_seamed_cap_answer_as_pinned | `DomainUnread { face: FaceKey(1v1), cause: OuterOpen { winding: Winding { deck: Deck { u: 1, v: 0, twin: false } } } }` |
| coarse | Torus | FoldedTriangle | 2 | review_m2_pr6_errors::survives_certificate_exceeded_unreachable_over_body_sweep | `FoldedTriangle { face: FaceKey(4v1) }` |
| fine | Cone | SphereTrimShape | 2 | split_rulings::a_cone_band_shorter_than_the_developments_resolution_meshes | `SphereTrimShape { face: FaceKey(5v1), edge: EdgeKey(8v1), cause: DevelopedMerge }` |
| fine | Cylinder | DomainUnread | 1 | patch_memo::the_curved_lane_misses_when_its_chart_or_sense_changes_and_nothing_else_does | `DomainUnread { face: FaceKey(4v1), cause: Gap(LiftGap { half_edge: HalfEdgeKey(36v1) }) }` |
| fine | Cylinder | TrimLoopOrientation | 1 | patch_memo::the_curved_lane_misses_when_its_chart_or_sense_changes_and_nothing_else_does | `TrimLoopOrientation { face: FaceKey(4v1) }` |
| fine | Torus | FoldedTriangle | 1 | review_m2_pr6_errors::survives_certificate_exceeded_unreachable_over_body_sweep | `FoldedTriangle { face: FaceKey(4v1) }` |

### the curved lane refuses the same face too (its body's refusal, then the chart lane's)
| δ | chart | curved lane | chart lane | faces | example test |
|---|---|---|---|---|---|
| base | Cone | MeridianFreeCurvedFace | DomainUnread | 2 | meridian_free_face::a_cone_apex_cap_and_a_one_rim_cylinder_face_refuse_by_kind |
| base | Cylinder | MeridianFreeCurvedFace | DomainUnread | 1 | meridian_free_face::a_cone_apex_cap_and_a_one_rim_cylinder_face_refuse_by_kind |
| base | Cylinder | SingleColumnCurvedFace | DomainUnread | 1 | loops_with_no_rim::a_rim_free_loop_on_a_chart_with_no_pole_refuses_single_column |
| base | Cylinder | UnsupportedCurvedDomain | DomainUnread | 7 | d9_mesh_goldens::every_corpus_body_meshes_to_its_committed_digest |
| base | Sphere | CertificateExceeded | CertificateExceeded | 2 | curved::tests::an_over_delta_grid_is_corrected_and_refuses_typed_without_the_correction |
| base | Sphere | MeridianFreeCurvedFace | DomainUnread | 10 | meridian_free_face::a_rim_only_sphere_cap_refuses_at_either_pole_and_any_latitude |
| base | Sphere | SingleColumnCurvedFace | SelfTouchingTrimLoop | 1 | the_one_face_ball::a_slit_between_the_tips_is_not_the_strip |
| base | Sphere | Triangulation | DomainUnread | 2 | loops_the_meridian_guard_admits::a_strutted_cap_outside_the_contract_and_the_valid_seamed_cap_answer_as_pinned |
| base | Torus | SingleColumnCurvedFace | DomainUnread | 1 | loops_with_no_rim::a_rim_free_loop_on_a_chart_with_no_pole_refuses_single_column |
| coarse | Cone | MeridianFreeCurvedFace | DomainUnread | 2 | meridian_free_face::a_cone_apex_cap_and_a_one_rim_cylinder_face_refuse_by_kind |
| coarse | Cylinder | MeridianFreeCurvedFace | DomainUnread | 1 | meridian_free_face::a_cone_apex_cap_and_a_one_rim_cylinder_face_refuse_by_kind |
| coarse | Cylinder | SingleColumnCurvedFace | DomainUnread | 1 | loops_with_no_rim::a_rim_free_loop_on_a_chart_with_no_pole_refuses_single_column |
| coarse | Cylinder | UnsupportedCurvedDomain | DomainUnread | 7 | d9_mesh_goldens::every_corpus_body_meshes_to_its_committed_digest |
| coarse | Sphere | CertificateExceeded | CertificateExceeded | 2 | curved::tests::an_over_delta_grid_is_corrected_and_refuses_typed_without_the_correction |
| coarse | Sphere | MeridianFreeCurvedFace | DomainUnread | 10 | meridian_free_face::a_rim_only_sphere_cap_refuses_at_either_pole_and_any_latitude |
| coarse | Sphere | SingleColumnCurvedFace | SelfTouchingTrimLoop | 1 | the_one_face_ball::a_slit_between_the_tips_is_not_the_strip |
| coarse | Sphere | Triangulation | DomainUnread | 1 | loops_the_meridian_guard_admits::a_strutted_cap_outside_the_contract_and_the_valid_seamed_cap_answer_as_pinned |
| coarse | Torus | SingleColumnCurvedFace | DomainUnread | 1 | loops_with_no_rim::a_rim_free_loop_on_a_chart_with_no_pole_refuses_single_column |
| fine | Cone | MeridianFreeCurvedFace | DomainUnread | 2 | meridian_free_face::a_cone_apex_cap_and_a_one_rim_cylinder_face_refuse_by_kind |
| fine | Cylinder | MeridianFreeCurvedFace | DomainUnread | 1 | meridian_free_face::a_cone_apex_cap_and_a_one_rim_cylinder_face_refuse_by_kind |
| fine | Cylinder | SingleColumnCurvedFace | DomainUnread | 1 | loops_with_no_rim::a_rim_free_loop_on_a_chart_with_no_pole_refuses_single_column |
| fine | Cylinder | UnsupportedCurvedDomain | DomainUnread | 7 | d9_mesh_goldens::every_corpus_body_meshes_to_its_committed_digest |
| fine | Sphere | CertificateExceeded | CertificateExceeded | 2 | curved::tests::an_over_delta_grid_is_corrected_and_refuses_typed_without_the_correction |
| fine | Sphere | MeridianFreeCurvedFace | DomainUnread | 10 | meridian_free_face::a_rim_only_sphere_cap_refuses_at_either_pole_and_any_latitude |
| fine | Sphere | SingleColumnCurvedFace | SelfTouchingTrimLoop | 1 | the_one_face_ball::a_slit_between_the_tips_is_not_the_strip |
| fine | Sphere | Triangulation | DomainUnread | 2 | loops_the_meridian_guard_admits::a_strutted_cap_outside_the_contract_and_the_valid_seamed_cap_answer_as_pinned |
| fine | Torus | SingleColumnCurvedFace | DomainUnread | 1 | loops_with_no_rim::a_rim_free_loop_on_a_chart_with_no_pole_refuses_single_column |

### bodies whose chart-lane run still refused after keeping every named face

### the other way: curved lane refuses, chart lane meshes

### both refuse
- ('base', 'CertificateExceeded', 'CertificateExceeded'): 2
- ('base', 'DomainUnread', 'DomainUnread'): 2
- ('base', 'DomainUnread', 'UnsupportedCurve'): 14
- ('base', 'EmptyLoop', 'EmptyLoop'): 8
- ('base', 'MeridianFreeCurvedFace', 'MeridianFreeCurvedFace'): 13
- ('base', 'ResolutionOverflow', 'ResolutionOverflow'): 4
- ('base', 'SingleColumnCurvedFace', 'MissingEntity'): 1
- ('base', 'SingleColumnCurvedFace', 'SingleColumnCurvedFace'): 3
- ('base', 'Triangulation', 'Triangulation'): 2
- ('base', 'UnresolvedWinding', 'UnresolvedWinding'): 1
- ('base', 'UnsupportedCurve', 'UnsupportedCurve'): 5
- ('base', 'UnsupportedCurvedDomain', 'UnsupportedCurvedDomain'): 7
- ('base', 'UnsupportedCurvedShape', 'UnsupportedCurvedShape'): 12
- ('coarse', 'CertificateExceeded', 'CertificateExceeded'): 2
- ('coarse', 'DomainUnread', 'DomainUnread'): 2
- ('coarse', 'DomainUnread', 'UnsupportedCurve'): 14
- ('coarse', 'EmptyLoop', 'EmptyLoop'): 8
- ('coarse', 'MeridianFreeCurvedFace', 'MeridianFreeCurvedFace'): 13
- ('coarse', 'ResolutionOverflow', 'ResolutionOverflow'): 4
- ('coarse', 'SingleColumnCurvedFace', 'MissingEntity'): 1
- ('coarse', 'SingleColumnCurvedFace', 'SingleColumnCurvedFace'): 3
- ('coarse', 'Triangulation', 'Triangulation'): 1
- ('coarse', 'UnresolvedWinding', 'UnresolvedWinding'): 1
- ('coarse', 'UnsupportedCurve', 'UnsupportedCurve'): 5
- ('coarse', 'UnsupportedCurvedDomain', 'UnsupportedCurvedDomain'): 7
- ('coarse', 'UnsupportedCurvedShape', 'UnsupportedCurvedShape'): 12
- ('coarse', 'panic', 'panic'): 1
- ('fine', 'CertificateExceeded', 'CertificateExceeded'): 2
- ('fine', 'DomainUnread', 'DomainUnread'): 2
- ('fine', 'DomainUnread', 'UnsupportedCurve'): 14
- ('fine', 'EmptyLoop', 'EmptyLoop'): 8
- ('fine', 'InvalidChordalTolerance', 'InvalidChordalTolerance'): 4
- ('fine', 'MeridianFreeCurvedFace', 'MeridianFreeCurvedFace'): 13
- ('fine', 'SingleColumnCurvedFace', 'MissingEntity'): 1
- ('fine', 'SingleColumnCurvedFace', 'SingleColumnCurvedFace'): 3
- ('fine', 'Triangulation', 'Triangulation'): 2
- ('fine', 'UnsupportedCurve', 'UnsupportedCurve'): 5
- ('fine', 'UnsupportedCurvedDomain', 'UnsupportedCurvedDomain'): 7
- ('fine', 'UnsupportedCurvedShape', 'UnsupportedCurvedShape'): 12

## 4. is each mesh right
- base: bodies 7200, both meshed 7126; closed curved/chart 7126/7126; wound 7126/7126; |ΔV|/|V| max 2.536e+00
- coarse: bodies 7200, both meshed 7126; closed curved/chart 7126/7126; wound 7126/7126; |ΔV|/|V| max 3.696e-01
- fine: bodies 7200, both meshed 7127; closed curved/chart 7127/7127; wound 7127/7127; |ΔV|/|V| max 1.303e+00

| chart | δ | faces | curved dev/δ max | chart dev/δ max | curved >δ | chart >δ | chart coarser & ≤δ |
|---|---|---|---|---|---|---|---|
| Cone | base | 1735 | 0.9981 | 0.9981 | 0 | 0 | 0 |
| Cone | coarse | 1735 | 0.9958 | 0.9958 | 0 | 0 | 0 |
| Cone | fine | 1735 | 0.9963 | 0.9963 | 0 | 0 | 0 |
| Cylinder | base | 3472 | 1.0000 | 1.0000 | 0 | 0 | 0 |
| Cylinder | coarse | 3472 | 1.0000 | 1.0000 | 0 | 0 | 0 |
| Cylinder | fine | 3473 | 1.0000 | 1.0000 | 0 | 0 | 0 |
| Sphere | base | 1527 | 0.9967 | 0.9967 | 0 | 0 | 0 |
| Sphere | coarse | 1527 | 0.9967 | 0.9967 | 0 | 0 | 1 |
| Sphere | fine | 1527 | 0.9979 | 0.9979 | 0 | 0 | 0 |
| Spindle | base | 23 | 0.5168 | 0.5168 | 0 | 0 | 0 |
| Spindle | coarse | 23 | 0.5216 | 0.5216 | 0 | 0 | 0 |
| Spindle | fine | 23 | 0.5411 | 0.5411 | 0 | 0 | 0 |
| Torus | base | 1880 | 0.8611 | 0.8611 | 0 | 0 | 7 |
| Torus | coarse | 1879 | 0.8544 | 0.8544 | 0 | 0 | 18 |
| Torus | fine | 1880 | 0.8554 | 0.8554 | 0 | 0 | 5 |

## 5. wall time per face (median of reps, µs)
| chart | δ | faces | curved median | chart median | chart/curved median of ratios | p90 ratio | sum curved ms | sum chart ms |
|---|---|---|---|---|---|---|---|---|
| Cone | base | 1735 | 51 | 351 | 5.96 | 27.86 | 281.5 | 3927.2 |
| Cone | coarse | 1735 | 44 | 194 | 4.26 | 17.34 | 190.3 | 1980.7 |
| Cone | fine | 1735 | 62 | 626 | 7.85 | 42.59 | 439.5 | 7698.6 |
| Cylinder | base | 3499 | 225 | 205 | 0.82 | 1.28 | 4618.2 | 2032.6 |
| Cylinder | coarse | 3499 | 158 | 160 | 0.89 | 1.28 | 2501.0 | 1435.3 |
| Cylinder | fine | 3499 | 324 | 287 | 0.75 | 1.26 | 7468.2 | 2869.0 |
| Sphere | base | 1528 | 517 | 704 | 1.25 | 1.53 | 3652.8 | 4576.0 |
| Sphere | coarse | 1528 | 307 | 320 | 1.11 | 1.49 | 1903.7 | 2285.6 |
| Sphere | fine | 1528 | 1103 | 1297 | 1.14 | 1.56 | 7579.0 | 9335.9 |
| Spindle | base | 23 | 570 | 791 | 1.58 | 1.73 | 17.1 | 26.6 |
| Spindle | coarse | 23 | 275 | 414 | 1.49 | 1.60 | 9.5 | 14.1 |
| Spindle | fine | 23 | 1108 | 1407 | 1.53 | 1.77 | 34.8 | 52.8 |
| Torus | base | 1885 | 1308 | 1556 | 1.18 | 1.54 | 25852.1 | 31419.5 |
| Torus | coarse | 1884 | 739 | 823 | 1.14 | 1.50 | 12919.4 | 14896.1 |
| Torus | fine | 1885 | 2576 | 2965 | 1.19 | 1.57 | 52944.6 | 66205.3 |

## pole cells: sphere faces with a boundary within 1e-2 rad (chart latitude) of a pole
- ('base', 'at pole'): 1328
- ('coarse', 'at pole'): 1328
- ('fine', 'at pole'): 1328
