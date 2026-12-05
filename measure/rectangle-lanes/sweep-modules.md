# source: /home/user/rm-data/re-sweep-modules; bodies (distinct by base digest and chart-lane outcome): 1451; body rows 4353; face rows 10398; fine-δ skips 0

## 1. triangles, chart lane over curved lane, per face (both lanes meshed the face)
| chart | δ | faces | median | p90 | max | min | total/total | =1 | >1 | <1 |
|---|---|---|---|---|---|---|---|---|---|---|
| Cone | base | 195 | 2.840 | 4.789 | 17.500 | 1.000 | 2.725 | 38 | 157 | 0 |
| Cone | coarse | 195 | 1.923 | 3.800 | 16.120 | 1.000 | 2.240 | 40 | 155 | 0 |
| Cone | fine | 195 | 3.864 | 6.306 | 25.000 | 1.000 | 3.565 | 32 | 163 | 0 |
| Cylinder | base | 2502 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 2502 | 0 | 0 |
| Cylinder | coarse | 2394 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 2394 | 0 | 0 |
| Cylinder | fine | 2394 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 2394 | 0 | 0 |
| Sphere | base | 504 | 1.000 | 1.000 | 1.286 | 1.000 | 1.000 | 495 | 9 | 0 |
| Sphere | coarse | 504 | 1.000 | 1.000 | 1.250 | 1.000 | 1.000 | 501 | 3 | 0 |
| Sphere | fine | 504 | 1.000 | 1.000 | 1.308 | 1.000 | 1.000 | 496 | 8 | 0 |
| Spindle | base | 59 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 59 | 0 | 0 |
| Spindle | coarse | 59 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 59 | 0 | 0 |
| Spindle | fine | 59 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 59 | 0 | 0 |
| Torus | base | 199 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 199 | 0 | 0 |
| Torus | coarse | 199 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 199 | 0 | 0 |
| Torus | fine | 199 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 199 | 0 | 0 |

## 2. where the ratio is not 1 (base δ): what differs
| chart | faces ≠1 | nu differs | rows≠nv-1 | chart corr added>0 | curved corr added>0 | off-lattice bdry pts>0 | laid<cand | bverts differ |
|---|---|---|---|---|---|---|---|---|
| Cone | 157 | 4 | 157 | 0 | 0 | 153 | 0 | 0 |
| Cylinder | 0 | | | | | | | |
| Sphere | 9 | 9 | 0 | 0 | 0 | 0 | 0 | 0 |
| Spindle | 0 | | | | | | | |
| Torus | 0 | | | | | | | |

### 2b. the base-δ faces with the largest |log ratio| (up to 12)
- Cone bool2_r1_probes::probe_e2e_revolve_union_tessellate face 2: 8 → 140; curved {'nu': 7.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 7.0, 'rows': 11.0, 'hu': 0.23798179584980333, 'hv': 0.23798179584980333, 'bpts': 11.0, 'off_rim': 7.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 66.0, 'laid': 66.0, 'corr_rounds': 0.0}; bverts 10/10
- Cone verbs_shell_r2_probes::r2_stepped_meridian_vase_mints_one_annular_rim face 5: 181 → 2317; curved {'nu': 90.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 90.0, 'rows': 12.0, 'hu': 0.07058331549429356, 'hv': 0.023223622221142985, 'bpts': 183.0, 'off_rim': 90.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 1068.0, 'laid': 1068.0, 'corr_rounds': 0.0}; bverts 181/181
- Cone verbs_shell_r2_probes::r2_stepped_meridian_vase_mints_one_annular_rim face 1: 191 → 2259; curved {'nu': 95.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 95.0, 'rows': 11.0, 'hu': 0.06655989804870524, 'hv': 0.024627162278020937, 'bpts': 193.0, 'off_rim': 95.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 1034.0, 'laid': 1034.0, 'corr_rounds': 0.0}; bverts 191/191
- Cone a_conical_ended_football_revolves::a_conical_ended_football_revolves face 0: 35 → 413; curved {'nu': 8.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 8.0, 'rows': 27.0, 'hu': 0.7853981633974483, 'hv': 0.021171032276007702, 'bpts': 38.0, 'off_rim': 34.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 189.0, 'laid': 189.0, 'corr_rounds': 0.0}; bverts 36/36
- Cone a_conical_ended_football_revolves::a_conical_ended_football_revolves face 2: 35 → 413; curved {'nu': 8.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 8.0, 'rows': 27.0, 'hu': 0.7853981633974483, 'hv': 0.021171032276007702, 'bpts': 38.0, 'off_rim': 34.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 189.0, 'laid': 189.0, 'corr_rounds': 0.0}; bverts 36/36
- Cone verbs_shell_r2_probes::r2_stepped_meridian_vase_mints_one_annular_rim face 6: 190 → 1598; curved {'nu': 89.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 89.0, 'rows': 8.0, 'hu': 0.07096507846074003, 'hv': 0.028386031384296014, 'bpts': 192.0, 'off_rim': 188.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 704.0, 'laid': 704.0, 'corr_rounds': 0.0}; bverts 190/190
- Cone verbs_shell_r2_probes::r2_stepped_meridian_vase_mints_one_annular_rim face 2: 200 → 1488; curved {'nu': 93.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 93.0, 'rows': 7.0, 'hu': 0.0676622247374147, 'hv': 0.02977137888446247, 'bpts': 202.0, 'off_rim': 196.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 644.0, 'laid': 644.0, 'corr_rounds': 0.0}; bverts 200/200
- Cone a_conical_ended_football_revolves::a_football_revolved_part_way_measures_exact face 2: 6 → 42; curved {'nu': 2.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 4.0, 'rows': 6.0, 'hu': 0.6657742438675929, 'hv': 0.1309622606792914, 'bpts': 9.0, 'off_rim': 4.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 18.0, 'laid': 18.0, 'corr_rounds': 0.0}; bverts 8/8
- Cone a_conical_ended_football_revolves::a_football_revolved_part_way_measures_exact face 4: 6 → 42; curved {'nu': 2.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 4.0, 'rows': 6.0, 'hu': 0.6657742438675929, 'hv': 0.1309622606792914, 'bpts': 9.0, 'off_rim': 4.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 18.0, 'laid': 18.0, 'corr_rounds': 0.0}; bverts 8/8
- Cone verbs_shell_r2_probes::r2_stepped_meridian_vase_mints_one_annular_rim face 1: 86 → 506; curved {'nu': 43.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 43.0, 'rows': 5.0, 'hu': 0.14885994671630612, 'hv': 0.055078180285033265, 'bpts': 88.0, 'off_rim': 0.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 210.0, 'laid': 210.0, 'corr_rounds': 0.0}; bverts 86/86
- Cone verbs_shell_r2_probes::r2_stepped_meridian_vase_mints_one_annular_rim face 5: 81 → 471; curved {'nu': 40.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 40.0, 'rows': 5.0, 'hu': 0.1578618767034679, 'hv': 0.051940385089708434, 'bpts': 83.0, 'off_rim': 40.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 195.0, 'laid': 195.0, 'corr_rounds': 0.0}; bverts 81/81
- Cone a_conical_ended_football_revolves::the_wide_apple_meshes_and_measures face 0: 56 → 294; curved {'nu': 8.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 8.0, 'rows': 17.0, 'hu': 0.7853981633974483, 'hv': 0.04917086083104407, 'bpts': 59.0, 'off_rim': 48.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 119.0, 'laid': 119.0, 'corr_rounds': 0.0}; bverts 57/57

## 3. refusals and folds
### chart lane refuses or panics where the curved lane meshed (faces kept on the curved lane to measure the rest)
| δ | chart | variant | faces | example test | payload (first 220 chars) |
|---|---|---|---|---|---|
| base | Spindle | panic | 6 | the_football_revolves::a_thin_lemon_drawn_as_two_arcs_meshes_closed_and_wound | `chord segment Some((0, 2)) is an edge of 0 face triangles, not two per chord carrying it. The census counts and cannot say why. Known causes: the faces meeting on that edge emitted the segment under different ids, or a f` |
| coarse | Spindle | panic | 6 | the_football_revolves::a_thin_lemon_drawn_as_two_arcs_meshes_closed_and_wound | `chord segment Some((0, 2)) is an edge of 0 face triangles, not two per chord carrying it. The census counts and cannot say why. Known causes: the faces meeting on that edge emitted the segment under different ids, or a f` |
| fine | Spindle | panic | 6 | the_football_revolves::a_thin_lemon_drawn_as_two_arcs_meshes_closed_and_wound | `chord segment Some((0, 2)) is an edge of 0 face triangles, not two per chord carrying it. The census counts and cannot say why. Known causes: the faces meeting on that edge emitted the segment under different ids, or a f` |

### the curved lane refuses the same face too (its body's refusal, then the chart lane's)
| δ | chart | curved lane | chart lane | faces | example test |
|---|---|---|---|---|---|

### bodies whose chart-lane run still refused after keeping every named face

### the other way: curved lane refuses, chart lane meshes

### both refuse
- ('base', 'UnsupportedCurvedShape', 'UnsupportedCurvedShape'): 1
- ('coarse', 'Triangulation', 'Triangulation'): 18
- ('coarse', 'UnsupportedCurvedShape', 'UnsupportedCurvedShape'): 1
- ('fine', 'Triangulation', 'Triangulation'): 18
- ('fine', 'UnsupportedCurvedShape', 'UnsupportedCurvedShape'): 1

## 4. is each mesh right
- base: bodies 1451, both meshed 1450; closed curved/chart 1438/1438; wound 1450/1450; |ΔV|/|V| max 6.569e-03
- coarse: bodies 1451, both meshed 1432; closed curved/chart 1420/1420; wound 1432/1432; |ΔV|/|V| max 9.666e-03
- fine: bodies 1451, both meshed 1432; closed curved/chart 1420/1420; wound 1432/1432; |ΔV|/|V| max 5.124e-03

| chart | δ | faces | curved dev/δ max | chart dev/δ max | curved >δ | chart >δ | chart coarser & ≤δ |
|---|---|---|---|---|---|---|---|
| Cone | base | 195 | 0.9669 | 0.9804 | 0 | 0 | 0 |
| Cone | coarse | 195 | 0.9685 | 0.9882 | 0 | 0 | 0 |
| Cone | fine | 195 | 0.9759 | 0.9931 | 0 | 0 | 0 |
| Cylinder | base | 2502 | 0.9992 | 0.9992 | 0 | 0 | 0 |
| Cylinder | coarse | 2394 | 0.9999 | 0.9999 | 0 | 0 | 0 |
| Cylinder | fine | 2394 | 1.0000 | 1.0000 | 0 | 0 | 0 |
| Sphere | base | 504 | 0.9992 | 0.9992 | 0 | 0 | 0 |
| Sphere | coarse | 504 | 0.9886 | 0.9886 | 0 | 0 | 0 |
| Sphere | fine | 504 | 0.9980 | 0.9980 | 0 | 0 | 0 |
| Spindle | base | 59 | 0.5713 | 0.5713 | 0 | 0 | 0 |
| Spindle | coarse | 59 | 0.5753 | 0.5753 | 0 | 0 | 0 |
| Spindle | fine | 59 | 0.5784 | 0.5784 | 0 | 0 | 0 |
| Torus | base | 199 | 0.7004 | 0.7004 | 0 | 0 | 0 |
| Torus | coarse | 199 | 0.6998 | 0.6998 | 0 | 0 | 0 |
| Torus | fine | 199 | 0.7197 | 0.7197 | 0 | 0 | 0 |

## 5. wall time per face (median of reps, µs)
| chart | δ | faces | curved median | chart median | chart/curved median of ratios | p90 ratio | sum curved ms | sum chart ms |
|---|---|---|---|---|---|---|---|---|
| Cone | base | 195 | 185 | 428 | 2.45 | 3.69 | 46.0 | 93.6 |
| Cone | coarse | 195 | 127 | 266 | 2.16 | 3.66 | 28.2 | 61.3 |
| Cone | fine | 195 | 263 | 691 | 2.92 | 4.70 | 62.0 | 166.2 |
| Cylinder | base | 2502 | 73 | 84 | 1.13 | 1.39 | 277.3 | 282.4 |
| Cylinder | coarse | 2502 | 54 | 63 | 1.18 | 1.41 | 194.5 | 208.0 |
| Cylinder | fine | 2502 | 97 | 110 | 1.12 | 1.36 | 418.4 | 381.9 |
| Sphere | base | 504 | 1163 | 1586 | 1.29 | 1.57 | 1366.5 | 1728.5 |
| Sphere | coarse | 504 | 557 | 743 | 1.28 | 1.69 | 664.6 | 852.1 |
| Sphere | fine | 504 | 2221 | 2899 | 1.28 | 1.71 | 2691.7 | 3640.3 |
| Spindle | base | 59 | 1384 | 1834 | 1.44 | 1.65 | 136.1 | 196.4 |
| Spindle | coarse | 59 | 717 | 940 | 1.36 | 1.69 | 70.6 | 100.7 |
| Spindle | fine | 59 | 2556 | 3674 | 1.45 | 1.82 | 307.2 | 440.1 |
| Torus | base | 199 | 3341 | 4163 | 1.18 | 1.50 | 940.4 | 1121.5 |
| Torus | coarse | 199 | 1747 | 2109 | 1.17 | 1.48 | 489.7 | 553.5 |
| Torus | fine | 199 | 7206 | 9713 | 1.20 | 1.84 | 2016.8 | 2482.0 |

## pole cells: sphere faces with a boundary within 1e-2 rad (chart latitude) of a pole
- ('base', 'at pole'): 456
- ('base', 'near pole'): 7
- ('coarse', 'at pole'): 456
- ('coarse', 'near pole'): 7
- ('fine', 'at pole'): 456
- ('fine', 'near pole'): 7
