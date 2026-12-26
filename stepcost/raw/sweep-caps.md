| cap | size | questions (weighed) | reached | total | most spent | a step p10 | p50 | p90 | most | p90/p10 | most/p10 | whole cap p50, p90 | inner counted | ended with nothing charged |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| embedding | 65536 | 2345 | 7 | 581 s | 65536 | 62.2 us | 745 us | 2.53 ms | 60.7 ms | 40.6 | 975 | 48.9 s, 166 s | 94% | 0, 0 ns |
| … 256 and more | | 536 | | | | 46.8 us | 398 us | 2.04 ms | 9.59 ms | 43.7 | 205 | 26.1 s, 134 s | | |
| embedding.walk | 65536 | 2345 | 2 | 402 s | 65536 | 48.3 us | 487 us | 1.74 ms | 15.8 ms | 36 | 328 | 31.9 s, 114 s | 5% | 0, 0 ns |
| … 256 and more | | 536 | | | | 42.6 us | 355 us | 1.63 ms | 9.17 ms | 38.4 | 215 | 23.3 s, 107 s | | |
| by_feet | 2048 | 21373 | 0 | 85.8 s | 133 | 62.7 us | 162 us | 438 us | 18.7 ms | 6.99 | 298 | 331 ms, 898 ms | 6% | 0, 0 ns |
| … 8 and more | | 13130 | | | | 70.2 us | 152 us | 318 us | 1.25 ms | 4.53 | 17.9 | 312 ms, 651 ms | | |
| boundary_run | 1024 | 18244 | 0 | 36.5 s | 598 | 15.7 us | 20 us | 68.9 us | 1.66 ms | 4.39 | 106 | 20.5 ms, 70.5 ms | 0% | 7729, 2.72 ms |
| … 8 and more | | 17432 | | | | 15.7 us | 20.1 us | 70.3 us | 1.66 ms | 4.49 | 106 | 20.5 ms, 72 ms | | |
| offset_fit | 16384 | 101 | 2 | 23.5 s | 9706 | 24.2 us | 28.1 us | 275 us | 1.31 ms | 11.4 | 54.2 | 461 ms, 4.51 s | 0% | 0, 0 ns |
| … 64 and more | | 23 | | | | 117 us | 269 us | 328 us | 1.31 ms | 2.81 | 11.2 | 4.4 s, 5.38 s | | |
| volume.reading | none | 2004 | 0 | 21.5 s | 5849088 | 850 ns | 1.16 us | 2.31 us | 25.1 us | 2.72 | 29.5 | 0 ns, 0 ns | 76% | 10452, 5.53 s |
| quad@props/quad/trimmed.rs:3513 | none | 301 | 182 | 17.5 s | 1578624 | 75.4 ns | 198 ns | 272 ns | 1.05 us | 3.61 | 14 | 0 ns, 0 ns | 0% | 0, 0 ns |
| head_to | 4096 | 3353 | 0 | 11.3 s | 37 | 39.8 us | 296 us | 841 us | 3.5 ms | 21.1 | 87.9 | 1.21 s, 3.45 s | 5% | 55823, 1.47 s |
| … 16 and more | | 209 | | | | 198 us | 946 us | 1.9 ms | 3.5 ms | 9.62 | 17.7 | 3.87 s, 7.8 s | | |
| bisect@ssi/one_arc.rs:276 | 4096 | 36276 | 0 | 7.76 s | 3 | 43 us | 88.8 us | 309 us | 3.17 ms | 7.18 | 73.8 | 364 ms, 1.26 s | 0% | 0, 0 ns |
| bisect@curves/on_carrier.rs:1057 | 4096 | 2683151 | 26 | 7.57 s | 4096 | 792 ns | 1.06 us | 1.8 us | 423 us | 2.27 | 533 | 4.33 ms, 7.36 ms | 0% | 0, 0 ns |
| … 16 and more | | 67017 | | | | 158 ns | 917 ns | 1.93 us | 125 us | 12.3 | 793 | 3.76 ms, 7.92 ms | | |
| WITHIN | 4096 | 10809 | 10019 | 7.16 s | 1070 | 5.82 us | 11.8 us | 21.3 us | 279 us | 3.65 | 48 | 48.2 ms, 87 ms | 0% | 36597, 1.06 s |
| … 16 and more | | 10033 | | | | 5.57 us | 11.2 us | 17.4 us | 127 us | 3.13 | 22.7 | 45.9 ms, 71.3 ms | | |
| bisect@ssi/exhaust.rs:920 | 200000 | 2320 | 0 | 6.06 s | 1519 | 259 ns | 3.09 us | 129 us | 1.51 ms | 499 | 5.85e+03 | 618 ms, 25.8 s | 0% | 0, 0 ns |
| … 781 and more | | 40 | | | | 20.7 us | 47.9 us | 49.8 us | 50.1 us | 2.4 | 2.42 | 9.58 s, 9.96 s | | |
| volume.refine | 64583624 | 28 | 0 | 5.72 s | 2167200 | 77.2 ns | 505 ns | 1.11 us | 2.71 us | 14.4 | 35.1 | 32.6 s, 71.5 s | 31% | 12321, 6.55 s |
| … 252279 and more | | 13 | | | | 71.2 ns | 282 ns | 1.54 us | 2.71 us | 21.7 | 38.1 | 18.2 s, 99.5 s | | |
| part_to_face | 4096 | 717 | 4 | 4.33 s | 4096 | 15.8 us | 81.3 us | 772 us | 26.9 ms | 48.7 | 1.7e+03 | 333 ms, 3.16 s | 2% | 1430, 533 us |
| … 16 and more | | 111 | | | | 30.7 us | 211 us | 1.98 ms | 3.04 ms | 64.5 | 99 | 866 ms, 8.12 s | | |
| NEAR_CUTS | 64 | 444098 | 0 | 4.03 s | 65 | 48.6 ns | 87.6 ns | 195 ns | 316 us | 4.02 | 6.5e+03 | 5.61 us, 12.5 us | 0% | 0, 0 ns |
| … 8 and more | | 6364 | | | | 4.24 us | 15.8 us | 64.8 us | 220 us | 15.3 | 51.8 | 1.01 ms, 4.15 ms | | |
| bracket.walk | 4096 | 868 | 0 | 1.78 s | 196 | 10.4 us | 16.3 us | 367 us | 4.54 ms | 35.2 | 437 | 66.9 ms, 1.5 s | 1% | 0, 0 ns |
| … 16 and more | | 107 | | | | 96.7 us | 196 us | 1.15 ms | 2.71 ms | 11.9 | 28 | 804 ms, 4.7 s | | |
| bisect@pieced_arc.rs:136 | 4097 | 6874 | 0 | 1.57 s | 407 | 182 ns | 1.54 us | 2.68 us | 104 us | 14.7 | 573 | 6.31 ms, 11 ms | 0% | 0, 0 ns |
| … 16 and more | | 4042 | | | | 1.04 us | 1.47 us | 1.88 us | 3.93 us | 1.81 | 3.78 | 6.04 ms, 7.72 ms | | |
| trim_run | 1024 | 886 | 0 | 1.48 s | 156 | 15.7 us | 20.9 us | 59.2 us | 974 us | 3.76 | 61.9 | 21.4 ms, 60.6 ms | 0% | 22627, 9.83 ms |
| … 8 and more | | 880 | | | | 15.7 us | 20.8 us | 58.4 us | 974 us | 3.72 | 62 | 21.3 ms, 59.8 ms | | |
| bisect@ssi/one_arc.rs:1436 | 4096 | 42225 | 0 | 1.45 s | 55 | 1.48 us | 4.69 us | 17.7 us | 125 us | 11.9 | 84 | 19.2 ms, 72.6 ms | 0% | 0, 0 ns |
| … 16 and more | | 379 | | | | 7.06 us | 8.28 us | 11.9 us | 18.1 us | 1.69 | 2.57 | 33.9 ms, 48.8 ms | | |
| counter@carrier_image.rs:1135 | 24 | 266 | 0 | 1.44 s | 9 | 498 us | 3.36 ms | 8.76 ms | 17.6 ms | 17.6 | 35.4 | 80.5 ms, 210 ms | 100% | 1033, 5.22 s |
| counter@carrier_image.rs:1136 | 4096 | 266 | 0 | 1.44 s | 270 | 91.2 us | 237 us | 4.37 ms | 8.81 ms | 47.9 | 96.6 | 971 ms, 17.9 s | 0% | 1033, 5.22 s |
| … 16 and more | | 100 | | | | 52.9 us | 181 us | 236 us | 346 us | 4.47 | 6.55 | 742 ms, 967 ms | | |
| bisect@pieced_arc.rs:206 | 4097 | 3990 | 0 | 1.33 s | 398 | 1.14 us | 1.71 us | 2.2 us | 36.1 us | 1.92 | 31.5 | 7.03 ms, 9 ms | 0% | 0, 0 ns |
| … 16 and more | | 2826 | | | | 1.14 us | 1.71 us | 1.84 us | 18 us | 1.61 | 15.8 | 6.99 ms, 7.54 ms | | |
| CONTACT_PIECES | 4096 | 2970 | 1 | 1.03 s | 4097 | 4.63 us | 6.82 us | 9.36 us | 41.7 us | 2.02 | 9 | 27.9 ms, 38.3 ms | 0% | 0, 0 ns |
| … 16 and more | | 1640 | | | | 5.72 us | 6.94 us | 8.69 us | 22.6 us | 1.52 | 3.96 | 28.4 ms, 35.6 ms | | |
| bisect@half_angle.rs:1553 | 4112 | 4378 | 0 | 1.01 s | 64 | 839 ns | 2.01 us | 30.5 us | 131 us | 36.4 | 157 | 8.26 ms, 125 ms | 0% | 0, 0 ns |
| … 16 and more | | 1826 | | | | 1.03 us | 3.15 us | 33.7 us | 79.8 us | 32.7 | 77.3 | 13 ms, 139 ms | | |
| BALL_VISITS | 1024 | 249 | 0 | 976 ms | 114 | 31.8 us | 58.3 us | 102 us | 141 us | 3.22 | 4.45 | 59.7 ms, 105 ms | 0% | 0, 0 ns |
| … 8 and more | | 247 | | | | 31.7 us | 59.9 us | 103 us | 141 us | 3.23 | 4.46 | 61.3 ms, 105 ms | | |
| copy_misses | none | 209636 | 0 | 935 ms | 112 | 53.9 ns | 62.1 ns | 85.2 ns | 6.08 us | 1.58 | 113 | 0 ns, 0 ns | 0% | 0, 0 ns |
| bisect@ssi/four.rs:452 | 4096 | 227 | 0 | 908 ms | 55 | 375 us | 661 us | 2.77 ms | 9.01 ms | 7.38 | 24 | 2.71 s, 11.4 s | 0% | 0, 0 ns |
| line_patch::CELL_VISITS | 16384 | 808 | 3 | 886 ms | 16385 | 476 ns | 1.11 us | 379 us | 8.55 ms | 796 | 1.8e+04 | 18.2 ms, 6.2 s | 0% | 0, 0 ns |
| … 64 and more | | 34 | | | | 4.13 us | 87.1 us | 116 us | 136 us | 28.1 | 33 | 1.43 s, 1.9 s | | |
| END_READINGS | 1024 | 742 | 0 | 632 ms | 53 | 2.12 us | 4.57 us | 69.2 us | 91.5 us | 32.6 | 43.1 | 4.68 ms, 70.9 ms | 0% | 0, 0 ns |
| clearance_bound | 65536 | 15 | 1 | 621 ms | 21075 | 12.8 us | 153 us | 406 us | 417 us | 31.6 | 32.5 | 10 s, 26.6 s | 100% | 0, 0 ns |
| … 256 and more | | 5 | | | | 11.1 us | 13.5 us | 41 us | 41 us | 3.69 | 3.69 | 887 ms, 2.69 s | | |
| bound.walk | 65536 | 15 | 1 | 620 ms | 21075 | 693 ns | 75.7 us | 273 us | 323 us | 394 | 465 | 4.96 s, 17.9 s | 0% | 0, 0 ns |
| … 256 and more | | 5 | | | | 11.1 us | 13.5 us | 40.9 us | 40.9 us | 3.69 | 3.69 | 884 ms, 2.68 s | | |
| counter@ssi/certify.rs:1339 | 4096 | 2020 | 0 | 429 ms | 377 | 308 ns | 663 ns | 8.15 us | 55.1 us | 26.5 | 179 | 2.72 ms, 33.4 ms | 0% | 36238, 29.6 s |
| … 16 and more | | 1934 | | | | 304 ns | 594 ns | 7.97 us | 55.1 us | 26.2 | 181 | 2.43 ms, 32.6 ms | | |
| quad@props/quad/rotational.rs:2180 | none | 3918 | 3868 | 414 ms | 293920 | 255 ns | 395 ns | 602 ns | 7.01 us | 2.36 | 27.5 | 0 ns, 0 ns | 0% | 0, 0 ns |
| quad@props/quad/rotational.rs:2415 | 64000000 | 4680 | 0 | 390 ms | 76752 | 255 ns | 394 ns | 744 ns | 2.86 us | 2.92 | 11.2 | 25.2 s, 47.6 s | 0% | 0, 0 ns |
| bisect@pcurve_cache/projected.rs:2811 | 2097151 | 48067 | 0 | 309 ms | 15 | 2.7 us | 5.89 us | 10.5 us | 211 us | 3.89 | 77.9 | 12.4 s, 22.1 s | 0% | 0, 0 ns |
| bisect@curve_face/carrier_distance.rs:1250 | 64 | 158309 | 0 | 278 ms | 32 | 92.4 ns | 141 ns | 1.76 us | 84.3 us | 19.1 | 912 | 9.02 us, 113 us | 0% | 0, 0 ns |
| … 8 and more | | 16356 | | | | 95.8 ns | 119 ns | 2.04 us | 81.1 us | 21.3 | 847 | 7.61 us, 130 us | | |
| quad@props/spiric.rs:635 | none | 72 | 23 | 267 ms | 317440 | 328 ns | 484 ns | 541 ns | 684 ns | 1.65 | 2.08 | 0 ns, 0 ns | 0% | 0, 0 ns |
| counter@blend/reach.rs:2772 | 4096 | 711 | 0 | 261 ms | 4096 | 856 ns | 1.79 us | 139 us | 216 us | 163 | 253 | 7.33 ms, 570 ms | 0% | 1616, 8.45 ms |
| … 16 and more | | 157 | | | | 346 ns | 2.23 us | 165 us | 216 us | 477 | 624 | 9.14 ms, 677 ms | | |
| counter@spline_trim/side.rs:1101 | 65536 | 456 | 0 | 235 ms | 26 | 13 us | 54.5 us | 217 us | 849 us | 16.8 | 65.4 | 3.57 s, 14.3 s | 0% | 900, 74.5 ms |
| counter@edge_wedge.rs:1193 | 64 | 528 | 0 | 217 ms | 11 | 3.92 us | 14.3 us | 375 us | 2.18 ms | 95.5 | 556 | 918 us, 24 ms | 0% | 488, 2.52 s |
| … 8 and more | | 184 | | | | 3.32 us | 103 us | 110 us | 2.18 ms | 33.2 | 657 | 6.57 ms, 7.06 ms | | |
| WITNESS_CELLS | 4096 | 720 | 0 | 120 ms | 3 | 18.3 us | 118 us | 301 us | 2.66 ms | 16.4 | 145 | 483 ms, 1.23 s | 10% | 0, 0 ns |
| bisect@curve_face/composite/walk.rs:502 | 4097 | 1022 | 0 | 98.6 ms | 334 | 617 ns | 39.6 us | 97.7 us | 222 us | 158 | 360 | 162 ms, 400 ms | 0% | 0, 0 ns |
| … 16 and more | | 354 | | | | 485 ns | 965 ns | 1.6 us | 5.34 us | 3.31 | 11 | 3.95 ms, 6.57 ms | | |
| bisect@curve_face/spline_face.rs:1109 | 4097 | 81 | 0 | 81.3 ms | 70 | 74.1 us | 98.5 us | 210 us | 806 us | 2.84 | 10.9 | 403 ms, 861 ms | 0% | 0, 0 ns |
| … 16 and more | | 9 | | | | 120 us | 142 us | 196 us | 204 us | 1.63 | 1.7 | 580 ms, 803 ms | | |
| bisect@curve_pair/beside.rs:123 | 4097 | 48 | 0 | 65.6 ms | 57 | 9.09 us | 74.9 us | 253 us | 268 us | 27.9 | 29.5 | 307 ms, 1.04 s | 93% | 0, 0 ns |
| … 16 and more | | 24 | | | | 8.93 us | 10.3 us | 12.4 us | 13 us | 1.39 | 1.46 | 42.4 ms, 50.8 ms | | |
| bisect@chart_singularity.rs:1098 | 32832 | 2130 | 0 | 41.2 ms | 64 | 154 ns | 182 ns | 737 ns | 2.99 us | 4.77 | 19.3 | 5.96 ms, 24.2 ms | 0% | 0, 0 ns |
| bisect@curve_pair/beside.rs:258 | 4097 | 1584 | 0 | 39.2 ms | 50 | 707 ns | 4.26 us | 6.95 us | 35 us | 9.83 | 49.5 | 17.5 ms, 28.5 ms | 0% | 0, 0 ns |
| … 16 and more | | 168 | | | | 4.66 us | 5.43 us | 7.51 us | 8.85 us | 1.61 | 1.9 | 22.2 ms, 30.8 ms | | |
| bisect@curve_pair/walk.rs:1666 | 4097 | 673 | 0 | 36.3 ms | 111 | 695 ns | 1.6 us | 11.4 us | 36.6 us | 16.3 | 52.7 | 6.54 ms, 46.6 ms | 0% | 0, 0 ns |
| … 16 and more | | 296 | | | | 616 ns | 1.3 us | 2.22 us | 5.81 us | 3.61 | 9.43 | 5.34 ms, 9.1 ms | | |
| quad@props/quad/rotational/torus_cover.rs:188 | 64000000 | 50 | 0 | 36.3 ms | 3136 | 48.8 ns | 388 ns | 448 ns | 485 ns | 9.18 | 9.94 | 24.8 s, 28.7 s | 0% | 0, 0 ns |
| bisect@curve_pair/beside.rs:277 | 4097 | 1524 | 0 | 21.9 ms | 57 | 480 ns | 587 ns | 1.07 us | 6.56 us | 2.24 | 13.7 | 2.41 ms, 4.4 ms | 0% | 0, 0 ns |
| … 16 and more | | 372 | | | | 940 ns | 1.01 us | 1.26 us | 2.15 us | 1.34 | 2.29 | 4.13 ms, 5.15 ms | | |
| bisect@curve_pair/pose/window.rs:546 | 4096 | 498 | 0 | 2.93 ms | 1 | 354 ns | 699 ns | 20.4 us | 51.1 us | 57.6 | 144 | 2.86 ms, 83.6 ms | 1% | 0, 0 ns |
| spline_incidence::CELL_VISITS | 4096 | 40 | 0 | 2.78 ms | 185 | 544 ns | 1.04 us | 1.53 us | 3.09 us | 2.81 | 5.67 | 4.26 ms, 6.27 ms | 0% | 0, 0 ns |
| … 16 and more | | 22 | | | | 770 ns | 1.06 us | 1.3 us | 1.84 us | 1.69 | 2.39 | 4.33 ms, 5.32 ms | | |
| PAIR_VISITS | 65536 | 11 | 0 | 1.9 ms | 391 | 550 ns | 779 ns | 2.08 us | 3.91 us | 3.79 | 7.1 | 51.1 ms, 137 ms | 0% | 0, 0 ns |
| … 256 and more | | 6 | | | | 717 ns | 782 ns | 865 ns | 867 ns | 1.21 | 1.21 | 51.3 ms, 56.7 ms | | |
| bisect@pair_section/ruling.rs:3453 | 979008 | 4 | 0 | 1.8 ms | 96 | 4.09 us | 4.84 us | 6.6 us | 6.6 us | 1.62 | 1.62 | 4.73 s, 6.46 s | 0% | 0, 0 ns |
| ARC_SPLIT_BUDGET | 1024 | 60 | 0 | 648 us | 61 | 255 ns | 263 ns | 353 ns | 1.01 us | 1.38 | 3.98 | 269 us, 361 us | 0% | 0, 0 ns |
| … 8 and more | | 40 | | | | 254 ns | 259 ns | 265 ns | 927 ns | 1.04 | 3.64 | 265 us, 272 us | | |
| bisect@curve_pair/beside.rs:345 | 4097 | 48 | 0 | 372 us | 1 | 5.45 us | 7.22 us | 8.99 us | 24 us | 1.65 | 4.41 | 29.6 ms, 36.8 ms | 68% | 0, 0 ns |
| bisect@intersect/section_bounds.rs:725 | 4104 | 20 | 0 | 339 us | 8 | 2.75 us | 3.13 us | 4.57 us | 19 us | 1.66 | 6.91 | 12.9 ms, 18.8 ms | 0% | 0, 0 ns |
| counter@pair_section/ruling.rs:2103 | 32769 | 4 | 0 | 282 us | 96 | 341 ns | 586 ns | 1.43 us | 1.43 us | 4.18 | 4.18 | 19.2 ms, 46.8 ms | 0% | 0, 0 ns |
| bisect@ssi/four.rs:568 | 513 | 450 | 0 | 83.1 us | 1 | 128 ns | 139 ns | 325 ns | 927 ns | 2.54 | 7.23 | 71.3 us, 167 us | 0% | 0, 0 ns |
| CHAIN_VISITS | 8192 | 90 | 0 | 65.9 us | 9 | 51.3 ns | 102 ns | 175 ns | 297 ns | 3.41 | 5.78 | 833 us, 1.43 ms | 0% | 0, 0 ns |
| bisect@spline_arc.rs:119 | 4097 | 24 | 0 | 29.3 us | 1 | 1.05 us | 1.2 us | 1.45 us | 1.56 us | 1.38 | 1.49 | 4.93 ms, 5.95 ms | 0% | 0, 0 ns |

embedding
   least     7.12 us a step, 31 steps, 221 us, cap, [Interval] self_intersection_proves_injectivity::a_budget_refusal_names_its_two_faces_and_ends_the_ask {'faces': 10, 'curved': 0, 'spline': 0, 'controls': 0, 'candidates': 31, 'splits': 0}
   most      60.7 ms a step, 16 steps, 971 ms, holds, [f64] self_intersection_proves_injectivity::a_lofted_kiss_cut_across_holds_by_the_quadric_at_its_end {'faces': 1, 'curved': 1, 'spline': 1, 'controls': 6, 'candidates': 1, 'splits': 15}
   longest   9.59 ms a step, 4169 steps, 40 s, holds, [f64] self_intersection_proves_injectivity::a_lofted_kiss_cut_across_holds_by_the_quadric_at_its_end {'faces': 7, 'curved': 5, 'spline': 5, 'controls': 28, 'candidates': 25, 'splits': 4144}
embedding.walk
   least     20.7 ns a step, 31 steps, 641 ns, cap, [Interval] self_intersection_proves_injectivity::a_budget_refusal_names_its_two_faces_and_ends_the_ask {'visited': 0, 'deepest': 0}
   most      15.8 ms a step, 16 steps, 253 ms, -, [f64] self_intersection_proves_injectivity::a_lofted_kiss_cut_across_holds_by_the_quadric_at_its_end {'visited': 31, 'deepest': 7}
   longest   9.17 ms a step, 4169 steps, 38.2 s, -, [f64] self_intersection_proves_injectivity::a_lofted_kiss_cut_across_holds_by_the_quadric_at_its_end {'visited': 8307, 'deepest': 50}
by_feet
   least     7.24 us a step, 1 steps, 7.24 us, answer, [Interval] self_intersection_proves_injectivity::a_flush_union_at_the_session_boxs_wall_holds {'k': 0}
   most      18.7 ms a step, 1 steps, 18.7 ms, answer, [Interval] a_cross_drilled_rod_is_embedded::a_small_cross_drilled_rod_is_embedded_turned {'k': 1}
   longest    518 us a step, 117 steps, 60.7 ms, answer, [Interval] self_intersection_proves_injectivity::a_pencils_cut_holds_on_both_sides_of_its_walls_seam_in_every_pose {'k': 0}
boundary_run
   least     11.2 us a step, 26 steps, 292 us, -, [Interval] self_intersection_proves_injectivity::a_closed_spine_reads_violated_top_against_bottom {}
   most      1.66 ms a step, 44 steps, 72.9 ms, -, [Interval] self_intersection_proves_injectivity::a_lofted_kiss_cut_across_holds_by_the_quadric_at_its_end {}
   longest    262 us a step, 598 steps, 157 ms, -, [Interval] self_intersection_proves_injectivity::an_arc_spine_past_a_full_turn_reads_violated {}
offset_fit
   least     19.9 us a step, 16 steps, 319 us, answer, [f64] offd_r1_probes::moved_together_outward_every_edge_leaves_the_fits_windows {'peak_cap': 2304, 'rounds': 1, 'peak': 16}
   most      1.31 ms a step, 5034 steps, 6.6 s, cap, [f64] encl_curved_loft_shell::shelling_the_vase_refuses_at_a_walls_fit_and_its_cap_moves_alone_onto_a_wall_row {'peak_cap': 2304, 'rounds': 9, 'peak': 2025}
   longest   1.31 ms a step, 5034 steps, 6.6 s, cap, [f64] encl_curved_loft_shell::shelling_the_vase_refuses_at_a_walls_fit_and_its_cap_moves_alone_onto_a_wall_row {'peak_cap': 2304, 'rounds': 9, 'peak': 2025}
volume.reading
   least     4.68 ns a step, 212656 steps, 995 us, -, [f64] a_cross_drilled_rod_is_embedded::a_small_cross_drilled_rod_is_embedded_turned {'faces': 6}
   most      25.1 us a step, 144 steps, 3.61 ms, -, [Interval] self_intersection_proves_injectivity::a_flap_through_a_pencil_cuts_wall_at_its_seam_vertex_never_holds {'faces': 4}
   longest    601 ns a step, 5849088 steps, 3.51 s, -, [f64] encl_curved_loft_shell::shelling_the_curved_loft_builds_or_refuses_at_a_walls_fit {'faces': 12}
quad@props/quad/trimmed.rs:3513
   least     55.8 ns a step, 81700 steps, 4.56 ms, open, [] a_cut_loft_unites_again::a_cut_half_against_a_brick_flush_with_its_cut {}
   most      1.05 us a step, 1578624 steps, 1.66 s, cap, [] encl_curved_loft_shell::a_moved_curved_fitted_cap_builds_where_its_fit_certifies {}
   longest   1.05 us a step, 1578624 steps, 1.66 s, cap, [] encl_curved_loft_shell::a_moved_curved_fitted_cap_builds_where_its_fit_certifies {}
head_to
   least     20.9 us a step, 2 steps, 41.7 us, -, [Interval] self_intersection_proves_injectivity::a_wall_holds_against_a_face_at_a_vertex_mid_circle {'k': 0}
   most       3.5 ms a step, 35 steps, 123 ms, -, [Interval] a_wall_against_itself_at_its_collapsed_side::a_loft_turning_past_a_full_turn_crosses_itself {'k': 6}
   longest    3.5 ms a step, 35 steps, 123 ms, -, [Interval] a_wall_against_itself_at_its_collapsed_side::a_loft_turning_past_a_full_turn_crosses_itself {'k': 6}
bisect@ssi/one_arc.rs:276
   least     26.1 us a step, 1 steps, 26.1 us, -, [(f64, f64, usize)] self_intersection_proves_injectivity::a_lofted_kiss_cut_across_holds_by_the_quadric_at_its_end {'roots': 1}
   most      3.17 ms a step, 1 steps, 3.17 ms, -, [(f64, f64, usize)] encl_curved_loft_shell::a_moved_curved_fitted_cap_builds_where_its_fit_certifies {'roots': 1}
   longest   1.27 ms a step, 3 steps, 3.8 ms, -, [(f64, f64, usize)] saddle_wall_offset_fit::a_larger_factor_answers_where_the_cap_stopped_and_moves_no_fit {'roots': 1}
bisect@curves/on_carrier.rs:1057
   least     91.4 ns a step, 1 steps, 91.4 ns, -, [(f64, f64)] self_intersection_proves_injectivity::a_cone_cut_out_through_its_base_holds_in_every_placement {'roots': 1}
   most       423 us a step, 1 steps, 423 us, answer, [(Interval, Interval)] self_intersection_proves_injectivity::a_flap_through_a_pencil_cuts_wall_at_its_seam_vertex_never_holds {'roots': 1}
   longest   2.86 us a step, 4096 steps, 11.7 ms, cap, [(Interval, Interval)] self_intersection_proves_injectivity::a_lofted_kiss_cut_across_holds_by_the_quadric_at_its_end {'roots': 1}
WITHIN
   least     3.84 us a step, 48 steps, 185 us, cap, [] self_intersection_proves_injectivity::the_rounded_octagon_holds_at_both_scalars_in_every_pose {}
   most       279 us a step, 3 steps, 838 us, -, [] self_intersection_proves_injectivity::a_lofted_kiss_cut_across_holds_by_the_quadric_at_its_end {}
   longest   48.1 us a step, 1070 steps, 51.5 ms, cap, [] self_intersection_proves_injectivity::a_pencils_cut_holds_on_both_sides_of_its_walls_seam_in_every_pose {}
bisect@ssi/exhaust.rs:920
   least      163 ns a step, 1 steps, 163 ns, -, [(ParamSpan, u32)] self_intersection_proves_injectivity::a_lofted_kiss_cut_across_holds_by_the_quadric_at_its_end {'roots': 1}
   most      1.51 ms a step, 11 steps, 16.7 ms, -, [(UvRect, u32)] a_lofted_cylinder_less_a_ball_holds_its_volume::a_lofted_cylinder_less_a_ball_on_its_axis_holds_its_closed_form {'roots': 1}
   longest    251 us a step, 383 steps, 96.1 ms, -, [(UvRect, u32)] a_lofted_cylinder_less_a_ball_holds_its_volume::a_lofted_cylinder_less_a_ball_on_its_axis_holds_its_closed_form {'roots': 1}
volume.refine
   least     70.6 ns a step, 2167200 steps, 153 ms, answer, [f64] a_cut_loft_unites_again::a_cut_half_against_a_brick_flush_with_its_cut {'faces': 6, 'steps': 4}
   most      2.71 us a step, 549376 steps, 1.49 s, answer, [f64] a_cut_loft_unites_again::a_round_loft_cut_at_its_walls_knot_holds_its_halves {'faces': 8, 'steps': 4}
   longest   2.71 us a step, 549376 steps, 1.49 s, answer, [f64] a_cut_loft_unites_again::a_round_loft_cut_at_its_walls_knot_holds_its_halves {'faces': 8, 'steps': 4}
part_to_face
   least      1.7 us a step, 1 steps, 1.7 us, -, [Interval] self_intersection_proves_injectivity::a_lofted_wedge_0_kiss_holds_by_the_quadric_between_its_walls {'k': 6}
   most      26.9 ms a step, 1 steps, 26.9 ms, -, [Interval] self_intersection_proves_injectivity::a_lofted_kiss_cut_across_holds_by_the_quadric_at_its_end {'k': 6}
   longest   80.3 us a step, 4096 steps, 329 ms, cap, [Interval] self_intersection_proves_injectivity::a_base_tipped_through_a_cut_cones_wall_never_reads_embedded {'k': 0}
NEAR_CUTS
   least     28.6 ns a step, 1 steps, 28.6 ns, -, [] self_intersection_proves_injectivity::a_wedge_through_a_collar_holds_beside_the_seam_in_every_pose {}
   most       316 us a step, 3 steps, 948 us, -, [] self_intersection_proves_injectivity::a_long_helical_sweep_certifies_within_the_default_budget {}
   longest    214 us a step, 48 steps, 10.3 ms, -, [] self_intersection_proves_injectivity::a_node_of_one_shared_arc_is_parted_by_its_pencil {}
bracket.walk
   least        9 us a step, 8 steps, 72 us, level, [f64] self_intersection_proves_injectivity::a_body_that_does_not_pass_is_told_the_crossing_in_every_placement_and_never_that_it_holds {'visited': 7, 'deepest': 2}
   most      4.54 ms a step, 2 steps, 9.09 ms, level, [f64] self_intersection_proves_injectivity::a_lofted_kiss_cut_across_holds_by_the_quadric_at_its_end {'visited': 3, 'deepest': 1}
   longest   2.71 ms a step, 20 steps, 54.2 ms, level, [Interval] self_intersection_proves_injectivity::a_nodes_corners_hold {'visited': 35, 'deepest': 9}
bisect@pieced_arc.rs:136
   least     75.2 ns a step, 1 steps, 75.2 ns, -, [Piece<f64>] self_intersection_proves_injectivity::a_folded_torus_cut_reads_violated_off_its_spiric_edges {'roots': 1}
   most       104 us a step, 1 steps, 104 us, -, [Piece] self_intersection_proves_injectivity::a_lofted_kiss_cut_across_holds_by_the_quadric_at_its_end {'roots': 1}
   longest   3.93 us a step, 334 steps, 1.31 ms, -, [Piece] self_intersection_proves_injectivity::a_lofted_kiss_cut_across_holds_by_the_quadric_at_its_end {'roots': 334}
trim_run
   least     8.48 us a step, 47 steps, 398 us, -, [Interval] self_intersection_proves_injectivity::the_carvetail_loft_reads_violated_over_every_face {}
   most       974 us a step, 19 steps, 18.5 ms, -, [Interval] self_intersection_proves_injectivity::a_lofted_kiss_cut_across_holds_by_the_quadric_at_its_end {}
   longest    974 us a step, 19 steps, 18.5 ms, -, [Interval] self_intersection_proves_injectivity::a_lofted_kiss_cut_across_holds_by_the_quadric_at_its_end {}
bisect@ssi/one_arc.rs:1436
   least     1.32 us a step, 1 steps, 1.32 us, -, [(Box3, usize)] a_cross_drilled_rod_is_embedded::a_small_cross_drilled_rod_is_embedded_turned {'roots': 1}
   most       125 us a step, 1 steps, 125 us, -, [(Box3, usize)] a_cross_drilled_rod_is_embedded::a_small_cross_drilled_rod_is_embedded_turned {'roots': 1}
   longest   76.4 us a step, 7 steps, 535 us, -, [(Box3, usize)] a_cross_drilled_rod_is_embedded::a_small_cross_drilled_rod_is_embedded_turned {'roots': 1}
counter@carrier_image.rs:1135
   least      254 us a step, 5 steps, 1.27 ms, -, [] a_pinned_lofts_wall_cut_at_its_rim_holds_its_volume::a_notch_and_a_window_in_a_pinned_corners_wall_hold_their_volumes {}
   most      17.6 ms a step, 1 steps, 17.6 ms, -, [] shell_general_door::a_curved_spline_cap_moves_with_its_sides_where_its_certificates_hold {}
   longest   17.6 ms a step, 1 steps, 17.6 ms, -, [] shell_general_door::a_curved_spline_cap_moves_with_its_sides_where_its_certificates_hold {}
counter@carrier_image.rs:1136
   least     38.5 us a step, 270 steps, 10.4 ms, -, [] a_pinned_lofts_wall_cut_at_its_rim_holds_its_volume::a_notch_and_a_window_in_a_pinned_corners_wall_hold_their_volumes {}
   most      8.81 ms a step, 2 steps, 17.6 ms, -, [] shell_general_door::a_curved_spline_cap_moves_with_its_sides_where_its_certificates_hold {}
   longest   8.81 ms a step, 2 steps, 17.6 ms, -, [] shell_general_door::a_curved_spline_cap_moves_with_its_sides_where_its_certificates_hold {}
bisect@pieced_arc.rs:206
   least      926 ns a step, 1 steps, 926 ns, -, [Piece] self_intersection_proves_injectivity::the_vase_with_its_cap_moved_onto_a_wall_row_is_embedded_in_every_pose {'roots': 1}
   most      36.1 us a step, 1 steps, 36.1 us, -, [Piece] self_intersection_proves_injectivity::a_lofted_kiss_cut_across_holds_by_the_quadric_at_its_end {'roots': 1}
   longest   2.57 us a step, 397 steps, 1.02 ms, -, [Piece] self_intersection_proves_injectivity::a_lofted_kiss_cut_across_holds_by_the_quadric_at_its_end {'roots': 397}
CONTACT_PIECES
   least     3.16 us a step, 1 steps, 3.16 us, -, [] self_intersection_proves_injectivity::the_rounded_octagon_holds_at_both_scalars_in_every_pose {}
   most      41.7 us a step, 1 steps, 41.7 us, -, [] self_intersection_proves_injectivity::a_support_face_c1_through_a_vertex_is_embedded_at_its_tangent_joints {}
   longest   7.98 us a step, 4097 steps, 32.7 ms, cap, [] self_intersection_proves_injectivity::a_declared_wedge_0_kiss_holds_by_the_second_order_arm {}
bisect@half_angle.rs:1553
   least      185 ns a step, 16 steps, 2.96 us, -, [(((f64, Sign), (f64, Sign)), Wanting)] shell_drafted_cup::a_drafted_cup_with_rounded_corners_shells_at_every_size {'roots': 16}
   most       131 us a step, 16 steps, 2.1 ms, -, [(((Interval, Sign), (Interval, Sign)), Wanting)] self_intersection_proves_injectivity::a_node_of_one_shared_arc_is_parted_by_its_pencil {'roots': 16}
   longest    131 us a step, 16 steps, 2.1 ms, -, [(((Interval, Sign), (Interval, Sign)), Wanting)] self_intersection_proves_injectivity::a_node_of_one_shared_arc_is_parted_by_its_pencil {'roots': 16}
BALL_VISITS
   least     20.7 us a step, 9 steps, 186 us, -, [] a_cut_loft_unites_again::a_point_on_a_cut_walls_carrier_reads_by_the_wall {}
   most       141 us a step, 57 steps, 8.06 ms, -, [] a_cut_loft_unites_again::a_round_loft_cut_at_its_walls_knot_holds_its_halves {}
   longest   71.1 us a step, 114 steps, 8.11 ms, -, [] a_cut_loft_unites_again::a_round_loft_cut_at_its_walls_knot_holds_its_halves {}
copy_misses
   least     43.7 ns a step, 64 steps, 2.8 us, -, [] self_intersection_proves_injectivity::a_nodes_lens_is_parted_by_its_pencil {}
   most      6.08 us a step, 25 steps, 152 us, -, [] self_intersection_proves_injectivity::a_cone_cut_out_through_its_base_is_embedded_by_its_line_corner_at_the_rim {}
   longest   3.24 us a step, 91 steps, 294 us, -, [] self_intersection_proves_injectivity::a_cone_cut_out_through_its_base_is_embedded_by_its_line_corner_at_the_rim {}
bisect@ssi/four.rs:452
   least     95.3 us a step, 1 steps, 95.3 us, -, [(Box4, usize)] offd_r1_probes::every_err_path_leaves_the_body_bit_untouched {'roots': 1}
   most      9.01 ms a step, 1 steps, 9.01 ms, -, [(Box4, usize)] encl_curved_loft_shell::shelling_the_curved_loft_builds_or_refuses_at_a_walls_fit {'roots': 1}
   longest    491 us a step, 55 steps, 27 ms, answer, [(Box4, usize)] offd_r1_probes::every_err_path_leaves_the_body_bit_untouched {'roots': 1}
line_patch::CELL_VISITS
   least      291 ns a step, 1 steps, 291 ns, -, [f64] a_wall_against_itself_at_its_collapsed_side::a_pinned_square_turned_6_2_is_embedded {}
   most      8.55 ms a step, 1 steps, 8.55 ms, -, [f64] encl_curved_loft_shell::a_moved_plane_meets_a_fitted_cap_along_their_certified_section {}
   longest   4.17 us a step, 16385 steps, 68.3 ms, cap, [f64] a_cut_loft_unites_again::a_point_on_a_cut_walls_carrier_reads_by_the_wall {}
END_READINGS
   least     1.57 us a step, 29 steps, 45.6 us, -, [] self_intersection_proves_injectivity::a_flap_through_a_pinched_cap_at_its_vertex_never_holds {}
   most      91.5 us a step, 47 steps, 4.3 ms, -, [] self_intersection_proves_injectivity::a_long_helical_sweep_certifies_within_the_default_budget {}
   longest   91.2 us a step, 53 steps, 4.84 ms, -, [] self_intersection_proves_injectivity::a_long_helical_sweep_certifies_within_the_default_budget {}
clearance_bound
   least     11.1 us a step, 20689 steps, 230 ms, found, [f64] self_intersection_proves_injectivity::a_metric_bound_reads_a_violation_past_a_refusal {'faces': 7, 'curved': 0, 'spline': 0, 'controls': 0, 'candidates': 28, 'splits': 20661}
   most       417 us a step, 1 steps, 417 us, found, [Interval] self_intersection_proves_injectivity::a_gap_over_a_metre_is_read_in_metres {'faces': 1, 'curved': 1, 'spline': 1, 'controls': 10, 'candidates': 1, 'splits': 0}
   longest   12.8 us a step, 21075 steps, 270 ms, found, [Interval] self_intersection_proves_injectivity::a_metric_bound_reads_a_violation_past_a_refusal {'faces': 7, 'curved': 0, 'spline': 0, 'controls': 0, 'candidates': 28, 'splits': 21047}
bound.walk
   least      670 ns a step, 1 steps, 670 ns, -, [Interval] self_intersection_proves_injectivity::clearance_between_scopes_sharing_an_edge_is_violated_at_zero {'visited': 0, 'deepest': 0}
   most       323 us a step, 1 steps, 323 us, found, [Interval] self_intersection_proves_injectivity::a_gap_over_a_metre_is_read_in_metres {'visited': 1, 'deepest': 0}
   longest   12.8 us a step, 21075 steps, 270 ms, found, [Interval] self_intersection_proves_injectivity::a_metric_bound_reads_a_violation_past_a_refusal {'visited': 26065, 'deepest': 14}
counter@ssi/certify.rs:1339
   least      186 ns a step, 252 steps, 46.8 us, -, [] self_intersection_proves_injectivity::a_cone_wedge_past_a_half_turn_is_embedded_at_its_apex {}
   most      55.1 us a step, 44 steps, 2.43 ms, -, [] self_intersection_proves_injectivity::a_cone_cut_a_millionth_and_a_hundred_thousandth_past_a_graze_is_embedded {}
   longest   9.32 us a step, 275 steps, 2.56 ms, -, [] self_intersection_proves_injectivity::a_cone_wedge_past_a_half_turn_is_embedded_at_its_apex {}
quad@props/quad/rotational.rs:2180
   least   0.0345 ns a step, 76656 steps, 2.65 us, floor, [] a_cross_drilled_rod_is_embedded::a_small_cross_drilled_rod_is_embedded_turned {}
   most      7.01 us a step, 192 steps, 1.35 ms, cap, [] shell_drafted_cup::a_drafted_cup_with_a_rounded_floor_shells_at_every_size {}
   longest    188 ns a step, 293920 steps, 55.1 ms, floor, [] a_lofted_cylinder_less_a_ball_holds_its_volume::a_lofted_cylinder_less_a_ball_on_its_axis_holds_its_closed_form {}
quad@props/quad/rotational.rs:2415
   least    0.136 ns a step, 76656 steps, 10.4 us, floor, [] a_cross_drilled_rod_is_embedded::a_small_cross_drilled_rod_is_embedded_turned {}
   most      2.86 us a step, 96 steps, 275 us, open, [] self_intersection_proves_injectivity::a_nodes_corners_hold {}
   longest    2.3 us a step, 240 steps, 551 us, open, [] self_intersection_proves_injectivity::a_node_of_one_shared_arc_is_parted_by_its_pencil {}
bisect@pcurve_cache/projected.rs:2811
   least      570 ns a step, 1 steps, 570 ns, -, [(f64, f64, u32)] self_intersection_proves_injectivity::a_two_arc_lunes_hollow_holds_moved_at_random {'roots': 1}
   most       211 us a step, 1 steps, 211 us, -, [(f64, f64, u32)] self_intersection_proves_injectivity::a_two_arc_lunes_hollow_holds_moved_at_random {'roots': 1}
   longest    211 us a step, 1 steps, 211 us, -, [(f64, f64, u32)] self_intersection_proves_injectivity::a_two_arc_lunes_hollow_holds_moved_at_random {'roots': 1}
bisect@curve_face/carrier_distance.rs:1250
   least     55.2 ns a step, 1 steps, 55.2 ns, answer, [(f64, f64)] a_wall_against_itself_at_its_collapsed_side::a_lune_turned_3_5_is_embedded {'roots': 1}
   most      84.3 us a step, 1 steps, 84.3 us, answer, [(Sym<Interval>, Sym<Interval>)] shell_cavity_embedded::valid_bodies_shell_at_both_certifying_scalars {'roots': 1}
   longest   81.1 us a step, 16 steps, 1.3 ms, -, [(Interval, Interval)] self_intersection_proves_injectivity::a_node_of_one_shared_arc_is_parted_by_its_pencil {'roots': 16}
quad@props/spiric.rs:635
   least      178 ns a step, 4960 steps, 880 us, cap, [] shell7_seam_corner::a_three_quarter_turn_cone_frustum_hollows {}
   most       684 ns a step, 1472 steps, 1.01 ms, cap, [] self_intersection_proves_injectivity::every_face_window_holds_its_boundary_in_every_frame {}
   longest    341 ns a step, 317440 steps, 108 ms, open, [] encl_curved_loft_shell::shelling_the_vase_refuses_at_a_walls_fit_and_its_cap_moves_alone_onto_a_wall_row {}
counter@blend/reach.rs:2772
   least      218 ns a step, 4096 steps, 894 us, -, [] band_planar_mitre::concave_mitres_beside_an_island_refuse_where_their_bands_reach_it {}
   most       216 us a step, 22 steps, 4.76 ms, -, [] self_intersection_proves_injectivity::a_hole_a_millimetre_from_a_fillet_strip_is_embedded_in_every_pose {}
   longest    148 us a step, 49 steps, 7.27 ms, -, [] self_intersection_proves_injectivity::a_hole_a_millimetre_from_a_fillet_strip_is_embedded_in_every_pose {}
counter@spline_trim/side.rs:1101
   least     6.91 us a step, 10 steps, 69.1 us, -, [] self_intersection_proves_injectivity::a_closed_spine_reads_violated_top_against_bottom {}
   most       849 us a step, 4 steps, 3.4 ms, -, [] self_intersection_proves_injectivity::the_s_duct_walls_hold_against_themselves {}
   longest    557 us a step, 8 steps, 4.46 ms, -, [] self_intersection_proves_injectivity::a_370_degree_flat_ribbon_reads_violated {}
counter@edge_wedge.rs:1193
   least     2.96 us a step, 11 steps, 32.6 us, -, [] self_intersection_proves_injectivity::every_face_window_holds_its_boundary_in_every_frame {}
   most      2.18 ms a step, 10 steps, 21.8 ms, -, [] a_wall_against_itself_at_its_collapsed_side::a_lune_over_a_slab_is_embedded_beside_the_slabs_flat_wall_at_f64 {}
   longest   2.18 ms a step, 10 steps, 21.8 ms, -, [] a_wall_against_itself_at_its_collapsed_side::a_lune_over_a_slab_is_embedded_beside_the_slabs_flat_wall_at_f64 {}
WITNESS_CELLS
   least     13.8 us a step, 1 steps, 13.8 us, -, [Interval] self_intersection_proves_injectivity::a_cone_frustum_and_its_cavity_hold_at_both_scalars {}
   most      2.66 ms a step, 1 steps, 2.66 ms, -, [Interval] self_intersection_proves_injectivity::a_cone_cut_out_through_its_base_is_embedded_by_its_line_corner_at_the_rim {}
   longest   2.66 ms a step, 1 steps, 2.66 ms, -, [Interval] self_intersection_proves_injectivity::a_cone_cut_out_through_its_base_is_embedded_by_its_line_corner_at_the_rim {}
bisect@curve_face/composite/walk.rs:502
   least      386 ns a step, 180 steps, 69.5 us, -, [Piece<f64>] a_cross_drilled_rod_is_embedded::a_small_cross_drilled_rod_is_embedded_turned {'roots': 174}
   most       222 us a step, 1 steps, 222 us, -, [Piece<f64>] a_cut_loft_unites_again::a_point_on_a_cut_walls_carrier_reads_by_the_wall {'roots': 1}
   longest   2.04 us a step, 174 steps, 355 us, -, [Piece<f64>] a_cross_drilled_rod_is_embedded::a_small_cross_drilled_rod_is_embedded_turned {'roots': 174}
bisect@curve_face/spline_face.rs:1109
   least     69.8 us a step, 3 steps, 210 us, -, [(Cell, Cell)] a_pinned_lofts_wall_cut_at_its_rim_holds_its_volume::a_notch_and_a_window_in_a_pinned_corners_wall_hold_their_volumes {'roots': 1}
   most       806 us a step, 1 steps, 806 us, -, [(Cell, Cell)] a_rim_notch_in_a_lofted_wall_holds_its_volume::a_notch_in_a_loft_of_a_flat_arc_and_a_long_one_holds_its_volume {'roots': 1}
   longest    185 us a step, 70 steps, 12.9 ms, answer, [(Cell, Cell)] a_cut_loft_unites_again::a_cut_barrels_halves_hold_its_volume_and_their_union_refuses {'roots': 1}
bisect@curve_pair/beside.rs:123
   least     8.86 us a step, 57 steps, 505 us, -, [((Interval, Interval), [bool; 2])] band_closed_mixed_chain_shapes::rounded_outlines_at_their_limits_chamfer_whole {'roots': 1}
   most       268 us a step, 11 steps, 2.95 ms, -, [((Interval, Interval), [bool; 2])] band_closed_mixed_chain_shapes::rounded_outlines_at_their_limits_chamfer_whole {'roots': 1}
   longest    268 us a step, 11 steps, 2.95 ms, -, [((Interval, Interval), [bool; 2])] band_closed_mixed_chain_shapes::rounded_outlines_at_their_limits_chamfer_whole {'roots': 1}
bisect@chart_singularity.rs:1098
   least      124 ns a step, 64 steps, 7.94 us, -, [((f64, Point3<f64>, bool), (f64, Point3<f64>, bool), u32)] self_intersection_proves_injectivity::a_splits_section_is_one_ellipse_through_the_wall_and_one_or_two_arcs_through_a_cap {'roots': 64}
   most      2.99 us a step, 64 steps, 191 us, -, [((Interval, Point3<Interval>, bool), (Interval, Point3<Interval>, bool), u32)] self_intersection_proves_injectivity::a_cone_cut_out_through_its_base_is_embedded_by_its_line_corner_at_the_rim {'roots': 64}
   longest   2.99 us a step, 64 steps, 191 us, -, [((Interval, Point3<Interval>, bool), (Interval, Point3<Interval>, bool), u32)] self_intersection_proves_injectivity::a_cone_cut_out_through_its_base_is_embedded_by_its_line_corner_at_the_rim {'roots': 64}
bisect@curve_pair/beside.rs:258
   least      620 ns a step, 1 steps, 620 ns, -, [(Interval, Interval)] band_closed_mixed_chain_shapes::rounded_outlines_at_their_limits_chamfer_whole {'roots': 1}
   most        35 us a step, 1 steps, 35 us, answer, [(Interval, Interval)] band_closed_mixed_chain_shapes::rounded_outlines_at_their_limits_chamfer_whole {'roots': 1}
   longest   6.22 us a step, 50 steps, 311 us, answer, [(Interval, Interval)] band_closed_mixed_chain_shapes::rounded_outlines_at_their_limits_chamfer_whole {'roots': 1}
bisect@curve_pair/walk.rs:1666
   least      535 ns a step, 1 steps, 535 ns, -, [(Piece<f64>, Piece<f64>)] a_rim_notch_in_a_lofted_wall_holds_its_volume::a_notch_in_a_loft_of_two_half_circles_holds_its_volume {'roots': 1}
   most      36.6 us a step, 1 steps, 36.6 us, -, [(Piece<f64>, Piece<f64>)] shell_general_door::a_spline_capped_box_moves_every_chart_onto_its_closed_form {'roots': 1}
   longest   5.81 us a step, 107 steps, 622 us, -, [(Piece<Interval>, Piece<Interval>)] encl_curved_loft_shell::at_interval_the_prism_moves_by_the_shortcut_and_a_slanted_rim_refuses_by_name {'roots': 1}
quad@props/quad/rotational/torus_cover.rs:188
   least     42.9 ns a step, 384 steps, 16.5 us, floor, [] shell7_seam_corner::a_partial_two_arc_torus_hollows_to_its_measured_volume {}
   most       485 ns a step, 3136 steps, 1.52 ms, open, [] self_intersection_proves_injectivity::every_face_window_holds_its_boundary_in_every_frame {}
   longest    485 ns a step, 3136 steps, 1.52 ms, open, [] self_intersection_proves_injectivity::every_face_window_holds_its_boundary_in_every_frame {}
bisect@curve_pair/beside.rs:277
   least      410 ns a step, 1 steps, 410 ns, -, [(Interval, Interval)] band_closed_mixed_chain_shapes::rounded_outlines_at_their_limits_chamfer_whole {'roots': 1}
   most      6.56 us a step, 1 steps, 6.56 us, -, [(Interval, Interval)] band_closed_mixed_chain_shapes::rounded_outlines_at_their_limits_chamfer_whole {'roots': 1}
   longest   2.02 us a step, 55 steps, 111 us, answer, [(Interval, Interval)] band_closed_mixed_chain_shapes::rounded_outlines_at_their_limits_chamfer_whole {'roots': 1}
bisect@curve_pair/pose/window.rs:546
   least      274 ns a step, 1 steps, 274 ns, -, [(f64, f64)] a_wall_against_itself_at_its_collapsed_side::a_lune_turned_6_0_through_six_sections_is_embedded {'roots': 1}
   most      51.1 us a step, 1 steps, 51.1 us, -, [(Interval, Interval)] self_intersection_proves_injectivity::the_crossing_rods_booleans_are_embedded_in_every_pose_at_a_vertex_alone {'roots': 1}
   longest   51.1 us a step, 1 steps, 51.1 us, -, [(Interval, Interval)] self_intersection_proves_injectivity::the_crossing_rods_booleans_are_embedded_in_every_pose_at_a_vertex_alone {'roots': 1}
spline_incidence::CELL_VISITS
   least      371 ns a step, 16 steps, 5.94 us, -, [f64] offc_r1_probes::a_skinned_base_approx_face_earns_the_germ_pair_refusal {}
   most      3.09 us a step, 1 steps, 3.09 us, -, [f64] offc_r1_probes::the_twisted_reattach_threshold_is_where_it_was_measured {}
   longest   1.15 us a step, 185 steps, 213 us, -, [f64] offc_r1_probes::the_twisted_reattach_threshold_is_where_it_was_measured {}
PAIR_VISITS
   least      385 ns a step, 7 steps, 2.7 us, -, [] shell_general_door::a_spline_capped_box_shells_sealed_and_open {}
   most      3.91 us a step, 7 steps, 27.4 us, -, [] shell_general_door::a_spline_capped_box_shells_sealed_and_open {}
   longest    867 ns a step, 391 steps, 339 us, -, [] a_pinned_lofts_wall_cut_at_its_rim_holds_its_volume::a_notch_and_a_window_in_a_pinned_corners_wall_hold_their_volumes {}
bisect@pair_section/ruling.rs:3453
   least     4.09 us a step, 96 steps, 393 us, -, [(f64, f64, u32)] a_cross_drilled_rod_is_embedded::a_small_cross_drilled_rod_is_embedded_turned {'roots': 64}
   most       6.6 us a step, 96 steps, 634 us, -, [(f64, f64, u32)] a_cross_drilled_rod_is_embedded::a_small_cross_drilled_rod_is_embedded_turned {'roots': 64}
   longest    6.6 us a step, 96 steps, 634 us, -, [(f64, f64, u32)] a_cross_drilled_rod_is_embedded::a_small_cross_drilled_rod_is_embedded_turned {'roots': 64}
ARC_SPLIT_BUDGET
   least      253 ns a step, 55 steps, 13.9 us, -, [] shell_general_door::a_spline_capped_box_shells_sealed_and_open {}
   most      1.01 us a step, 3 steps, 3.04 us, -, [] shell_general_door::a_spline_capped_box_shells_sealed_and_open {}
   longest    927 ns a step, 55 steps, 51 us, -, [] shell_general_door::a_spline_capped_box_shells_sealed_and_open {}
bisect@curve_pair/beside.rs:345
   least     5.28 us a step, 1 steps, 5.28 us, -, [(Interval, Interval)] band_closed_mixed_chain_shapes::rounded_outlines_at_their_limits_chamfer_whole {'roots': 1}
   most        24 us a step, 1 steps, 24 us, -, [(Interval, Interval)] band_closed_mixed_chain_shapes::rounded_outlines_at_their_limits_chamfer_whole {'roots': 1}
   longest     24 us a step, 1 steps, 24 us, -, [(Interval, Interval)] band_closed_mixed_chain_shapes::rounded_outlines_at_their_limits_chamfer_whole {'roots': 1}
bisect@intersect/section_bounds.rs:725
   least     2.68 us a step, 8 steps, 21.4 us, -, [(Vec<Vec3<Interval>>, Vec<Interval>)] shell7_seam_corner::a_three_quarter_turn_cone_frustum_hollows {'roots': 8}
   most        19 us a step, 1 steps, 19 us, answer, [(Vec<Vec3<Interval>>, Vec<Interval>)] a_cross_drilled_rod_is_embedded::a_small_cross_drilled_rod_is_embedded_turned {'roots': 8}
   longest   3.64 us a step, 8 steps, 29.1 us, -, [(Vec<Vec3<Interval>>, Vec<Interval>)] shell7_seam_corner::a_three_quarter_turn_cone_frustum_hollows {'roots': 8}
counter@pair_section/ruling.rs:2103
   least      341 ns a step, 96 steps, 32.8 us, -, [] a_cross_drilled_rod_is_embedded::a_small_cross_drilled_rod_is_embedded_turned {}
   most      1.43 us a step, 96 steps, 137 us, -, [] a_cross_drilled_rod_is_embedded::a_small_cross_drilled_rod_is_embedded_turned {}
   longest   1.43 us a step, 96 steps, 137 us, -, [] a_cross_drilled_rod_is_embedded::a_small_cross_drilled_rod_is_embedded_turned {}
bisect@ssi/four.rs:568
   least     93.3 ns a step, 1 steps, 93.3 ns, answer, [Box4] encl_curved_loft_shell::shelling_the_curved_loft_builds_or_refuses_at_a_walls_fit {'roots': 1}
   most       927 ns a step, 1 steps, 927 ns, answer, [Box4] encl_curved_loft_shell::shelling_the_curved_loft_builds_or_refuses_at_a_walls_fit {'roots': 1}
   longest    927 ns a step, 1 steps, 927 ns, answer, [Box4] encl_curved_loft_shell::shelling_the_curved_loft_builds_or_refuses_at_a_walls_fit {'roots': 1}
CHAIN_VISITS
   least     35.2 ns a step, 9 steps, 317 ns, -, [] self_intersection_proves_injectivity::a_revolved_ball_holds_and_its_lunes_are_read_in_their_own_windows {}
   most       297 ns a step, 6 steps, 1.78 us, -, [] self_intersection_proves_injectivity::large_turned_balls_are_read_at_their_own_radius {}
   longest    297 ns a step, 6 steps, 1.78 us, -, [] self_intersection_proves_injectivity::large_turned_balls_are_read_at_their_own_radius {}
bisect@spline_arc.rs:119
   least     1.03 us a step, 1 steps, 1.03 us, answer, [Piece] shell7_seam_corner::a_three_quarter_turn_cone_frustum_hollows {'roots': 1}
   most      1.56 us a step, 1 steps, 1.56 us, answer, [Piece] shell7_seam_corner::a_three_quarter_turn_cone_frustum_hollows {'roots': 1}
   longest   1.56 us a step, 1 steps, 1.56 us, answer, [Piece] shell7_seam_corner::a_three_quarter_turn_cone_frustum_hollows {'roots': 1}
questions that charged nothing, of caps that no question above was charged to:
   counter@chart_singularity.rs:1091: 2130, 97.5 ms
   counter@ssi/certify.rs:2200: 82, 2.64 ms
   counter@pair_section/spline_implicit/cells.rs:927: 272, 833 us
   counter@blend/reach.rs:2915: 24, 17.4 us
