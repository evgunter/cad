# source: /home/user/rm-data/re-tour-tess-budget; bodies (distinct by base digest and chart-lane outcome): 52; body rows 156; face rows 1278; fine-δ skips 0

## 1. triangles, chart lane over curved lane, per face (both lanes meshed the face)
| chart | δ | faces | median | p90 | max | min | total/total | =1 | >1 | <1 |
|---|---|---|---|---|---|---|---|---|---|---|
| Cone | base | 26 | 2.660 | 7.527 | 9.253 | 1.000 | 4.618 | 2 | 24 | 0 |
| Cone | coarse | 26 | 2.075 | 5.677 | 6.970 | 1.000 | 3.518 | 2 | 24 | 0 |
| Cone | fine | 26 | 3.182 | 10.500 | 13.030 | 1.000 | 6.252 | 2 | 24 | 0 |
| Cylinder | base | 189 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 189 | 0 | 0 |
| Cylinder | coarse | 189 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 189 | 0 | 0 |
| Cylinder | fine | 189 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 189 | 0 | 0 |
| Sphere | base | 125 | 1.000 | 1.250 | 1.250 | 1.000 | 1.002 | 101 | 24 | 0 |
| Sphere | coarse | 125 | 1.000 | 1.250 | 1.250 | 1.000 | 1.005 | 101 | 24 | 0 |
| Sphere | fine | 125 | 1.000 | 1.250 | 1.250 | 1.000 | 1.001 | 101 | 24 | 0 |
| Torus | base | 81 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 81 | 0 | 0 |
| Torus | coarse | 81 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 81 | 0 | 0 |
| Torus | fine | 81 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 81 | 0 | 0 |

## 2. where the ratio is not 1 (base δ): what differs
| chart | faces ≠1 | nu differs | rows≠nv-1 | chart corr added>0 | curved corr added>0 | off-lattice bdry pts>0 | laid<cand | bverts differ |
|---|---|---|---|---|---|---|---|---|
| Cone | 24 | 0 | 24 | 0 | 0 | 24 | 0 | 0 |
| Cylinder | 0 | | | | | | | |
| Sphere | 24 | 24 | 0 | 0 | 0 | 0 | 0 | 0 |
| Torus | 0 | | | | | | | |

### 2b. the base-δ faces with the largest |log ratio| (up to 12)
- Cone demo-tour face 9: 95 → 879; curved {'nu': 29.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 29.0, 'rows': 14.0, 'hu': 0.2174588386926648, 'hv': 0.40309801336926443, 'bpts': 97.0, 'off_rim': 93.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 392.0, 'laid': 392.0, 'corr_rounds': 0.0}; bverts 95/95
- Cone demo-tour face 3: 93 → 847; curved {'nu': 30.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 30.0, 'rows': 13.0, 'hu': 0.2148255585922798, 'hv': 0.4080294135343305, 'bpts': 95.0, 'off_rim': 84.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 377.0, 'laid': 377.0, 'corr_rounds': 0.0}; bverts 93/93
- Cone demo-tour face 3: 90 → 684; curved {'nu': 28.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 28.0, 'rows': 11.0, 'hu': 0.22917499238174513, 'hv': 0.3888103593846065, 'bpts': 92.0, 'off_rim': 84.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 297.0, 'laid': 297.0, 'corr_rounds': 0.0}; bverts 90/90
- Cone demo-tour face 9: 91 → 685; curved {'nu': 28.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 28.0, 'rows': 11.0, 'hu': 0.23227538383973487, 'hv': 0.3836319896100653, 'bpts': 93.0, 'off_rim': 88.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 297.0, 'laid': 297.0, 'corr_rounds': 0.0}; bverts 91/91
- Cone demo-tour face 3: 93 → 653; curved {'nu': 29.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 29.0, 'rows': 10.0, 'hu': 0.2231046633917735, 'hv': 0.4144776476559963, 'bpts': 95.0, 'off_rim': 91.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 280.0, 'laid': 280.0, 'corr_rounds': 0.0}; bverts 93/93
- Cone demo-tour face 3: 98 → 678; curved {'nu': 30.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 30.0, 'rows': 10.0, 'hu': 0.21447704411216284, 'hv': 0.45035107136021985, 'bpts': 100.0, 'off_rim': 90.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 290.0, 'laid': 290.0, 'corr_rounds': 0.0}; bverts 98/98
- Cone demo-tour face 3: 92 → 632; curved {'nu': 28.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 28.0, 'rows': 10.0, 'hu': 0.22893360471200075, 'hv': 0.4039466968525443, 'bpts': 94.0, 'off_rim': 60.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 270.0, 'laid': 270.0, 'corr_rounds': 0.0}; bverts 92/92
- Cone demo-tour face 9: 99 → 679; curved {'nu': 30.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 30.0, 'rows': 10.0, 'hu': 0.21662802459533279, 'hv': 0.4458879831106268, 'bpts': 101.0, 'off_rim': 96.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 290.0, 'laid': 290.0, 'corr_rounds': 0.0}; bverts 99/99
- Cone demo-tour face 9: 93 → 633; curved {'nu': 28.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 28.0, 'rows': 10.0, 'hu': 0.23179866605635724, 'hv': 0.3989648377194922, 'bpts': 95.0, 'off_rim': 90.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 270.0, 'laid': 270.0, 'corr_rounds': 0.0}; bverts 93/93
- Cone demo-tour face 9: 95 → 635; curved {'nu': 28.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 28.0, 'rows': 10.0, 'hu': 0.2257538945652174, 'hv': 0.4096238853715595, 'bpts': 97.0, 'off_rim': 92.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 270.0, 'laid': 270.0, 'corr_rounds': 0.0}; bverts 95/95
- Cone demo-tour face 3: 17 → 97; curved {'nu': 6.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 6.0, 'rows': 8.0, 'hu': 0.4547851862004896, 'hv': 0.03694692318552294, 'bpts': 19.0, 'off_rim': 10.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 40.0, 'laid': 40.0, 'corr_rounds': 0.0}; bverts 19/19
- Cone demo-tour face 3: 17 → 97; curved {'nu': 6.0, 'nv': 1.0, 'corr_rounds': 0.0}; chart {'nu': 6.0, 'rows': 8.0, 'hu': 0.4547851862004896, 'hv': 0.03694692318552294, 'bpts': 19.0, 'off_rim': 10.0, 'off_side': 0.0, 'off_box': 0.0, 'cand': 40.0, 'laid': 40.0, 'corr_rounds': 0.0}; bverts 19/19

## 3. refusals and folds
### chart lane refuses or panics where the curved lane meshed (faces kept on the curved lane to measure the rest)
| δ | chart | variant | faces | example test | payload (first 220 chars) |
|---|---|---|---|---|---|

### the curved lane refuses the same face too (its body's refusal, then the chart lane's)
| δ | chart | curved lane | chart lane | faces | example test |
|---|---|---|---|---|---|

### bodies whose chart-lane run still refused after keeping every named face

### the other way: curved lane refuses, chart lane meshes

### both refuse
- ('base', 'UnsupportedCurve', 'UnsupportedCurve'): 2
- ('coarse', 'UnsupportedCurve', 'UnsupportedCurve'): 2
- ('fine', 'UnsupportedCurve', 'UnsupportedCurve'): 2

## 4. is each mesh right
- base: bodies 52, both meshed 50; closed curved/chart 50/50; wound 50/50; |ΔV|/|V| max 3.581e-03
- coarse: bodies 52, both meshed 50; closed curved/chart 50/50; wound 50/50; |ΔV|/|V| max 4.818e-03
- fine: bodies 52, both meshed 50; closed curved/chart 50/50; wound 50/50; |ΔV|/|V| max 1.638e-03

| chart | δ | faces | curved dev/δ max | chart dev/δ max | curved >δ | chart >δ | chart coarser & ≤δ |
|---|---|---|---|---|---|---|---|
| Cone | base | 26 | 0.7818 | 0.9577 | 0 | 0 | 0 |
| Cone | coarse | 26 | 0.8755 | 0.9241 | 0 | 0 | 0 |
| Cone | fine | 26 | 0.8810 | 0.9866 | 0 | 0 | 0 |
| Cylinder | base | 189 | 0.9985 | 0.9985 | 0 | 0 | 0 |
| Cylinder | coarse | 189 | 0.9998 | 0.9998 | 0 | 0 | 0 |
| Cylinder | fine | 189 | 0.9977 | 0.9977 | 0 | 0 | 0 |
| Sphere | base | 125 | 0.9763 | 0.9763 | 0 | 0 | 0 |
| Sphere | coarse | 125 | 0.9940 | 0.9940 | 0 | 0 | 0 |
| Sphere | fine | 125 | 0.9947 | 0.9947 | 0 | 0 | 0 |
| Torus | base | 81 | 0.7845 | 0.7845 | 0 | 0 | 0 |
| Torus | coarse | 81 | 0.7409 | 0.7409 | 0 | 0 | 0 |
| Torus | fine | 81 | 0.8488 | 0.8488 | 0 | 0 | 0 |

## 5. wall time per face (median of reps, µs)
| chart | δ | faces | curved median | chart median | chart/curved median of ratios | p90 ratio | sum curved ms | sum chart ms |
|---|---|---|---|---|---|---|---|---|
| Cone | base | 26 | 165 | 385 | 3.00 | 5.81 | 4.1 | 15.1 |
| Cone | coarse | 26 | 115 | 254 | 2.56 | 4.32 | 3.0 | 8.8 |
| Cone | fine | 26 | 275 | 612 | 3.23 | 6.68 | 6.4 | 25.4 |
| Cylinder | base | 189 | 31 | 35 | 1.20 | 1.40 | 10.3 | 12.2 |
| Cylinder | coarse | 189 | 25 | 26 | 1.22 | 1.40 | 7.6 | 9.1 |
| Cylinder | fine | 189 | 35 | 44 | 1.20 | 1.48 | 13.2 | 15.4 |
| Sphere | base | 125 | 115 | 133 | 1.23 | 1.67 | 32.9 | 41.4 |
| Sphere | coarse | 125 | 48 | 75 | 1.33 | 1.75 | 17.3 | 20.3 |
| Sphere | fine | 125 | 170 | 200 | 1.23 | 1.59 | 64.1 | 77.0 |
| Torus | base | 81 | 440 | 461 | 1.06 | 1.25 | 77.4 | 79.4 |
| Torus | coarse | 81 | 263 | 265 | 1.10 | 1.33 | 45.2 | 42.8 |
| Torus | fine | 81 | 674 | 804 | 1.12 | 1.30 | 147.9 | 154.4 |

## pole cells: sphere faces with a boundary within 1e-2 rad (chart latitude) of a pole
- ('base', 'at pole'): 111
- ('coarse', 'at pole'): 111
- ('fine', 'at pole'): 111
