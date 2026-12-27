| cap | size | questions (weighed) | reached | total | most spent | a step p10 | p50 | p90 | most | p90/p10 | most/p10 | whole cap p50, p90 | inner counted | ended with nothing charged |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| volume.refine | 25165824 | 21 | 0 | 314 s | 126384540 | 426 ns | 562 ns | 7.11 us | 7.78 us | 16.7 | 18.3 | 14.1 s, 179 s | 22% | 20404, 7.99 s |
| … 98304 and more | | 9 | | | | 621 ns | 4.45 us | 6.68 us | 6.76 us | 10.7 | 10.9 | 112 s, 168 s | | |
| volume.reading | none | 120 | 0 | 243 s | 14433812 | 191 ns | 1.34 us | 85 us | 88.7 us | 444 | 464 | 0 ns, 0 ns | 19% | 30458, 72.8 s |
| quad@props/quad/trimmed.rs:3513 | none | 153 | 100 | 87.9 s | 65413120 | 236 ns | 279 ns | 396 ns | 606 ns | 1.68 | 2.57 | 0 ns, 0 ns | 0% | 0, 0 ns |
| bisect@ssi/exhaust.rs:920 | 200000 | 890 | 0 | 87 s | 8227 | 359 ns | 634 us | 10.6 ms | 24.4 ms | 2.96e+04 | 6.82e+04 | 127 s, 2.12e+03 s | 0% | 0, 0 ns |
| … 781 and more | | 60 | | | | 3.44 us | 7.16 us | 1.04 ms | 1.42 ms | 302 | 412 | 1.43 s, 208 s | | |
| quad@props/spiric.rs:635 | none | 40 | 0 | 23.3 s | 3495360 | 163 ns | 169 ns | 178 ns | 226 ns | 1.09 | 1.39 | 0 ns, 0 ns | 0% | 0, 0 ns |
| bisect@ssi/one_arc.rs:1436 | 4095 | 486431 | 0 | 22.6 s | 59 | 1.61 us | 9.35 us | 28.5 us | 446 us | 17.7 | 277 | 38.3 ms, 117 ms | 0% | 0, 0 ns |
| … 15 and more | | 2927 | | | | 7.12 us | 8.61 us | 13.4 us | 23.5 us | 1.88 | 3.29 | 35.2 ms, 54.7 ms | | |
| bisect@ssi/one_arc.rs:276 | 4096 | 1776 | 0 | 3.18 s | 1 | 1.17 ms | 1.39 ms | 2.96 ms | 10.4 ms | 2.53 | 8.84 | 5.68 s, 12.1 s | 0% | 0, 0 ns |
| quad@props/quad/rotational.rs:2180 | none | 319 | 241 | 3.14 s | 288240 | 239 ns | 282 ns | 354 ns | 635 ns | 1.48 | 2.66 | 0 ns, 0 ns | 0% | 0, 0 ns |
| bisect@pieced_arc.rs:136 | 4565 | 6832 | 0 | 2.95 s | 497 | 1.31 us | 1.41 us | 1.64 us | 9.17 us | 1.25 | 6.98 | 6.42 ms, 7.48 ms | 0% | 0, 0 ns |
| … 17 and more | | 5056 | | | | 1.32 us | 1.41 us | 1.51 us | 3.07 us | 1.14 | 2.32 | 6.43 ms, 6.88 ms | | |
| bisect@pcurve_cache/projected.rs:2811 | 2097151 | 536831 | 0 | 2.82 s | 19 | 4.27 us | 4.66 us | 5.96 us | 426 us | 1.4 | 99.7 | 9.77 s, 12.5 s | 0% | 0, 0 ns |
| quad@props/quad/rotational/torus_cover.rs:188 | 64000000 | 122 | 0 | 2.79 s | 436672 | 31.9 ns | 54.1 ns | 285 ns | 312 ns | 8.95 | 9.79 | 3.46 s, 18.3 s | 0% | 0, 0 ns |
| … 250000 and more | | 6 | | | | 234 ns | 269 ns | 284 ns | 284 ns | 1.21 | 1.22 | 17.2 s, 18.2 s | | |
| BALL_VISITS | 1024 | 240 | 0 | 2.11 s | 97 | 86.9 us | 150 us | 256 us | 365 us | 2.95 | 4.2 | 153 ms, 262 ms | 0% | 0, 0 ns |
| bisect@curve_face/composite/walk.rs:502 | 4565 | 3858 | 0 | 1.33 s | 497 | 682 ns | 812 ns | 1.24 us | 139 us | 1.83 | 204 | 3.71 ms, 5.68 ms | 0% | 0, 0 ns |
| … 17 and more | | 3594 | | | | 677 ns | 800 ns | 1.03 us | 4.59 us | 1.52 | 6.79 | 3.65 ms, 4.68 ms | | |
| bisect@curves/on_carrier.rs:1057 | 4096 | 120015 | 0 | 651 ms | 127 | 139 ns | 154 ns | 223 ns | 32.1 us | 1.6 | 230 | 632 us, 915 us | 0% | 0, 0 ns |
| … 16 and more | | 111760 | | | | 139 ns | 153 ns | 178 ns | 23.6 us | 1.28 | 170 | 627 us, 729 us | | |
| bisect@curve_face/spline_face.rs:1109 | 4097 | 11 | 0 | 451 ms | 191 | 594 us | 1.83 ms | 2.45 ms | 2.46 ms | 4.13 | 4.14 | 7.5 s, 10.1 s | 0% | 0, 0 ns |
| … 16 and more | | 5 | | | | 590 us | 1.69 ms | 2.03 ms | 2.03 ms | 3.44 | 3.44 | 6.93 s, 8.31 s | | |
| bisect@spline_arc.rs:119 | 4592 | 1359 | 0 | 383 ms | 497 | 1.31 us | 2.76 us | 3.96 us | 23.5 us | 3.02 | 17.9 | 12.7 ms, 18.2 ms | 0% | 0, 0 ns |
| … 17 and more | | 580 | | | | 1.28 us | 1.35 us | 1.44 us | 2.01 us | 1.13 | 1.57 | 6.18 ms, 6.6 ms | | |
| line_patch::CELL_VISITS | 16384 | 384 | 0 | 290 ms | 212 | 542 ns | 3.69 us | 403 us | 787 us | 744 | 1.45e+03 | 60.4 ms, 6.6 s | 0% | 0, 0 ns |
| … 64 and more | | 40 | | | | 482 ns | 588 ns | 8.68 us | 15.4 us | 18 | 32 | 9.64 ms, 142 ms | | |
| bisect@curve_face/carrier_distance.rs:1250 | 64 | 459263 | 0 | 197 ms | 32 | 81.9 ns | 109 ns | 211 ns | 50.1 us | 2.58 | 612 | 6.95 us, 13.5 us | 0% | 0, 0 ns |
| … 8 and more | | 59704 | | | | 83.3 ns | 94 ns | 123 ns | 5.18 us | 1.48 | 62.2 | 6.02 us, 7.89 us | | |
| counter@spline_trim/side.rs:1101 | 65536 | 260 | 0 | 163 ms | 36 | 19.5 us | 31.8 us | 799 us | 1.67 ms | 41.1 | 85.6 | 2.09 s, 52.4 s | 0% | 148, 21.4 ms |
| bisect@pair_section/spline_implicit/sweep.rs:492 | 200000 | 172 | 0 | 71.6 ms | 5 | 203 us | 243 us | 563 us | 623 us | 2.77 | 3.07 | 48.6 s, 113 s | 0% | 0, 0 ns |
| counter@blend/reach.rs:2772 | 4096 | 33 | 0 | 51.1 ms | 4096 | 724 ns | 1.42 us | 3.81 us | 5.52 us | 5.27 | 7.63 | 5.81 ms, 15.6 ms | 46% | 203, 200 us |
| … 16 and more | | 19 | | | | 1.32 us | 1.4 us | 1.6 us | 1.61 us | 1.21 | 1.22 | 5.75 ms, 6.55 ms | | |
| bisect@curve_pair/walk.rs:1666 | 4097 | 707 | 0 | 41 ms | 175 | 1.16 us | 2.06 us | 3.25 us | 11.2 us | 2.81 | 9.72 | 8.46 ms, 13.3 ms | 0% | 0, 0 ns |
| … 16 and more | | 283 | | | | 1.06 us | 1.47 us | 2.1 us | 2.62 us | 1.98 | 2.47 | 6.02 ms, 8.61 ms | | |
| counter@stand_off.rs:99 | 500000 | 34 | 0 | 37.6 ms | 2157 | 527 ns | 787 ns | 1.41 us | 7.99 us | 2.68 | 15.2 | 393 ms, 706 ms | 96% | 0, 0 ns |
| WITNESS_CELL_CAP | 4096 | 1968 | 0 | 36.2 ms | 17 | 3.62 us | 4.92 us | 7.04 us | 24.3 us | 1.95 | 6.71 | 20.1 ms, 28.8 ms | 0% | 0, 0 ns |
| … 16 and more | | 12 | | | | 1.92 us | 2.25 us | 2.9 us | 3.96 us | 1.51 | 2.06 | 9.23 ms, 11.9 ms | | |
| counter@stand_off.rs:167 | 80000 | 34 | 0 | 36.1 ms | 2155 | 41.4 us | 88.6 us | 115 us | 134 us | 2.78 | 3.23 | 7.09 s, 9.21 s | 0% | 0, 0 ns |
| bisect@half_angle.rs:1553 | 4112 | 988 | 0 | 16.5 ms | 70 | 204 ns | 393 ns | 1.09 us | 4.21 us | 5.35 | 20.6 | 1.62 ms, 4.5 ms | 0% | 0, 0 ns |
| … 16 and more | | 676 | | | | 355 ns | 393 ns | 546 ns | 2.24 us | 1.54 | 6.32 | 1.61 ms, 2.25 ms | | |
| quad@props/quad/rotational.rs:2415 | 64000000 | 146 | 0 | 7.53 ms | 258444 | 0.0965 ns | 274 ns | 485 ns | 653 ns | 5.02e+03 | 6.76e+03 | 17.5 s, 31 s | 0% | 0, 0 ns |
| bisect@chart_singularity.rs:1098 | 32832 | 304 | 0 | 2.83 ms | 64 | 124 ns | 137 ns | 162 ns | 458 ns | 1.31 | 3.7 | 4.51 ms, 5.33 ms | 0% | 0, 0 ns |
| FLOOR_READS | 1024 | 8 | 0 | 2.81 ms | 1024 | 715 ns | 1.44 us | 4.12 us | 4.88 us | 5.77 | 6.83 | 1.47 ms, 4.22 ms | 0% | 0, 0 ns |
| counter@pair_section/gap.rs:742 | 16384 | 110 | 0 | 2.13 ms | 88 | 284 ns | 795 ns | 9.57 us | 17.8 us | 33.7 | 62.5 | 13 ms, 157 ms | 98% | 0, 0 ns |
| bisect@pair_section/gap.rs:749 | 32800 | 110 | 0 | 2.1 ms | 88 | 281 ns | 789 ns | 9.28 us | 17 us | 33.1 | 60.6 | 25.9 ms, 304 ms | 0% | 0, 0 ns |
| bisect@boolean/carrier_touch.rs:332 | 4097 | 12 | 0 | 817 us | 3 | 221 ns | 20.1 us | 51 us | 51.4 us | 230 | 232 | 82.3 ms, 209 ms | 0% | 0, 0 ns |
| bisect@curve_pair/pose/window.rs:546 | 4096 | 397 | 0 | 282 us | 1 | 373 ns | 505 ns | 1.35 us | 7.04 us | 3.61 | 18.9 | 2.07 ms, 5.51 ms | 1% | 0, 0 ns |
| counter@pair_section/ruling.rs:2103 | 32769 | 4 | 0 | 216 us | 96 | 282 ns | 584 ns | 797 ns | 797 ns | 2.82 | 2.82 | 19.1 ms, 26.1 ms | 0% | 0, 0 ns |
| bisect@pieced_arc.rs:206 | 4118 | 2 | 0 | 124 us | 23 | 2.5 us | 2.75 us | 3 us | 3 us | 1.2 | 1.2 | 11.3 ms, 12.4 ms | 0% | 0, 0 ns |

volume.refine
   least      397 ns a step, 2304 steps, 915 us, answer, [f64] /home/user/logs/tour-out {'faces': 9, 'steps': 2}
   most      7.78 us a step, 40832 steps, 318 ms, answer, [f64] /home/user/logs/tour-out {'faces': 4, 'steps': 4}
   longest   4.45 us a step, 49829888 steps, 222 s, answer, [f64] /home/user/logs/tour-out {'faces': 6, 'steps': 5}
volume.reading
   least      127 ns a step, 298016 steps, 37.7 ms, -, [f64] /home/user/logs/tour-out {'faces': 9}
   most      88.7 us a step, 12800 steps, 1.14 s, -, [f64] /home/user/logs/tour-out {'faces': 4}
   longest   33.1 us a step, 1410560 steps, 46.6 s, -, [f64] /home/user/logs/tour-out {'faces': 6}
quad@props/quad/trimmed.rs:3513
   least      138 ns a step, 215680 steps, 29.7 ms, open, [] /home/user/logs/tour-out {}
   most       606 ns a step, 65413120 steps, 39.6 s, open, [] /home/user/logs/tour-out {}
   longest    606 ns a step, 65413120 steps, 39.6 s, open, [] /home/user/logs/tour-out {}
bisect@ssi/exhaust.rs:920
   least      188 ns a step, 1 steps, 188 ns, -, [(ParamSpan, u32)] /home/user/logs/tour-out {'roots': 1}
   most      24.4 ms a step, 135 steps, 3.3 s, -, [(UvRect, u32)] /home/user/logs/tour-out {'roots': 1}
   longest    890 us a step, 6637 steps, 5.91 s, -, [(UvRect, u32)] /home/user/logs/tour-out {'roots': 1}
quad@props/spiric.rs:635
   least      155 ns a step, 3488320 steps, 541 ms, floor, [] /home/user/logs/tour-out {}
   most       226 ns a step, 3495360 steps, 789 ms, floor, [] /home/user/logs/tour-out {}
   longest    226 ns a step, 3495360 steps, 789 ms, floor, [] /home/user/logs/tour-out {}
bisect@ssi/one_arc.rs:1436
   least      211 ns a step, 1 steps, 211 ns, -, [(Box3, usize)] /home/user/logs/tour-out {'roots': 1}
   most       446 us a step, 1 steps, 446 us, -, [(Box3, usize)] /home/user/logs/tour-out {'roots': 1}
   longest    284 us a step, 5 steps, 1.42 ms, -, [(Box3, usize)] /home/user/logs/tour-out {'roots': 1}
bisect@ssi/one_arc.rs:276
   least      591 us a step, 1 steps, 591 us, -, [(f64, f64, usize)] /home/user/logs/tour-out {'roots': 1}
   most      10.4 ms a step, 1 steps, 10.4 ms, -, [(f64, f64, usize)] /home/user/logs/tour-out {'roots': 1}
   longest   10.4 ms a step, 1 steps, 10.4 ms, -, [(f64, f64, usize)] /home/user/logs/tour-out {'roots': 1}
quad@props/quad/rotational.rs:2180
   least   0.0781 ns a step, 111732 steps, 8.73 us, cap, [] /home/user/logs/tour-out {}
   most       635 ns a step, 192 steps, 122 us, cap, [] /home/user/logs/tour-out {}
   longest    281 ns a step, 288240 steps, 81 ms, floor, [] /home/user/logs/tour-out {}
bisect@pieced_arc.rs:136
   least     1.09 us a step, 121 steps, 132 us, -, [Piece] /home/user/logs/tour-out {'roots': 121}
   most      9.17 us a step, 4 steps, 36.7 us, -, [Piece] /home/user/logs/tour-out {'roots': 4}
   longest   2.21 us a step, 495 steps, 1.09 ms, -, [Piece] /home/user/logs/tour-out {'roots': 495}
bisect@pcurve_cache/projected.rs:2811
   least      770 ns a step, 1 steps, 770 ns, -, [(f64, f64, u32)] /home/user/logs/tour-out {'roots': 1}
   most       426 us a step, 1 steps, 426 us, -, [(f64, f64, u32)] /home/user/logs/tour-out {'roots': 1}
   longest    426 us a step, 1 steps, 426 us, -, [(f64, f64, u32)] /home/user/logs/tour-out {'roots': 1}
quad@props/quad/rotational/torus_cover.rs:188
   least     28.1 ns a step, 384 steps, 10.8 us, floor, [] /home/user/logs/tour-out {}
   most       312 ns a step, 206648 steps, 64.5 ms, open, [] /home/user/logs/tour-out {}
   longest    283 ns a step, 436672 steps, 124 ms, open, [] /home/user/logs/tour-out {}
BALL_VISITS
   least     71.4 us a step, 90 steps, 6.42 ms, -, [] /home/user/logs/tour-out {}
   most       365 us a step, 39 steps, 14.2 ms, -, [] /home/user/logs/tour-out {}
   longest    170 us a step, 97 steps, 16.5 ms, -, [] /home/user/logs/tour-out {}
bisect@curve_face/composite/walk.rs:502
   least      346 ns a step, 190 steps, 65.8 us, -, [Piece<f64>] /home/user/logs/tour-out {'roots': 190}
   most       139 us a step, 1 steps, 139 us, -, [Piece<f64>] /home/user/logs/tour-out {'roots': 1}
   longest    2.7 us a step, 468 steps, 1.26 ms, -, [Piece<f64>] /home/user/logs/tour-out {'roots': 468}
bisect@curves/on_carrier.rs:1057
   least     51.4 ns a step, 1 steps, 51.4 ns, -, [(f64, f64)] /home/user/logs/tour-out {'roots': 1}
   most      32.1 us a step, 3 steps, 96.3 us, -, [(f64, f64)] /home/user/logs/tour-out {'roots': 1}
   longest   23.6 us a step, 28 steps, 660 us, answer, [(f64, f64)] /home/user/logs/tour-out {'roots': 1}
bisect@curve_face/spline_face.rs:1109
   least      590 us a step, 157 steps, 92.6 ms, -, [(Cell, Cell)] /home/user/logs/tour-out {'roots': 1}
   most      2.46 ms a step, 3 steps, 7.38 ms, -, [(Cell, Cell)] /home/user/logs/tour-out {'roots': 1}
   longest    596 us a step, 191 steps, 114 ms, -, [(Cell, Cell)] /home/user/logs/tour-out {'roots': 1}
bisect@spline_arc.rs:119
   least     1.15 us a step, 468 steps, 537 us, -, [Piece] /home/user/logs/tour-out {'roots': 468}
   most      23.5 us a step, 1 steps, 23.5 us, answer, [Piece] /home/user/logs/tour-out {'roots': 496}
   longest   2.01 us a step, 496 steps, 996 us, -, [Piece] /home/user/logs/tour-out {'roots': 496}
line_patch::CELL_VISITS
   least      377 ns a step, 1 steps, 377 ns, -, [f64] /home/user/logs/tour-out {}
   most       787 us a step, 4 steps, 3.15 ms, -, [f64] /home/user/logs/tour-out {}
   longest    579 us a step, 10 steps, 5.79 ms, -, [f64] /home/user/logs/tour-out {}
bisect@curve_face/carrier_distance.rs:1250
   least     53.3 ns a step, 1 steps, 53.3 ns, answer, [(f64, f64)] /home/user/logs/tour-out {'roots': 1}
   most      50.1 us a step, 1 steps, 50.1 us, answer, [(f64, f64)] /home/user/logs/tour-out {'roots': 1}
   longest   50.1 us a step, 1 steps, 50.1 us, answer, [(f64, f64)] /home/user/logs/tour-out {'roots': 1}
counter@spline_trim/side.rs:1101
   least     10.2 us a step, 6 steps, 60.9 us, -, [] /home/user/logs/tour-out {}
   most      1.67 ms a step, 3 steps, 5 ms, -, [] /home/user/logs/tour-out {}
   longest   1.67 ms a step, 3 steps, 5 ms, -, [] /home/user/logs/tour-out {}
bisect@pair_section/spline_implicit/sweep.rs:492
   least      185 us a step, 1 steps, 185 us, -, [UvRect] /home/user/logs/tour-out {'roots': 1}
   most       623 us a step, 1 steps, 623 us, -, [UvRect] /home/user/logs/tour-out {'roots': 1}
   longest    232 us a step, 5 steps, 1.16 ms, -, [UvRect] /home/user/logs/tour-out {'roots': 1}
counter@blend/reach.rs:2772
   least      220 ns a step, 43 steps, 9.47 us, -, [] /home/user/logs/tour-out {}
   most      5.52 us a step, 1 steps, 5.52 us, -, [] /home/user/logs/tour-out {}
   longest   1.61 us a step, 4096 steps, 6.61 ms, -, [] /home/user/logs/tour-out {}
bisect@curve_pair/walk.rs:1666
   least      881 ns a step, 59 steps, 51.9 us, -, [(Piece<f64>, Piece<f64>)] /home/user/logs/tour-out {'roots': 1}
   most      11.2 us a step, 3 steps, 33.7 us, -, [(Piece<f64>, Piece<f64>)] /home/user/logs/tour-out {'roots': 1}
   longest   1.78 us a step, 171 steps, 304 us, -, [(Piece<f64>, Piece<f64>)] /home/user/logs/tour-out {'roots': 1}
counter@stand_off.rs:99
   least      506 ns a step, 239 steps, 121 us, -, [] /home/user/logs/tour-out {}
   most      7.99 us a step, 2157 steps, 17.2 ms, -, [] /home/user/logs/tour-out {}
   longest   7.99 us a step, 2157 steps, 17.2 ms, -, [] /home/user/logs/tour-out {}
WITNESS_CELL_CAP
   least      1.9 us a step, 16 steps, 30.4 us, -, [] /home/user/logs/tour-out {'segments': 8}
   most      24.3 us a step, 3 steps, 72.8 us, -, [] /home/user/logs/tour-out {'segments': 8}
   longest   24.3 us a step, 3 steps, 72.8 us, -, [] /home/user/logs/tour-out {'segments': 8}
counter@stand_off.rs:167
   least     7.57 us a step, 2155 steps, 16.3 ms, -, [] /home/user/logs/tour-out {}
   most       134 us a step, 1 steps, 134 us, -, [] /home/user/logs/tour-out {}
   longest   7.98 us a step, 2155 steps, 17.2 ms, -, [] /home/user/logs/tour-out {}
bisect@half_angle.rs:1553
   least      179 ns a step, 16 steps, 2.86 us, -, [(((f64, Sign), (f64, Sign)), Wanting)] /home/user/logs/tour-out {'roots': 16}
   most      4.21 us a step, 16 steps, 67.4 us, -, [(((f64, Sign), (f64, Sign)), Wanting)] /home/user/logs/tour-out {'roots': 16}
   longest   2.24 us a step, 46 steps, 103 us, -, [(((f64, Sign), (f64, Sign)), Wanting)] /home/user/logs/tour-out {'roots': 16}
quad@props/quad/rotational.rs:2415
   least   0.0592 ns a step, 258444 steps, 15.3 us, floor, [] /home/user/logs/tour-out {}
   most       653 ns a step, 192 steps, 125 us, open, [] /home/user/logs/tour-out {}
   longest    653 ns a step, 192 steps, 125 us, open, [] /home/user/logs/tour-out {}
bisect@chart_singularity.rs:1098
   least      105 ns a step, 64 steps, 6.73 us, -, [((f64, Point3<f64>, bool), (f64, Point3<f64>, bool), u32)] /home/user/logs/tour-out {'roots': 64}
   most       458 ns a step, 64 steps, 29.3 us, -, [((f64, Point3<f64>, bool), (f64, Point3<f64>, bool), u32)] /home/user/logs/tour-out {'roots': 64}
   longest    458 ns a step, 64 steps, 29.3 us, -, [((f64, Point3<f64>, bool), (f64, Point3<f64>, bool), u32)] /home/user/logs/tour-out {'roots': 64}
FLOOR_READS
   least      687 ns a step, 24 steps, 16.5 us, -, [] /home/user/logs/tour-out {}
   most      4.88 us a step, 8 steps, 39.1 us, -, [] /home/user/logs/tour-out {}
   longest   1.34 us a step, 1024 steps, 1.37 ms, -, [] /home/user/logs/tour-out {}
counter@pair_section/gap.rs:742
   least      256 ns a step, 40 steps, 10.3 us, -, [] /home/user/logs/tour-out {}
   most      17.8 us a step, 1 steps, 17.8 us, -, [] /home/user/logs/tour-out {}
   longest   1.95 us a step, 88 steps, 171 us, -, [] /home/user/logs/tour-out {}
bisect@pair_section/gap.rs:749
   least      254 ns a step, 40 steps, 10.2 us, -, [Arc] /home/user/logs/tour-out {'roots': 32}
   most        17 us a step, 1 steps, 17 us, answer, [Arc] /home/user/logs/tour-out {'roots': 32}
   longest   1.89 us a step, 88 steps, 166 us, -, [Arc] /home/user/logs/tour-out {'roots': 32}
bisect@boolean/carrier_touch.rs:332
   least      200 ns a step, 3 steps, 599 ns, -, [(f64, f64)] /home/user/logs/tour-out {'roots': 1}
   most      51.4 us a step, 3 steps, 154 us, -, [(f64, f64)] /home/user/logs/tour-out {'roots': 1}
   longest   51.4 us a step, 3 steps, 154 us, -, [(f64, f64)] /home/user/logs/tour-out {'roots': 1}
bisect@curve_pair/pose/window.rs:546
   least      263 ns a step, 1 steps, 263 ns, -, [(f64, f64)] /home/user/logs/tour-out {'roots': 1}
   most      7.04 us a step, 1 steps, 7.04 us, -, [(f64, f64)] /home/user/logs/tour-out {'roots': 1}
   longest   7.04 us a step, 1 steps, 7.04 us, -, [(f64, f64)] /home/user/logs/tour-out {'roots': 1}
counter@pair_section/ruling.rs:2103
   least      282 ns a step, 96 steps, 27.1 us, -, [] /home/user/logs/tour-out {}
   most       797 ns a step, 96 steps, 76.5 us, -, [] /home/user/logs/tour-out {}
   longest    797 ns a step, 96 steps, 76.5 us, -, [] /home/user/logs/tour-out {}
bisect@pieced_arc.rs:206
   least      2.5 us a step, 22 steps, 54.9 us, -, [Piece] /home/user/logs/tour-out {'roots': 22}
   most         3 us a step, 23 steps, 69.1 us, -, [Piece] /home/user/logs/tour-out {'roots': 23}
   longest      3 us a step, 23 steps, 69.1 us, -, [Piece] /home/user/logs/tour-out {'roots': 23}
questions that charged nothing, of caps that no question above was charged to:
   counter@ssi/certify.rs:1339: 51293, 5.81 s
   counter@carrier_image.rs:1135: 208, 1.33 s
   counter@carrier_image.rs:1136: 208, 1.33 s
   counter@edge_wedge.rs:1193: 100, 531 ms
   counter@ssi/certify.rs:2200: 430, 31.1 ms
   counter@chart_singularity.rs:1091: 304, 8.04 ms
   counter@pair_section/spline_implicit/cells.rs:927: 50, 298 us
