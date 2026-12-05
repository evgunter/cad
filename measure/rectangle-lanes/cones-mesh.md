# source: /home/user/rm-data/m2; cone face cells 4773 (a: 747, walked: 1860, b: 1941)
groups: α<5° first; then apex ratio (least/greatest distance from the apex over the face's mesh points) 0 = through the apex, <0.1 = near apex

## (a) cone faces the chart lane takes on main: rows on (main) → rows off
| group | δ | faces | meshed both | ratio median | p90 | max | min | total/total | refused | corr faces / max rounds / pts | fold faces / pts | dev/δ max base→alt | >δ(1+1e-9) alt | time ratio median | faces with reach-graded rows |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| near apex (0<ratio<0.1) | base | 32 | 25 | 0.181 | 0.521 | 0.572 | 0.015 | 0.061 | {'CertificateExceeded': 7} | 0 / 0 / 0 | 0 / 0 | 0.9854→0.8517 | 0 | 0.24 | 24 |
| near apex (0<ratio<0.1) | coarse | 32 | 26 | 0.212 | 0.544 | 0.642 | 0.021 | 0.076 | {'CertificateExceeded': 6} | 0 / 0 / 0 | 0 / 0 | 0.9860→0.7017 | 0 | 0.32 | 25 |
| near apex (0<ratio<0.1) | fine | 32 | 22 | 0.142 | 0.402 | 0.434 | 0.011 | 0.043 | {'CertificateExceeded': 10} | 0 / 0 / 0 | 0 / 0 | 0.9919→0.7048 | 0 | 0.20 | 21 |
| near-cylinder (α<5°) | base | 30 | 21 | 0.533 | 0.562 | 0.600 | 0.007 | 0.037 | {'CertificateExceeded': 3, 'FoldedTriangle': 3} | 1 / 6 / 87 | 1 / 7 | 0.9955→0.9970 | 0 | 0.57 | 7 |
| near-cylinder (α<5°) | coarse | 30 | 22 | 0.286 | 0.560 | 0.615 | 0.007 | 0.054 | {'CertificateExceeded': 2, 'FoldedTriangle': 4} | 2 / 5 / 173 | 2 / 15 | 0.9779→0.9842 | 0 | 0.66 | 7 |
| near-cylinder (α<5°) | fine | 30 | 20 | 0.377 | 0.397 | 0.548 | 0.007 | 0.026 | {'CertificateExceeded': 4, 'FoldedTriangle': 3} | 2 / 2 / 44 | 1 / 7 | 0.9892→0.9905 | 0 | 0.45 | 6 |
| rest | base | 95 | 52 | 1.000 | 1.672 | 2.204 | 0.308 | 1.127 | {'CertificateExceeded': 43} | 30 / 6 / 1603 | 0 / 0 | 0.9808→0.9948 | 0 | 2.09 | 0 |
| rest | coarse | 95 | 62 | 0.935 | 1.412 | 1.583 | 0.398 | 0.894 | {'CertificateExceeded': 33} | 31 / 4 / 791 | 0 / 0 | 0.9410→0.9687 | 0 | 1.45 | 0 |
| rest | fine | 95 | 43 | 1.000 | 1.718 | 1.909 | 0.209 | 0.954 | {'CertificateExceeded': 52} | 26 / 6 / 1320 | 0 / 0 | 0.9410→0.9720 | 0 | 2.15 | 0 |
| through the apex | base | 92 | 50 | 0.103 | 0.619 | 1.000 | 0.016 | 0.044 | {'CertificateExceeded': 42} | 9 / 6 / 684 | 3 / 3 | 0.9507→0.9996 | 0 | 0.22 | 0 |
| through the apex | coarse | 92 | 56 | 0.240 | 0.916 | 1.108 | 0.023 | 0.081 | {'CertificateExceeded': 36} | 18 / 6 / 738 | 12 / 108 | 0.9326→0.9924 | 0 | 0.33 | 0 |
| through the apex | fine | 92 | 38 | 0.055 | 0.240 | 1.000 | 0.011 | 0.017 | {'CertificateExceeded': 54} | 0 / 0 / 0 | 0 / 0 | 0.9716→0.5267 | 0 | 0.11 | 0 |

(walked-lane cone faces, which lay no lattice: 1860 cells; rows off moves none of them: 0 differ)

## (b) cone rectangles: curved lane → chart lane, rows on
| group | δ | faces | meshed both | ratio median | p90 | max | min | total/total | refused | corr faces / max rounds / pts | fold faces / pts | dev/δ max base→alt | >δ(1+1e-9) alt | time ratio median | faces with reach-graded rows |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| near apex (0<ratio<0.1) | base | 76 | 76 | 4.733 | 21.000 | 28.607 | 1.000 | 13.253 | 0 | 0 / 0 / 0 | 0 / 0 | 0.7618→0.9641 | 0 | 3.64 | 0 |
| near apex (0<ratio<0.1) | coarse | 76 | 76 | 3.706 | 14.537 | 20.357 | 1.000 | 9.358 | 0 | 0 / 0 / 0 | 0 / 0 | 0.7566→0.9382 | 0 | 2.78 | 0 |
| near apex (0<ratio<0.1) | fine | 76 | 76 | 8.429 | 32.500 | 39.882 | 1.000 | 18.730 | 0 | 0 / 0 / 0 | 0 / 0 | 0.7567→0.9649 | 0 | 4.85 | 0 |
| near-cylinder (α<5°) | base | 96 | 94 | 31.625 | 600.760 | 6151.000 | 1.000 | 110.467 | {'SphereTrimShape': 2} | 0 / 0 / 0 | 0 / 0 | 0.9981→0.9981 | 0 | 16.12 | 0 |
| near-cylinder (α<5°) | coarse | 96 | 94 | 23.750 | 490.133 | 6151.000 | 1.000 | 82.196 | {'SphereTrimShape': 2} | 0 / 0 / 0 | 0 / 0 | 0.9958→0.9958 | 0 | 13.06 | 0 |
| near-cylinder (α<5°) | fine | 96 | 94 | 37.923 | 729.333 | 6151.000 | 1.000 | 151.828 | {'SphereTrimShape': 2} | 0 / 0 / 0 | 0 / 0 | 0.9963→0.9963 | 0 | 21.93 | 0 |
| rest | base | 338 | 338 | 9.633 | 33.903 | 40.703 | 1.000 | 24.503 | 0 | 0 / 0 / 0 | 0 / 0 | 0.9937→0.9937 | 0 | 5.41 | 0 |
| rest | coarse | 338 | 338 | 6.723 | 24.118 | 29.007 | 1.000 | 17.331 | 0 | 0 / 0 / 0 | 0 / 0 | 0.9737→0.9889 | 0 | 4.26 | 0 |
| rest | fine | 338 | 338 | 13.519 | 47.503 | 57.200 | 1.000 | 34.529 | 0 | 0 / 0 / 0 | 0 / 0 | 0.9918→0.9944 | 0 | 6.68 | 0 |
| through the apex | base | 133 | 133 | 6.250 | 29.800 | 71.390 | 1.000 | 19.024 | 0 | 0 / 0 / 0 | 0 / 0 | 0.9101→0.9476 | 0 | 4.15 | 0 |
| through the apex | coarse | 133 | 133 | 5.500 | 21.944 | 55.000 | 1.000 | 13.169 | 0 | 0 / 0 / 0 | 0 / 0 | 0.9361→0.9397 | 0 | 3.58 | 0 |
| through the apex | fine | 133 | 133 | 8.200 | 40.000 | 101.517 | 1.000 | 27.144 | 0 | 0 / 0 / 0 | 0 / 0 | 0.9097→0.9626 | 0 | 5.86 | 0 |
| unread | base | 4 | 0 | nan | nan | nan | nan | nan | 0 | 0 / 0 / 0 | 0 / 0 | nan→nan | 0 | nan | 0 |
| unread | coarse | 4 | 0 | nan | nan | nan | nan | nan | 0 | 0 / 0 / 0 | 0 / 0 | nan→nan | 0 | nan | 0 |
| unread | fine | 4 | 0 | nan | nan | nan | nan | nan | 0 | 0 / 0 / 0 | 0 / 0 | nan→nan | 0 | nan | 0 |

## (b) cone rectangles: curved lane → chart lane, rows off
| group | δ | faces | meshed both | ratio median | p90 | max | min | total/total | refused | corr faces / max rounds / pts | fold faces / pts | dev/δ max base→alt | >δ(1+1e-9) alt | time ratio median | faces with reach-graded rows |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| near apex (0<ratio<0.1) | base | 76 | 76 | 1.000 | 1.904 | 1.922 | 1.000 | 1.582 | 0 | 0 / 0 / 0 | 0 / 0 | 0.7618→0.7618 | 0 | 1.38 | 32 |
| near apex (0<ratio<0.1) | coarse | 76 | 76 | 1.000 | 1.894 | 1.922 | 1.000 | 1.570 | 0 | 0 / 0 / 0 | 0 / 0 | 0.7566→0.7566 | 0 | 1.38 | 32 |
| near apex (0<ratio<0.1) | fine | 76 | 76 | 1.000 | 1.913 | 1.926 | 1.000 | 1.592 | 0 | 0 / 0 / 0 | 0 / 0 | 0.7567→0.7567 | 0 | 1.44 | 32 |
| near-cylinder (α<5°) | base | 96 | 94 | 1.000 | 1.875 | 1.958 | 1.000 | 1.104 | {'SphereTrimShape': 2} | 0 / 0 / 0 | 0 / 0 | 0.9981→0.9981 | 0 | 1.25 | 12 |
| near-cylinder (α<5°) | coarse | 96 | 94 | 1.000 | 1.875 | 1.941 | 1.000 | 1.113 | {'SphereTrimShape': 2} | 0 / 0 / 0 | 0 / 0 | 0.9958→0.9958 | 0 | 1.32 | 12 |
| near-cylinder (α<5°) | fine | 96 | 94 | 1.000 | 1.875 | 1.970 | 1.000 | 1.100 | {'SphereTrimShape': 2} | 0 / 0 / 0 | 0 / 0 | 0.9963→0.9963 | 0 | 1.41 | 12 |
| rest | base | 338 | 338 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 0 | 0 / 0 / 0 | 0 / 0 | 0.9937→0.9937 | 0 | 1.16 | 0 |
| rest | coarse | 338 | 338 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 0 | 0 / 0 / 0 | 0 / 0 | 0.9737→0.9737 | 0 | 1.20 | 0 |
| rest | fine | 338 | 338 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 0 | 0 / 0 / 0 | 0 / 0 | 0.9918→0.9918 | 0 | 1.15 | 0 |
| through the apex | base | 133 | 133 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 0 | 0 / 0 / 0 | 0 / 0 | 0.9101→0.9101 | 0 | 1.34 | 0 |
| through the apex | coarse | 133 | 133 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 0 | 0 / 0 / 0 | 0 / 0 | 0.9361→0.9361 | 0 | 1.32 | 0 |
| through the apex | fine | 133 | 133 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 0 | 0 / 0 / 0 | 0 / 0 | 0.9097→0.9097 | 0 | 1.40 | 0 |
| unread | base | 4 | 0 | nan | nan | nan | nan | nan | 0 | 0 / 0 / 0 | 0 / 0 | nan→nan | 0 | nan | 0 |
| unread | coarse | 4 | 0 | nan | nan | nan | nan | nan | 0 | 0 / 0 / 0 | 0 / 0 | nan→nan | 0 | nan | 0 |
| unread | fine | 4 | 0 | nan | nan | nan | nan | nan | 0 | 0 / 0 / 0 | 0 / 0 | nan→nan | 0 | nan | 0 |

## refusals with rows off, payloads (first per variant and population)
- (b) SphereTrimShape: split_rulings::a_cone_band_shorter_than_the_developments_resolution_meshes face 2 δ 10 near-cylinder (α<5°): `SphereTrimShape { face: FaceKey(5v1), edge: EdgeKey(8v1), cause: DevelopedMerge }`
- (a) CertificateExceeded: split_rulings::a_run_anchored_by_the_apex_on_a_needle_refuses_unresolved face 0 δ 0.1 near-cylinder (α<5°): `CertificateExceeded { face: FaceKey(2v1), bound: 0.14489725928485264, requested: 0.1 }`
- (a) SphereTrimShape: split_rulings::a_split_beside_the_apex_of_a_needle_cone_refuses_undecided face 0 δ 0.1 near-cylinder (α<5°): `SphereTrimShape { face: FaceKey(2v1), edge: EdgeKey(1v1), cause: SingularUndecided }`
- (a) DomainUnread: d9_mesh_goldens::every_corpus_body_meshes_to_its_committed_digest face 0 δ 0.05 unread: `DomainUnread { face: FaceKey(1v1), cause: Gap(LiftGap { half_edge: HalfEdgeKey(7v1) }) }`
- (a) UnsupportedCurvedShape: d9_mesh_goldens::every_corpus_body_meshes_to_its_committed_digest face 0 δ 0.05 unread: `UnsupportedCurvedShape { face: FaceKey(1v1), source: NotIsoRectangle { what: "props_rim_side" } }`
- (b) DomainUnread: meridian_free_face::a_cone_apex_cap_and_a_one_rim_cylinder_face_refuse_by_kind face 0 δ 0.05 unread: `DomainUnread { face: FaceKey(1v1), cause: OuterOpen { winding: Winding { deck: Deck { u: 1, v: 0, twin: false } } } }`
- (a) FoldedTriangle: reach_probes::a_cone_face_through_its_apex_meshes_at_every_scale_and_pose face 0 δ 0.001 near-cylinder (α<5°): `FoldedTriangle { face: FaceKey(3v1) }`

## CertificateExceeded with rows off (population a, base face meshed on main): bound/requested
- near apex (0<ratio<0.1): 23 cells, bound/δ median 8.077, max 49.052, min 1.437
- near-cylinder (α<5°): 9 cells, bound/δ median 7.352, max 23.279, min 1.449
- rest: 128 cells, bound/δ median 6.704, max 24.654, min 1.344
- through the apex: 132 cells, bound/δ median 7.033, max 94.061, min 1.321
- by test module: {'split_rulings': 3, 'winding_rows': 6, 'reach_probes': 293}
