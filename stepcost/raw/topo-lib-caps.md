| cap | size | questions (weighed) | reached | total | most spent | a step p10 | p50 | p90 | most | p90/p10 | most/p10 | whole cap p50, p90 | inner counted | ended with nothing charged |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| embedding | 65536 | 942 | 8 | 408 s | 65536 | 60.6 us | 169 us | 1.88 ms | 144 ms | 31.1 | 2.37e+03 | 11.1 s, 124 s | 100% | 0, 0 ns |
| … 256 and more | | 146 | | | | 90.9 us | 159 us | 431 us | 862 us | 4.74 | 9.48 | 10.4 s, 28.2 s | | |
| embedding.walk | 65536 | 942 | 0 | 403 s | 65536 | 33 us | 115 us | 1.28 ms | 144 ms | 38.8 | 4.36e+03 | 7.53 s, 83.9 s | 2% | 0, 0 ns |
| … 256 and more | | 146 | | | | 81.8 us | 143 us | 348 us | 793 us | 4.25 | 9.69 | 9.36 s, 22.8 s | | |
| WITNESS_CELLS | 4096 | 2061 | 0 | 70.2 s | 4096 | 52.1 us | 74.5 us | 116 us | 344 us | 2.22 | 6.61 | 305 ms, 475 ms | 34% | 0, 0 ns |
| … 16 and more | | 197 | | | | 48 us | 159 us | 273 us | 344 us | 5.68 | 7.17 | 650 ms, 1.12 s | | |
| bisect@curve_face/composite/walk.rs:502 | 4098 | 431068 | 0 | 33.1 s | 2398 | 1.89 us | 20.8 us | 67.7 us | 1.26 ms | 35.8 | 667 | 85.2 ms, 277 ms | 0% | 0, 0 ns |
| … 16 and more | | 11563 | | | | 497 ns | 1.09 us | 6.64 us | 49.2 us | 13.4 | 99 | 4.45 ms, 27.2 ms | | |
| bisect@ssi/one_arc.rs:1436 | 4096 | 695392 | 0 | 29.1 s | 179 | 1.42 us | 5.79 us | 19.4 us | 598 us | 13.6 | 421 | 23.7 ms, 79.5 ms | 0% | 0, 0 ns |
| … 16 and more | | 12774 | | | | 3.41 us | 6.77 us | 11.9 us | 36.6 us | 3.48 | 10.7 | 27.7 ms, 48.7 ms | | |
| by_feet | 2048 | 326109 | 0 | 26.7 s | 1713 | 22 us | 71.2 us | 113 us | 2.68 ms | 5.14 | 122 | 146 ms, 232 ms | 9% | 0, 0 ns |
| … 8 and more | | 524 | | | | 13.8 us | 72.9 us | 478 us | 2.68 ms | 34.7 | 195 | 149 ms, 979 ms | | |
| counter@pair_section/ruling.rs:2103 | 32769 | 387 | 8 | 17.9 s | 35733 | 1.14 us | 2.03 us | 7.88 us | 985 us | 6.88 | 861 | 66.6 ms, 258 ms | 0% | 0, 0 ns |
| … 128 and more | | 185 | | | | 1.52 us | 2.22 us | 50.5 us | 985 us | 33.2 | 648 | 72.7 ms, 1.66 s | | |
| counter@ssi/certify.rs:1339 | 4096 | 2018 | 0 | 12.8 s | 1886 | 117 ns | 355 ns | 86.6 us | 166 us | 742 | 1.42e+03 | 1.45 ms, 355 ms | 0% | 7732, 7.86 s |
| bisect@ssi/exhaust.rs:920 | 200000 | 173 | 1 | 7.69 s | 200000 | 809 ns | 4.32 us | 277 us | 2.28 ms | 342 | 2.82e+03 | 864 ms, 55.4 s | 0% | 0, 0 ns |
| … 781 and more | | 64 | | | | 2.45 us | 5.68 us | 66 us | 267 us | 26.9 | 109 | 1.14 s, 13.2 s | | |
| bisect@curves/on_carrier.rs:1057 | 4096 | 1603088 | 4409 | 7.36 s | 4096 | 608 ns | 861 ns | 1.34 us | 667 us | 2.2 | 1.1e+03 | 3.53 ms, 5.48 ms | 0% | 0, 0 ns |
| … 16 and more | | 26634 | | | | 141 ns | 211 ns | 1.82 us | 5.78 us | 12.9 | 41 | 865 us, 7.44 ms | | |
| bisect@pieced_arc.rs:136 | 4097 | 376024 | 0 | 6.61 s | 2398 | 1.02 us | 1.24 us | 3.21 us | 471 us | 3.13 | 460 | 5.07 ms, 13.1 ms | 0% | 0, 0 ns |
| … 16 and more | | 39972 | | | | 1.01 us | 1.17 us | 9.45 us | 48.4 us | 9.35 | 47.9 | 4.77 ms, 38.7 ms | | |
| offset_fit | 16384 | 5 | 1 | 6.56 s | 10312 | 27.3 us | 41 us | 419 us | 419 us | 15.3 | 15.3 | 671 ms, 6.87 s | 0% | 0, 0 ns |
| bisect@boolean/carrier_touch.rs:332 | 4097 | 11568 | 37 | 5.84 s | 4097 | 86.7 ns | 149 ns | 20.8 us | 2.22 ms | 240 | 2.56e+04 | 609 us, 85.3 ms | 0% | 0, 0 ns |
| … 16 and more | | 816 | | | | 5.87 us | 16.8 us | 58.1 us | 492 us | 9.89 | 83.7 | 69 ms, 238 ms | | |
| head_to | 4096 | 369 | 0 | 5.61 s | 63 | 33.3 us | 182 us | 2.27 ms | 5.83 ms | 68.3 | 175 | 747 ms, 9.31 s | 6% | 11953, 274 ms |
| … 16 and more | | 96 | | | | 96.1 us | 1.61 ms | 4.34 ms | 5.83 ms | 45.2 | 60.6 | 6.61 s, 17.8 s | | |
| line_patch::CELL_VISITS | 16384 | 679 | 0 | 5.22 s | 535 | 5.03 us | 7.91 ms | 10.3 ms | 29.5 ms | 2.04e+03 | 5.85e+03 | 130 s, 168 s | 0% | 0, 0 ns |
| … 64 and more | | 6 | | | | 100 us | 120 us | 176 us | 182 us | 1.76 | 1.82 | 1.96 s, 2.89 s | | |
| bisect@ssi/four.rs:1132 | 16376 | 63 | 0 | 4.75 s | 4736 | 586 us | 681 us | 953 us | 1.51 ms | 1.63 | 2.57 | 11.2 s, 15.6 s | 0% | 0, 0 ns |
| bisect@half_angle.rs:1553 | 4112 | 114550 | 0 | 4.71 s | 146 | 645 ns | 842 ns | 11.1 us | 119 us | 17.2 | 185 | 3.46 ms, 45.5 ms | 0% | 0, 0 ns |
| … 16 and more | | 27706 | | | | 541 ns | 673 ns | 3.57 us | 119 us | 6.6 | 220 | 2.77 ms, 14.7 ms | | |
| END_READINGS | 1024 | 289320 | 0 | 4.5 s | 1024 | 1.25 us | 1.47 us | 2.53 us | 254 us | 2.02 | 203 | 1.51 ms, 2.59 ms | 0% | 0, 0 ns |
| … 8 and more | | 84748 | | | | 1.3 us | 1.7 us | 2.77 us | 138 us | 2.14 | 107 | 1.74 ms, 2.84 ms | | |
| bisect@curve_pair/beside.rs:123 | 4097 | 270 | 0 | 3.63 s | 201 | 13.2 us | 78.3 us | 379 us | 197 ms | 28.7 | 1.49e+04 | 321 ms, 1.55 s | 99% | 0, 0 ns |
| … 16 and more | | 224 | | | | 24.8 us | 76.9 us | 379 us | 461 us | 15.3 | 18.6 | 315 ms, 1.55 s | | |
| bracket.walk | 4096 | 254 | 10 | 3.52 s | 4096 | 16.3 us | 105 us | 330 us | 556 us | 20.2 | 34.1 | 431 ms, 1.35 s | 1% | 0, 0 ns |
| … 16 and more | | 147 | | | | 21.8 us | 132 us | 373 us | 556 us | 17.1 | 25.5 | 541 ms, 1.53 s | | |
| counter@spline_trim/side.rs:1101 | 65536 | 514 | 0 | 3.01 s | 146 | 8.9 us | 114 us | 856 us | 131 ms | 96.2 | 1.47e+04 | 7.46 s, 56.1 s | 0% | 734, 14 s |
| part_to_face | 4096 | 65 | 0 | 2.91 s | 1033 | 161 us | 405 us | 1.33 ms | 2.73 ms | 8.22 | 16.9 | 1.66 s, 5.43 s | 0% | 32, 14.2 us |
| … 16 and more | | 34 | | | | 119 us | 340 us | 1.15 ms | 1.19 ms | 9.66 | 9.98 | 1.39 s, 4.72 s | | |
| NEAR_CUTS | 64 | 30036 | 0 | 2.72 s | 65 | 44.8 ns | 93.3 ns | 11.3 us | 204 us | 254 | 4.56e+03 | 5.97 us, 726 us | 0% | 0, 0 ns |
| … 8 and more | | 5261 | | | | 3.84 us | 11.1 us | 23.9 us | 204 us | 6.22 | 53.2 | 710 us, 1.53 ms | | |
| bisect@curve_pair/beside.rs:258 | 4097 | 48763 | 0 | 2.13 s | 74 | 341 ns | 819 ns | 4.68 us | 72.5 us | 13.7 | 212 | 3.35 ms, 19.2 ms | 0% | 0, 0 ns |
| … 16 and more | | 34790 | | | | 337 ns | 847 ns | 4.49 us | 72.5 us | 13.3 | 215 | 3.47 ms, 18.4 ms | | |
| bisect@ssi/four.rs:452 | 4096 | 510 | 0 | 1.63 s | 163 | 55.4 us | 86 us | 439 us | 1.69 ms | 7.93 | 30.5 | 352 ms, 1.8 s | 0% | 0, 0 ns |
| … 16 and more | | 66 | | | | 331 us | 439 us | 538 us | 1.69 ms | 1.63 | 5.1 | 1.8 s, 2.2 s | | |
| PAIR_VISITS | 65536 | 339 | 0 | 1.63 s | 65537 | 218 ns | 823 ns | 1.77 us | 4.88 us | 8.15 | 22.4 | 53.9 ms, 116 ms | 0% | 0, 0 ns |
| … 256 and more | | 216 | | | | 783 ns | 1.39 us | 2.04 us | 4.88 us | 2.6 | 6.23 | 91 ms, 133 ms | | |
| counter@carrier_image.rs:1135 | 24 | 31 | 0 | 1.5 s | 15 | 2.05 ms | 26.5 ms | 52.8 ms | 67.1 ms | 25.7 | 32.7 | 637 ms, 1.27 s | 100% | 239, 1.67 s |
| counter@carrier_image.rs:1136 | 4096 | 31 | 0 | 1.5 s | 570 | 70.8 us | 518 us | 2.13 ms | 2.89 ms | 30.1 | 40.9 | 2.12 s, 8.72 s | 0% | 239, 1.67 s |
| … 16 and more | | 29 | | | | 70.5 us | 486 us | 1.43 ms | 2.67 ms | 20.3 | 37.9 | 1.99 s, 5.87 s | | |
| quad@props/quad/trimmed.rs:3513 | none | 21 | 0 | 1.45 s | 612000 | 2.54 ns | 240 ns | 273 ns | 283 ns | 107 | 111 | 0 ns, 0 ns | 0% | 0, 0 ns |
| bisect@curve_pair/beside.rs:277 | 4097 | 46029 | 0 | 1.43 s | 85 | 219 ns | 389 ns | 1.32 us | 23.8 us | 6.03 | 109 | 1.59 ms, 5.42 ms | 0% | 0, 0 ns |
| … 16 and more | | 43441 | | | | 224 ns | 389 ns | 1.32 us | 6.37 us | 5.89 | 28.4 | 1.59 ms, 5.41 ms | | |
| boundary_run | 1024 | 8376 | 0 | 1.38 s | 106 | 10.2 us | 12.7 us | 14.6 us | 92.2 us | 1.44 | 9.05 | 13 ms, 15 ms | 0% | 346605, 62.2 ms |
| … 8 and more | | 8150 | | | | 10.2 us | 12.6 us | 14.5 us | 92.2 us | 1.42 | 9.01 | 13 ms, 14.9 ms | | |
| bisect@curve_pair/beside.rs:345 | 4097 | 68 | 8 | 1.31 s | 4097 | 5.04 us | 17.4 us | 86.4 us | 192 us | 17.1 | 38 | 71.1 ms, 354 ms | 97% | 0, 0 ns |
| … 16 and more | | 12 | | | | 8.38 us | 46.7 us | 71.5 us | 73 us | 8.54 | 8.71 | 191 ms, 293 ms | | |
| bisect@curve_pair/walk.rs:1666 | 4097 | 16311 | 12 | 665 ms | 4097 | 575 ns | 896 ns | 1.38 us | 43.8 us | 2.41 | 76.2 | 3.67 ms, 5.67 ms | 0% | 0, 0 ns |
| … 16 and more | | 1855 | | | | 799 ns | 1.12 us | 1.6 us | 24.7 us | 2 | 30.9 | 4.61 ms, 6.56 ms | | |
| bisect@ssi/one_arc.rs:276 | 4096 | 2304 | 0 | 577 ms | 21 | 74.6 us | 150 us | 335 us | 2.19 ms | 4.49 | 29.4 | 615 ms, 1.37 s | 0% | 0, 0 ns |
| … 16 and more | | 13 | | | | 139 us | 148 us | 158 us | 161 us | 1.14 | 1.16 | 604 ms, 649 ms | | |
| MOST_PAIRS | 4096 | 16 | 8 | 566 ms | 4097 | 10.9 us | 17.1 us | 20.4 us | 32.1 us | 1.87 | 2.93 | 70.1 ms, 83.7 ms | 0% | 0, 0 ns |
| trim_run | 1024 | 1956 | 0 | 510 ms | 64 | 10.8 us | 12.9 us | 15.3 us | 91.3 us | 1.42 | 8.47 | 13.2 ms, 15.7 ms | 0% | 324237, 112 ms |
| … 8 and more | | 1815 | | | | 10.7 us | 12.9 us | 15.2 us | 91.3 us | 1.42 | 8.5 | 13.2 ms, 15.6 ms | | |
| copy_misses | none | 127817 | 0 | 503 ms | 64 | 53.4 ns | 57.3 ns | 68.1 ns | 20.9 us | 1.27 | 391 | 0 ns, 0 ns | 0% | 0, 0 ns |
| volume.reading | none | 17 | 0 | 489 ms | 772398 | 161 ns | 2.15 us | 5.33 us | 6.22 us | 33 | 38.6 | 0 ns, 0 ns | 94% | 4490, 1.45 s |
| counter@pair_section/gap.rs:742 | 16384 | 3073 | 12 | 464 ms | 16384 | 462 ns | 1.12 us | 2.15 us | 240 us | 4.67 | 521 | 18.4 ms, 35.3 ms | 100% | 0, 0 ns |
| … 64 and more | | 917 | | | | 869 ns | 1.51 us | 2.2 us | 30.1 us | 2.53 | 34.7 | 24.7 ms, 36 ms | | |
| bisect@pair_section/gap.rs:749 | 32800 | 3073 | 0 | 462 ms | 16384 | 454 ns | 1.11 us | 2.12 us | 240 us | 4.67 | 529 | 36.3 ms, 69.5 ms | 0% | 0, 0 ns |
| … 128 and more | | 339 | | | | 701 ns | 1.08 us | 1.7 us | 3.07 us | 2.43 | 4.38 | 35.5 ms, 55.9 ms | | |
| bisect@curve_face/spline_face.rs:1109 | 4097 | 6 | 0 | 448 ms | 521 | 280 us | 356 us | 400 us | 401 us | 1.43 | 1.43 | 1.46 s, 1.64 s | 0% | 0, 0 ns |
| clearance_bound | 2 | 72 | 34 | 412 ms | 128 | 31.1 us | 532 us | 4.29 ms | 5.47 ms | 138 | 176 | 1.06 ms, 8.57 ms | 100% | 42, 36.5 ms |
| bound.walk | 2 | 72 | 34 | 411 ms | 128 | 29 us | 528 us | 4.28 ms | 5.46 ms | 148 | 188 | 1.06 ms, 8.56 ms | 0% | 42, 36.3 ms |
| WITHIN | 4096 | 147 | 143 | 243 ms | 97 | 9.13 us | 22.7 us | 25.4 us | 27 us | 2.78 | 2.96 | 92.8 ms, 104 ms | 0% | 1565, 165 ms |
| … 16 and more | | 143 | | | | 9.11 us | 22.7 us | 25.4 us | 27 us | 2.79 | 2.97 | 93 ms, 104 ms | | |
| bisect@pieced_arc.rs:206 | 4099 | 8836 | 0 | 241 ms | 104 | 1.15 us | 1.63 us | 20 us | 90.7 us | 17.5 | 79.2 | 6.7 ms, 82.1 ms | 0% | 0, 0 ns |
| … 16 and more | | 44 | | | | 1.13 us | 1.36 us | 25 us | 32.3 us | 22 | 28.4 | 5.56 ms, 102 ms | | |
| WITNESS_CELL_CAP | 4096 | 724 | 0 | 225 ms | 53 | 2.6 us | 4.16 us | 148 us | 775 us | 57 | 298 | 17 ms, 607 ms | 0% | 0, 0 ns |
| … 16 and more | | 34 | | | | 2.46 us | 6.27 us | 336 us | 614 us | 136 | 249 | 25.7 ms, 1.38 s | | |
| bisect@curve_face/carrier_distance.rs:1250 | 64 | 898878 | 0 | 193 ms | 32 | 82.9 ns | 110 ns | 190 ns | 91.1 us | 2.3 | 1.1e+03 | 7.01 us, 12.2 us | 0% | 0, 0 ns |
| … 8 and more | | 1382 | | | | 77.7 ns | 96.9 ns | 1.28 us | 8.2 us | 16.5 | 106 | 6.2 us, 82.1 us | | |
| BALL_VISITS | 1024 | 29 | 0 | 138 ms | 100 | 19.5 us | 41.6 us | 102 us | 1.09 ms | 5.21 | 55.8 | 42.6 ms, 104 ms | 0% | 0, 0 ns |
| … 8 and more | | 24 | | | | 19.9 us | 38 us | 104 us | 1.09 ms | 5.22 | 54.7 | 38.9 ms, 106 ms | | |
| bisect@pcurve_cache/projected.rs:2811 | 2097151 | 5164 | 0 | 64.8 ms | 31 | 946 ns | 9.98 us | 34.3 us | 205 us | 36.3 | 217 | 20.9 s, 71.9 s | 0% | 0, 0 ns |
| bisect@pair_section/ruling.rs:3453 | 524352 | 26 | 0 | 40.1 ms | 4466 | 3.34 us | 4.75 us | 6.51 us | 7.62 us | 1.95 | 2.28 | 2.49 s, 3.41 s | 0% | 0, 0 ns |
| bisect@spline_arc.rs:119 | 4098 | 25635 | 0 | 38.6 ms | 3 | 961 ns | 1.12 us | 1.96 us | 64.8 us | 2.04 | 67.4 | 4.59 ms, 8.04 ms | 0% | 0, 0 ns |
| quad@props/quad/rotational.rs:2415 | 64000000 | 140 | 0 | 37.5 ms | 7192 | 572 ns | 750 ns | 1.31 us | 1.96 us | 2.29 | 3.42 | 48 s, 84 s | 0% | 0, 0 ns |
| quad@props/quad/run.rs:788 | 1073741824 | 2 | 0 | 19.5 ms | 3712 | 2.6 us | 2.63 us | 2.66 us | 2.66 us | 1.03 | 1.03 | 2.83e+03 s, 2.86e+03 s | 0% | 0, 0 ns |
| bisect@intersect/section_bounds.rs:725 | 4104 | 346 | 0 | 5.3 ms | 8 | 1.13 us | 1.75 us | 2.64 us | 12.1 us | 2.35 | 10.8 | 7.19 ms, 10.8 ms | 0% | 0, 0 ns |
| quad@props/spiric.rs:635 | none | 4 | 4 | 4.82 ms | 7440 | 305 ns | 311 ns | 405 ns | 405 ns | 1.33 | 1.33 | 0 ns, 0 ns | 0% | 0, 0 ns |
| bisect@ssi/four.rs:568 | 513 | 3539 | 0 | 2.25 ms | 9 | 36.2 ns | 125 ns | 260 ns | 12.4 us | 7.17 | 344 | 64 us, 133 us | 0% | 0, 0 ns |
| … 8 and more | | 7 | | | | 66.8 ns | 89.8 ns | 101 ns | 103 ns | 1.51 | 1.54 | 46.1 us, 51.8 us | | |
| quad@props/quad/rotational.rs:2180 | none | 14 | 14 | 1.62 ms | 288 | 553 ns | 763 ns | 1.2 us | 1.33 us | 2.16 | 2.4 | 0 ns, 0 ns | 0% | 0, 0 ns |
| counter@edge_wedge.rs:1193 | 64 | 8 | 0 | 789 us | 47 | 3.28 us | 4.07 us | 54.3 us | 68 us | 16.6 | 20.7 | 261 us, 3.48 ms | 0% | 2160, 79.3 ms |
| bisect@chart_singularity.rs:1098 | 32832 | 20 | 0 | 439 us | 64 | 223 ns | 246 ns | 745 ns | 868 ns | 3.34 | 3.89 | 8.09 ms, 24.5 ms | 0% | 0, 0 ns |
| spline_incidence::CELL_VISITS | 4096 | 46 | 0 | 339 us | 57 | 638 ns | 675 ns | 1.1 us | 5.53 us | 1.72 | 8.66 | 2.77 ms, 4.49 ms | 0% | 0, 0 ns |

embedding
   least     5.61 us a step, 2 steps, 11.2 us, holds, [Interval] revolved_notch_bodies::at_interval::rows::the_revolved_notch_is_embedded_across_its_convex_corners_arc_in_every_pose {'faces': 2, 'curved': 1, 'spline': 0, 'controls': 0, 'candidates': 2, 'splits': 0}
   most       144 ms a step, 3 steps, 432 ms, refused, [Interval] revolved_notch_bodies::at_interval::rows::a_notch_whose_rim_stands_inside_the_band_over_its_plate_is_refused_in_every_pose {'faces': 2, 'curved': 0, 'spline': 0, 'controls': 0, 'candidates': 3, 'splits': 0}
   longest    491 us a step, 65536 steps, 32.2 s, refused, [f64] tongue_rows::at_f64::rows::a_dip_no_deeper_than_the_band_is_never_told_it_crosses {'faces': 2, 'curved': 0, 'spline': 0, 'controls': 0, 'candidates': 3, 'splits': 65533}
embedding.walk
   least     57.6 ns a step, 2 steps, 115 ns, -, [f64] revolved_notch_bodies::at_f64::rows::the_revolved_notch_is_embedded_across_its_convex_corners_arc_in_every_pose {'visited': 0, 'deepest': 0}
   most       144 ms a step, 3 steps, 432 ms, found, [Interval] revolved_notch_bodies::at_interval::rows::a_notch_whose_rim_stands_inside_the_band_over_its_plate_is_refused_in_every_pose {'visited': 1, 'deepest': 0}
   longest    491 us a step, 65536 steps, 32.2 s, found, [f64] tongue_rows::at_f64::rows::a_dip_no_deeper_than_the_band_is_never_told_it_crosses {'visited': 112722, 'deepest': 55}
WITNESS_CELLS
   least     32.1 us a step, 1 steps, 32.1 us, -, [Interval] near_run_bodies::cap_rows::the_cap_scan_clears_past_the_band_on_every_chart_free_of_the_count {}
   most       344 us a step, 1024 steps, 353 ms, -, [Interval] near_run_bodies::cap_rows::the_cap_scan_clears_past_the_band_on_every_chart_free_of_the_count {}
   longest    282 us a step, 4096 steps, 1.16 s, -, [Interval] near_run_bodies::cap_rows::the_cap_scan_clears_past_the_band_on_every_chart_free_of_the_count {}
bisect@curve_face/composite/walk.rs:502
   least      214 ns a step, 1 steps, 214 ns, -, [Piece<f64>] ruled_region::ruled_region_rows::an_edge_cleared_by_its_cover_is_one_the_leg_does_not_meet {'roots': 1}
   most      1.26 ms a step, 2 steps, 2.52 ms, -, [Piece<Interval>] sphere_region::sphere_stand_rows::beside_a_spline_no_path_reads_a_wrong_side {'roots': 2}
   longest   7.88 us a step, 666 steps, 5.25 ms, -, [Piece<f64>] boolean::slit::marched_rider::a_marched_edge_reads_off_a_crossed_surface_and_never_off_its_own {'roots': 666}
bisect@ssi/one_arc.rs:1436
   least      126 ns a step, 1 steps, 126 ns, -, [(Box3, usize)] boolean::slit::marched_rider::a_marched_edge_reads_off_a_crossed_surface_and_never_off_its_own {'roots': 1}
   most       598 us a step, 1 steps, 598 us, -, [(Box3, usize)] boolean::section_cert::section_cert_rows::a_general_torus_pose_is_read_from_its_march {'roots': 1}
   longest   8.14 us a step, 169 steps, 1.38 ms, -, [(Box3, usize)] boolean::section_cert::section_cert_rows::a_general_torus_pose_is_read_from_its_march {'roots': 1}
by_feet
   least     1.74 us a step, 1 steps, 1.74 us, answer, [Interval] clearance::part_distance::feet_rows::a_part_that_comes_down_over_the_face_is_not_cleared_by_where_it_began {'k': 0}
   most      2.68 ms a step, 23 steps, 61.6 ms, answer, [Interval] lens_cut_short::at_f64::rows::a_lens_cut_short_past_the_band_is_embedded {'k': 1}
   longest    281 us a step, 1713 steps, 482 ms, answer, [Interval] clearance::part_distance::feet_rows::a_part_over_the_face_is_read_to_its_end_at_one_price {'k': 4}
counter@pair_section/ruling.rs:2103
   least      276 ns a step, 96 steps, 26.5 us, -, [] replace_face::pose_reach_rows::an_edge_on_a_marched_section_continues_on_the_moved_one {}
   most       985 us a step, 6128 steps, 6.04 s, -, [] boolean::section_cert::cone_pair_search::the_general_pose_cone_rows_agree_with_the_traced_section {}
   longest    985 us a step, 6128 steps, 6.04 s, -, [] boolean::section_cert::cone_pair_search::the_general_pose_cone_rows_agree_with_the_traced_section {}
counter@ssi/certify.rs:1339
   least     92.1 ns a step, 655 steps, 60.3 us, -, [] one_record::rows::refusal_side::an_edge_the_certificates_reader_cannot_decide_refuses_as_a_limit {}
   most       166 us a step, 17 steps, 2.82 ms, -, [] one_record::rows::refusal_side::an_edge_the_certificates_reader_cannot_decide_refuses_as_a_limit {}
   longest    143 us a step, 761 steps, 109 ms, -, [] boolean::edge_join::spline_face::a_vertex_on_a_smooth_seam_of_the_wall_joins {}
bisect@ssi/exhaust.rs:920
   least      187 ns a step, 1 steps, 187 ns, -, [(ParamSpan, u32)] boolean::section_cert::section_cert_rows::a_cone_over_a_bump_meets_it_in_one_loop_about_its_axis {'roots': 1}
   most      2.28 ms a step, 39 steps, 89 ms, -, [(UvRect, u32)] boolean::section_cert::section_cert_rows::a_cone_over_a_bump_meets_it_in_one_loop_about_its_axis {'roots': 1}
   longest   4.32 us a step, 200000 steps, 864 ms, cap, [(Box3, u32)] ring_path::spline_fuzz::random_torus_sections {'roots': 1}
bisect@curves/on_carrier.rs:1057
   least     84.2 ns a step, 35 steps, 2.95 us, -, [(f64, f64)] boolean::overlap_touch_rows::a_touch_beside_an_unread_windows_end_is_no_witness_over_the_grid {'roots': 1}
   most       667 us a step, 1 steps, 667 us, answer, [(Interval, Interval)] near_run_bodies::cap_rows::a_cap_past_the_band_clears_and_one_within_it_refuses_on_three_charts {'roots': 1}
   longest    726 ns a step, 4096 steps, 2.98 ms, cap, [(f64, f64)] splitting::section_loops::far_clear_rows::a_segment_clears_a_far_centred_conic_only_where_it_is_clear {'roots': 1}
bisect@pieced_arc.rs:136
   least     64.8 ns a step, 1 steps, 64.8 ns, -, [Piece<f64>] torus_region::off_leg_rows::faces_cut_by_a_plane_read_no_wrong_side {'roots': 1}
   most       471 us a step, 4 steps, 1.88 ms, -, [Piece] sphere_region::tests::faces_of_circle_and_spline_arcs_read_no_wrong_side {'roots': 4}
   longest   38.4 us a step, 113 steps, 4.34 ms, -, [Piece] spline_arc::tests::the_band_is_never_read_off_at_interval {'roots': 3}
offset_fit
   least     27.3 us a step, 16 steps, 437 us, answer, [f64] replace_face::offset_fit_door_rows::the_f64_door_mints_the_free_function_s_surface {'peak_cap': 2304, 'rounds': 1, 'peak': 16}
   most       419 us a step, 10312 steps, 4.32 s, answer, [f64] validate::offset_fit_door_rows::a_face_fitted_at_a_larger_factor_is_certified_with_none {'peak_cap': 4608, 'rounds': 12, 'peak': 3735}
   longest    419 us a step, 10312 steps, 4.32 s, answer, [f64] validate::offset_fit_door_rows::a_face_fitted_at_a_larger_factor_is_certified_with_none {'peak_cap': 4608, 'rounds': 12, 'peak': 3735}
bisect@boolean/carrier_touch.rs:332
   least     69.5 ns a step, 1 steps, 69.5 ns, -, [(f64, f64)] boolean::face_reading::window_question_rows::a_held_window_records_what_every_member_records {'roots': 1}
   most      2.22 ms a step, 1 steps, 2.22 ms, -, [(Interval, Interval)] boolean::face_reading::window_question_rows::a_held_window_records_what_every_member_records {'roots': 1}
   longest   65.5 us a step, 4097 steps, 269 ms, cap, [(Interval, Interval)] boolean::face_reading::window_question_rows::a_held_window_records_what_every_member_records {'roots': 1}
head_to
   least     16.7 us a step, 5 steps, 83.5 us, -, [Interval] revolved_notch_bodies::at_f64::rows::a_notch_whose_rim_stands_inside_the_band_over_its_plate_is_refused_in_every_pose {'k': 0}
   most      5.83 ms a step, 31 steps, 181 ms, -, [Interval] clearance::part_distance::path_rows::a_head_from_a_point_side_ends_at_its_leave_beside_any_cell {'k': 6}
   longest   5.83 ms a step, 31 steps, 181 ms, -, [Interval] clearance::part_distance::path_rows::a_head_from_a_point_side_ends_at_its_leave_beside_any_cell {'k': 6}
line_patch::CELL_VISITS
   least      753 ns a step, 1 steps, 753 ns, -, [f64] validate::open_ladder_rows::a_box_by_a_spline_tops_trim_is_open_though_every_member_passes {}
   most      29.5 ms a step, 1 steps, 29.5 ms, -, [Interval] solid_contain::near_rows::a_point_near_a_spline_face_records_what_every_member_records {}
   longest    126 us a step, 535 steps, 67.2 ms, -, [f64] spline_trim::side::side_rows::a_bodys_face_reads_its_side_whatever_its_charts_knots {}
bisect@ssi/four.rs:1132
   least      332 us a step, 8 steps, 2.66 ms, -, [(f64, f64, u32)] boolean::section_cert::section_cert_spline_pair_rows::a_shared_rim_handed_in_clears_and_one_not_refuses {'roots': 8}
   most      1.51 ms a step, 11 steps, 16.6 ms, answer, [(f64, f64, u32)] boolean::section_cert::section_cert_spline_pair_rows::r1_a_branch_beside_a_shared_row_is_never_cleared {'roots': 8}
   longest    583 us a step, 4736 steps, 2.76 s, -, [(f64, f64, u32)] boolean::section_cert::section_cert_spline_pair_rows::r1_a_branch_beside_a_shared_row_is_never_cleared {'roots': 8}
bisect@half_angle.rs:1553
   least      278 ns a step, 26 steps, 7.23 us, -, [(((f64, Sign), (f64, Sign)), Wanting)] ruled_region::cone_stand_rows::beside_an_ellipse_every_station_reads_its_side {'roots': 16}
   most       119 us a step, 22 steps, 2.62 ms, answer, [(((Interval, Sign), (Interval, Sign)), Wanting)] lens_cut_short::at_interval::rows::a_lens_cut_short_in_the_band_is_refused_by_its_shared_arcs {'roots': 16}
   longest   74.7 us a step, 66 steps, 4.93 ms, -, [(((Interval, Sign), (Interval, Sign)), Wanting)] lens_cut_short::at_interval::rows::a_lens_cut_short_in_the_band_is_refused_by_its_shared_arcs {'roots': 16}
END_READINGS
   least     49.3 ns a step, 1024 steps, 50.5 us, -, [] injective::crossing_search_rows::a_search_out_of_readings_holds_every_parameter_it_has_not_decided {}
   most       254 us a step, 4 steps, 1.02 ms, -, [] tongue_rows::at_f64::rows::a_dip_no_deeper_than_the_band_is_never_told_it_crosses {}
   longest    138 us a step, 8 steps, 1.1 ms, -, [] tongue_rows::at_interval::rows::a_dip_no_deeper_than_the_band_is_never_told_it_crosses {}
bisect@curve_pair/beside.rs:123
   least      583 ns a step, 3 steps, 1.75 us, -, [((f64, f64), [bool; 2])] share_nothing_rows::a_slit_ring_reads_its_slit_by_one_bracket_per_pair {'roots': 1}
   most       197 ms a step, 3 steps, 590 ms, answer, [((Interval, Interval), [bool; 2])] loop_crossing_rows::a_far_end_in_band_at_interval {'roots': 1}
   longest    197 ms a step, 3 steps, 590 ms, answer, [((Interval, Interval), [bool; 2])] loop_crossing_rows::a_far_end_in_band_at_interval {'roots': 1}
bracket.walk
   least     7.64 us a step, 2 steps, 15.3 us, level, [f64] share_nothing_rows::a_slit_ring_reads_its_slit_by_one_bracket_per_pair {'visited': 1, 'deepest': 0}
   most       556 us a step, 17 steps, 9.45 ms, level, [Interval] revolved_notch_bodies::at_interval::rows::a_notch_whose_rim_stands_inside_the_band_over_its_plate_is_refused_in_every_pose {'visited': 29, 'deepest': 9}
   longest    105 us a step, 4096 steps, 430 ms, cap, [Interval] revolved_notch_bodies::at_interval::rows::a_notch_whose_rim_stands_inside_the_band_over_its_plate_is_refused_in_every_pose {'visited': 7121, 'deepest': 33}
counter@spline_trim/side.rs:1101
   least     1.64 us a step, 24 steps, 39.3 us, -, [] spline_trim::side::revolved::revolved_rows::a_lens_is_read_on_each_analytic_chart {}
   most       131 ms a step, 1 steps, 131 ms, -, [] spline_trim::side::side_rows::a_loop_of_many_edges_is_read {}
   longest   3.37 ms a step, 63 steps, 212 ms, -, [] spline_trim::side::side_rows::a_strip_over_two_eps_wide_is_read_on_any_metric {}
part_to_face
   least     59.7 us a step, 1033 steps, 61.7 ms, stall, [Interval] clearance::part_distance::rows::an_arc_on_a_wall_is_read_at_the_band_at_any_size {'k': 1}
   most      2.73 ms a step, 1 steps, 2.73 ms, -, [Interval] clearance::part_distance::spline_rows::a_part_beside_a_folded_spline_is_read_against_every_sheet {'k': 6}
   longest    362 us a step, 803 steps, 291 ms, stall, [Interval] share_nothing_rows::a_slit_ring_is_refused_by_the_caps_edge_across_its_slit {'k': 0}
NEAR_CUTS
   least     27.6 ns a step, 1 steps, 27.6 ns, -, [] rest_rows::at_interval::rows::every_rest_of_the_slotted_pyramid_clears_at_every_slot_width {}
   most       204 us a step, 19 steps, 3.88 ms, -, [] splitting::lens_rest_rows::every_rest_of_a_sliver_beside_an_ellipse_or_a_spline_holds_against_the_closed_form {}
   longest    181 us a step, 65 steps, 11.8 ms, -, [] lens_cut_short::at_f64::rows::a_lens_cut_short_past_the_band_is_embedded {}
bisect@curve_pair/beside.rs:258
   least      125 ns a step, 1 steps, 125 ns, -, [(f64, f64)] near_run_bodies::at_f64::rows::a_part_within_the_band_of_the_other_face_refuses_by_name {'roots': 1}
   most      72.5 us a step, 25 steps, 1.81 ms, answer, [(f64, f64)] loop_crossing_rows::a_corners_two_arcs_meeting_again_at_f64 {'roots': 1}
   longest   72.5 us a step, 25 steps, 1.81 ms, answer, [(f64, f64)] loop_crossing_rows::a_corners_two_arcs_meeting_again_at_f64 {'roots': 1}
bisect@ssi/four.rs:452
   least     51.3 us a step, 1 steps, 51.3 us, -, [(Box4, usize)] boolean::section_cert::section_cert_spline_pair_rows::a_branch_across_a_closed_channels_seam_is_not_cleared_by_reaching_it {'roots': 1}
   most      1.69 ms a step, 84 steps, 142 ms, answer, [(Box4, usize)] boolean::section_cert::section_cert_spline_pair_rows::r1_a_branch_beside_a_shared_row_is_never_cleared {'roots': 1}
   longest   1.69 ms a step, 84 steps, 142 ms, answer, [(Box4, usize)] boolean::section_cert::section_cert_spline_pair_rows::r1_a_branch_beside_a_shared_row_is_never_cleared {'roots': 1}
PAIR_VISITS
   least      175 ns a step, 7 steps, 1.22 us, -, [] spline_trim::loops::rows::loops_by_a_closed_charts_seam_read_as_they_do_off_it {}
   most      4.88 us a step, 2146 steps, 10.5 ms, -, [] spline_trim::loops::rows::loops_touching_at_a_corner_refuse_on_a_small_stack {}
   longest   1.75 us a step, 65537 steps, 115 ms, -, [] spline_trim::loops::rows::a_gap_past_a_seam_is_read_at_the_speed_past_it {}
counter@carrier_image.rs:1135
   least     1.43 ms a step, 4 steps, 5.72 ms, -, [] validate::open_ladder_rows::a_box_by_a_spline_tops_trim_is_open_though_every_member_passes {}
   most      67.1 ms a step, 1 steps, 67.1 ms, -, [] boolean::section_cert::section_cert_spline_pair_rows::a_branch_across_a_closed_channels_seam_is_not_cleared_by_reaching_it {}
   longest   20.3 ms a step, 6 steps, 122 ms, -, [] pcurves::measured_line_rows::a_line_off_its_carrier_between_the_probed_points_gives_way_at_interval {}
counter@carrier_image.rs:1136
   least     49.3 us a step, 116 steps, 5.72 ms, -, [] validate::open_ladder_rows::a_box_by_a_spline_tops_trim_is_open_though_every_member_passes {}
   most      2.89 ms a step, 1 steps, 2.89 ms, -, [] boolean::edge_join::spline_face::a_vertex_on_a_smooth_seam_of_the_wall_joins {}
   longest    433 us a step, 282 steps, 122 ms, -, [] pcurves::measured_line_rows::a_line_off_its_carrier_between_the_probed_points_gives_way_at_interval {}
quad@props/quad/trimmed.rs:3513
   least     2.28 ns a step, 16320 steps, 37.2 us, floor, [] props::shell_reference_rows::a_moved_bodys_faces_are_read_again_off_the_points_it_stores {}
   most       283 ns a step, 368568 steps, 104 ms, floor, [] props::shell_reference_rows::a_moved_bodys_faces_are_read_again_off_the_points_it_stores {}
   longest    283 ns a step, 612000 steps, 173 ms, floor, [] props::shell_reference_rows::a_moved_bodys_faces_are_read_again_off_the_points_it_stores {}
bisect@curve_pair/beside.rs:277
   least      109 ns a step, 1 steps, 109 ns, -, [(f64, f64)] near_run_bodies::at_f64::rows::a_part_within_the_band_of_the_other_face_refuses_by_name {'roots': 1}
   most      23.8 us a step, 1 steps, 23.8 us, -, [(Interval, Interval)] share_nothing_rows::a_slit_ring_is_refused_by_the_caps_edge_across_its_slit {'roots': 1}
   longest   6.37 us a step, 61 steps, 389 us, answer, [(Interval, Interval)] near_run_bodies::at_interval::rows::no_lever::a_lid_shallow_at_both_ends_of_its_edge_is_embedded_and_in_the_band_is_refused_by_name {'roots': 1}
boundary_run
   least     3.09 us a step, 18 steps, 55.7 us, -, [Interval] near_run_bodies::at_f64::rows::a_plane_sliver_is_refused_by_its_far_part_by_name {}
   most      92.2 us a step, 22 steps, 2.03 ms, -, [Interval] clearance::part_distance::feet_rows::a_part_that_comes_down_over_the_face_is_not_cleared_by_where_it_began {}
   longest   68.5 us a step, 46 steps, 3.15 ms, -, [Interval] clearance::part_distance::spline_rows::a_part_beside_a_cylinder_spline_is_read_to_its_distance {}
bisect@curve_pair/beside.rs:345
   least     1.64 us a step, 1 steps, 1.64 us, -, [(f64, f64)] loop_crossing_rows::a_corners_two_arcs_meeting_again_at_f64 {'roots': 1}
   most       192 us a step, 1 steps, 192 us, answer, [(Interval, Interval)] loop_crossing_rows::a_corners_two_arcs_meeting_again_at_interval {'roots': 1}
   longest     73 us a step, 4097 steps, 299 ms, cap, [(Interval, Interval)] loop_crossing_rows::a_far_end_in_band_at_interval {'roots': 1}
bisect@curve_pair/walk.rs:1666
   least      432 ns a step, 1 steps, 432 ns, -, [(Piece<f64>, Piece<f64>)] ring_path::tests::a_cylinder_path_crosses_an_island_by_the_oracle_parity {'roots': 1}
   most      43.8 us a step, 1 steps, 43.8 us, -, [(Piece<f64>, Piece<f64>)] ring_path::spline_fuzz::random_torus_sections {'roots': 1}
   longest     12 us a step, 4097 steps, 49 ms, cap, [(Piece<f64>, Piece<f64>)] boolean::sectors::one_run_rows::a_copy_near_the_band_is_one_run_or_refuses {'roots': 1}
bisect@ssi/one_arc.rs:276
   least     33.7 us a step, 1 steps, 33.7 us, -, [(f64, f64, usize)] chord_join::spline_wall_ring_rows::a_spline_wall_island_winds_as_its_corners_turn_about_the_outward_normal {'roots': 1}
   most      2.19 ms a step, 1 steps, 2.19 ms, -, [(f64, f64, usize)] boolean::section_cert::section_cert_rows::a_cone_over_a_bump_meets_it_in_one_loop_about_its_axis {'roots': 1}
   longest    161 us a step, 21 steps, 3.38 ms, -, [(f64, f64, usize)] boolean::section_cert::section_cert_spline_rows::a_loop_hugging_the_walls_sides_is_a_loop {'roots': 1}
MOST_PAIRS
   least     10.9 us a step, 4097 steps, 44.5 ms, cap, [] census::curved_edge_edge::a_divided_edges_pieces_meet_the_whole_edges {}
   most      32.1 us a step, 1133 steps, 36.4 ms, -, [] census::curved_edge_edge::a_spline_beside_the_second_edge_is_read {}
   longest   20.7 us a step, 4097 steps, 84.8 ms, cap, [] census::curved_edge_edge::a_spline_beside_the_second_edge_is_read {}
trim_run
   least     4.01 us a step, 55 steps, 221 us, -, [Interval] share_nothing_rows::a_slit_ring_is_refused_by_the_caps_edge_across_its_slit {}
   most      91.3 us a step, 41 steps, 3.74 ms, -, [Interval] lens_cut_short::at_f64::rows::a_lens_cut_short_past_the_band_is_embedded {}
   longest   91.3 us a step, 41 steps, 3.74 ms, -, [Interval] lens_cut_short::at_f64::rows::a_lens_cut_short_past_the_band_is_embedded {}
copy_misses
   least     42.8 ns a step, 64 steps, 2.74 us, -, [] injective::presentation_rows::cylinder_notch_rows::a_cylinders_notch_is_certified_wherever_its_partner_has_room {}
   most      20.9 us a step, 46 steps, 961 us, -, [] injective::presentation_rows::a_toruss_corner_at_a_vertex_alone_is_its_quadrant_where_convex {}
   longest   20.6 us a step, 48 steps, 987 us, -, [] injective::presentation_rows::a_toruss_row_winding_back_into_the_corners_cell_is_not_read {}
volume.reading
   least      150 ns a step, 367002 steps, 55 ms, -, [f64] validate::open_ladder_rows::a_box_by_a_spline_tops_trim_is_open_though_every_member_passes {'faces': 11}
   most      6.22 us a step, 96 steps, 598 us, -, [f64] splitting::lens_rest_rows::every_rest_of_a_sliver_beside_an_ellipse_or_a_spline_holds_against_the_closed_form {'faces': 3}
   longest    271 ns a step, 772398 steps, 209 ms, -, [f64] boolean::edge_join::spline_face::a_vertex_on_a_smooth_seam_of_the_wall_joins {'faces': 4}
counter@pair_section/gap.rs:742
   least      184 ns a step, 32 steps, 5.88 us, -, [] replace_face::pose_reach_rows::an_edge_on_a_marched_section_continues_on_the_moved_one {}
   most       240 us a step, 1 steps, 240 us, -, [] boolean::section_cert::section_cert_rows::a_general_torus_pose_is_read_from_its_march {}
   longest   1.09 us a step, 16384 steps, 17.8 ms, cap, [] boolean::section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section {}
bisect@pair_section/gap.rs:749
   least      181 ns a step, 32 steps, 5.79 us, -, [Arc] replace_face::pose_reach_rows::an_edge_on_a_marched_section_continues_on_the_moved_one {'roots': 32}
   most       240 us a step, 1 steps, 240 us, answer, [Arc] boolean::section_cert::section_cert_rows::a_general_torus_pose_is_read_from_its_march {'roots': 32}
   longest   1.09 us a step, 16384 steps, 17.8 ms, answer, [Arc] boolean::section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section {'roots': 32}
bisect@curve_face/spline_face.rs:1109
   least      279 us a step, 83 steps, 23.1 ms, -, [(Cell, Cell)] boolean::reduce::crossed_end_rows::a_dip_within_the_band_of_a_spline_face_is_never_two_crossings {'roots': 1}
   most       401 us a step, 98 steps, 39.3 ms, answer, [(Cell, Cell)] boolean::reduce::crossed_end_rows::a_dip_within_the_band_of_a_spline_face_is_never_two_crossings {'roots': 1}
   longest    396 us a step, 521 steps, 206 ms, -, [(Cell, Cell)] boolean::reduce::crossed_end_rows::a_dip_within_the_band_of_a_spline_face_is_never_two_crossings {'roots': 1}
clearance_bound
   least      8.4 us a step, 1 steps, 8.4 us, holds, [Interval] clearance::claim_rows::a_clearance_is_in_doubt_only_past_its_bound {'faces': 1, 'curved': 0, 'spline': 0, 'controls': 0, 'candidates': 1, 'splits': 0}
   most      5.47 ms a step, 2 steps, 10.9 ms, cap, [f64] clearance::claim_rows::a_clearance_is_in_doubt_only_past_its_bound {'faces': 1, 'curved': 1, 'spline': 0, 'controls': 0, 'candidates': 1, 'splits': 1}
   longest    803 us a step, 128 steps, 103 ms, cap, [Interval] clearance::depth_rows::walls_read_through_a_motion_are_parted_as_built_in_place {'faces': 1, 'curved': 1, 'spline': 0, 'controls': 0, 'candidates': 1, 'splits': 127}
bound.walk
   least     6.58 us a step, 1 steps, 6.58 us, -, [Interval] clearance::claim_rows::a_clearance_is_in_doubt_only_past_its_bound {'visited': 1, 'deepest': 0}
   most      5.46 ms a step, 2 steps, 10.9 ms, cap, [f64] clearance::claim_rows::a_clearance_is_in_doubt_only_past_its_bound {'visited': 3, 'deepest': 1}
   longest    803 us a step, 128 steps, 103 ms, cap, [Interval] clearance::depth_rows::walls_read_through_a_motion_are_parted_as_built_in_place {'visited': 255, 'deepest': 11}
WITHIN
   least     7.64 us a step, 49 steps, 374 us, cap, [] injective::presentation_rows::corners_of_two_conics_are_read_as_their_loops_at_random {}
   most        27 us a step, 95 steps, 2.57 ms, cap, [] injective::presentation_rows::visit_rows::visits_overlapping_within_the_band_part_no_partner_in_them {}
   longest     27 us a step, 95 steps, 2.57 ms, cap, [] injective::presentation_rows::visit_rows::visits_overlapping_within_the_band_part_no_partner_in_them {}
bisect@pieced_arc.rs:206
   least      774 ns a step, 3 steps, 2.32 us, -, [Piece] spline_arc::fuzz::random_splines_at_f64 {'roots': 3}
   most      90.7 us a step, 3 steps, 272 us, -, [Piece] spline_arc::fuzz::random_splines_at_interval {'roots': 3}
   longest   32.3 us a step, 21 steps, 677 us, -, [Piece] spline_arc::tests::the_row_reads_the_arcs_region_at_interval {'roots': 3}
WITNESS_CELL_CAP
   least     1.94 us a step, 10 steps, 19.4 us, -, [] census::touch_beside_its_carrier_rows::posed_bodies_never_panic_the_census {'segments': 8}
   most       775 us a step, 4 steps, 3.1 ms, -, [] chart_region::from_computed_rows::the_interior_witness_enters_as_computed {'segments': 12}
   longest    347 us a step, 53 steps, 18.4 ms, -, [] chart_region::lane_rows::a_needle_hides_no_lap_of_some_member {'segments': 13}
bisect@curve_face/carrier_distance.rs:1250
   least     54.3 ns a step, 1 steps, 54.3 ns, answer, [(f64, f64)] chord_join::sphere_island_rows::a_random_sphere_island_winds_as_its_stereographic_oracle_does {'roots': 1}
   most      91.1 us a step, 2 steps, 182 us, -, [(Interval, Interval)] sphere_region::tests::every_two_leg_path_that_decides_agrees_with_the_face {'roots': 2}
   longest   91.1 us a step, 2 steps, 182 us, -, [(Interval, Interval)] sphere_region::tests::every_two_leg_path_that_decides_agrees_with_the_face {'roots': 2}
BALL_VISITS
   least     12.2 us a step, 5 steps, 61 us, -, [] spline_region::rows::a_ball_that_reaches_a_spline_face_is_not_clear_of_it {}
   most      1.09 ms a step, 61 steps, 66.5 ms, -, [] validate::open_ladder_rows::a_box_by_a_spline_tops_trim_is_open_though_every_member_passes {}
   longest   1.09 ms a step, 61 steps, 66.5 ms, -, [] validate::open_ladder_rows::a_box_by_a_spline_tops_trim_is_open_though_every_member_passes {}
bisect@pcurve_cache/projected.rs:2811
   least      545 ns a step, 1 steps, 545 ns, -, [(f64, f64, u32)] near_run_bodies::cap_rows::the_cap_scan_clears_past_the_band_on_every_chart_free_of_the_count {'roots': 1}
   most       205 us a step, 1 steps, 205 us, -, [(f64, f64, u32)] injective::presentation_rows::a_toruss_row_tangent_to_the_line_or_back_across_it_is_not_read {'roots': 1}
   longest    205 us a step, 1 steps, 205 us, -, [(f64, f64, u32)] injective::presentation_rows::a_toruss_row_tangent_to_the_line_or_back_across_it_is_not_read {'roots': 1}
bisect@pair_section/ruling.rs:3453
   least     2.98 us a step, 66 steps, 197 us, -, [(f64, f64, u32)] chord_join::wall_ring_rows::a_fitted_components_chord_is_its_curve_and_reads_its_certificate {'roots': 64}
   most      7.62 us a step, 64 steps, 488 us, -, [(f64, f64, u32)] ring_path::spline_fuzz::a_path_across_a_carried_loop_reads_the_membership_parity {'roots': 64}
   longest   6.46 us a step, 4466 steps, 28.8 ms, -, [(f64, f64, u32)] boolean::refusal_routes::offer_rows::transverse_frame_reach_past_tangency {'roots': 64}
bisect@spline_arc.rs:119
   least      623 ns a step, 1 steps, 623 ns, answer, [Piece] ruled_region::ruled_region_rows::a_point_joined_to_a_placed_one_reads_its_own_side {'roots': 1}
   most      64.8 us a step, 1 steps, 64.8 us, answer, [Piece] ruled_region::cone_stand_rows::beside_a_spline_no_station_reads_a_wrong_side {'roots': 2}
   longest   64.8 us a step, 1 steps, 64.8 us, answer, [Piece] ruled_region::cone_stand_rows::beside_a_spline_no_station_reads_a_wrong_side {'roots': 2}
quad@props/quad/rotational.rs:2415
   least      490 ns a step, 7192 steps, 3.52 ms, open, [] spline_trim::side::revolved::revolved_rows::check_6_refuses_an_analytic_side_that_it_does_not_read {}
   most      1.96 us a step, 144 steps, 282 us, open, [] lens_cut_short::at_interval::rows::a_lens_cut_short_past_the_band_is_embedded {}
   longest    682 ns a step, 7192 steps, 4.9 ms, open, [] spline_trim::side::revolved::revolved_rows::check_6_refuses_an_analytic_side_that_it_does_not_read {}
quad@props/quad/run.rs:788
   least      2.6 us a step, 3712 steps, 9.64 ms, open, [] props::continuation_refusal_order_tests::a_refused_window_is_charged_the_rounds_it_ran {}
   most      2.66 us a step, 3712 steps, 9.89 ms, open, [] props::continuation_refusal_order_tests::a_refused_window_is_charged_the_rounds_it_ran {}
   longest   2.66 us a step, 3712 steps, 9.89 ms, open, [] props::continuation_refusal_order_tests::a_refused_window_is_charged_the_rounds_it_ran {}
bisect@intersect/section_bounds.rs:725
   least      897 ns a step, 8 steps, 7.18 us, -, [(Vec<Vec3<Interval>>, Vec<Interval>)] boolean::sectors::one_run_rows::two_solids_unite_along_the_spline_edges_they_share {'roots': 8}
   most      12.1 us a step, 8 steps, 96.9 us, -, [(Vec<Vec3<Interval>>, Vec<Interval>)] boolean::reduce::planar_lane_rows::a_cubic_prism_crossing_a_face_half_a_band_over_its_trim_edge_builds {'roots': 8}
   longest   12.1 us a step, 8 steps, 96.9 us, -, [(Vec<Vec3<Interval>>, Vec<Interval>)] boolean::reduce::planar_lane_rows::a_cubic_prism_crossing_a_face_half_a_band_over_its_trim_edge_builds {'roots': 8}
quad@props/spiric.rs:635
   least      305 ns a step, 7440 steps, 2.27 ms, cap, [] boolean::sectors::one_run_rows::two_solids_unite_along_the_spline_edges_they_share {}
   most       405 ns a step, 2480 steps, 1 ms, cap, [] boolean::sectors::one_run_rows::two_solids_unite_along_the_spline_edges_they_share {}
   longest    305 ns a step, 7440 steps, 2.27 ms, cap, [] boolean::sectors::one_run_rows::two_solids_unite_along_the_spline_edges_they_share {}
bisect@ssi/four.rs:568
   least     22.9 ns a step, 1 steps, 22.9 ns, answer, [Box4] boolean::section_cert::section_cert_spline_pair_rows::a_shared_rim_handed_in_clears_and_one_not_refuses {'roots': 1}
   most      12.4 us a step, 5 steps, 62.2 us, answer, [Box4] boolean::section_cert::section_cert_spline_pair_rows::r1_a_branch_beside_a_shared_row_is_never_cleared {'roots': 1}
   longest   12.4 us a step, 5 steps, 62.2 us, answer, [Box4] boolean::section_cert::section_cert_spline_pair_rows::r1_a_branch_beside_a_shared_row_is_never_cleared {'roots': 1}
quad@props/quad/rotational.rs:2180
   least      535 ns a step, 288 steps, 154 us, cap, [] clearance::lens_pencil_rows::the_lens_is_read_with_no_length_at_any_angle_and_radius {}
   most      1.33 us a step, 144 steps, 192 us, cap, [] clearance::lens_pencil_rows::the_lens_is_read_with_no_length_at_any_angle_and_radius {}
   longest    738 ns a step, 288 steps, 213 us, cap, [] clearance::lens_pencil_rows::the_lens_is_read_with_no_length_at_any_angle_and_radius {}
counter@edge_wedge.rs:1193
   least     3.24 us a step, 47 steps, 152 us, -, [] loop_winding::spiric_rows::a_loop_on_an_oval_winds_one_way_round_and_the_other {}
   most        68 us a step, 1 steps, 68 us, -, [] loop_winding::spiric_rows::a_loop_on_an_oval_winds_one_way_round_and_the_other {}
   longest   3.96 us a step, 44 steps, 174 us, -, [] loop_winding::spiric_rows::a_loop_on_an_oval_winds_one_way_round_and_the_other {}
bisect@chart_singularity.rs:1098
   least      215 ns a step, 64 steps, 13.8 us, -, [((f64, Point3<f64>, bool), (f64, Point3<f64>, bool), u32)] spline_trim::side::revolved::revolved_rows::a_lens_is_read_on_each_analytic_chart {'roots': 64}
   most       868 ns a step, 64 steps, 55.6 us, -, [((f64, Point3<f64>, bool), (f64, Point3<f64>, bool), u32)] spline_trim::side::revolved::revolved_rows::a_lens_is_read_on_each_analytic_chart {'roots': 64}
   longest    868 ns a step, 64 steps, 55.6 us, -, [((f64, Point3<f64>, bool), (f64, Point3<f64>, bool), u32)] spline_trim::side::revolved::revolved_rows::a_lens_is_read_on_each_analytic_chart {'roots': 64}
spline_incidence::CELL_VISITS
   least      620 ns a step, 5 steps, 3.1 us, -, [f64] cert_m3r1_probes::m3_a_corrupt_m7_8_wall_is_caught_at_every_door_at_f64 {}
   most      5.53 us a step, 5 steps, 27.7 us, -, [f64] cert_m3r1_probes::m3_a_corrupt_m7_8_wall_is_caught_at_every_door_at_f64 {}
   longest    2.4 us a step, 57 steps, 137 us, -, [f64] boolean::edge_join::spline_face::a_vertex_on_a_smooth_seam_of_the_wall_joins {}
questions that charged nothing, of caps that no question above was charged to:
   volume.refine: 4861, 670 ms
   counter@ssi/certify.rs:2200: 697, 54.6 ms
   counter@chart_singularity.rs:1091: 20, 571 us
   counter@pair_section/spline_implicit/cells.rs:927: 15, 127 us
