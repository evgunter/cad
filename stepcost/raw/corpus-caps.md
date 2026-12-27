| cap | size | questions (weighed) | reached | total | most spent | a step p10 | p50 | p90 | most | p90/p10 | most/p10 | whole cap p50, p90 | inner counted | ended with nothing charged |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| bisect@curve_face/carrier_distance.rs:1250 | 64 | 10092 | 0 | 16.1 ms | 1 | 89.5 ns | 115 ns | 259 ns | 120 us | 2.89 | 1.34e+03 | 7.38 us, 16.6 us | 0% | 0, 0 ns |
| embedding | 65536 | 2 | 0 | 10.1 ms | 30 | 48.1 us | 641 us | 1.23 ms | 1.23 ms | 25.7 | 25.7 | 42 s, 80.9 s | 89% | 0, 0 ns |
| WITNESS_CELLS | 4096 | 2 | 0 | 5.95 ms | 1 | 2.81 ms | 2.97 ms | 3.14 ms | 3.14 ms | 1.12 | 1.12 | 12.2 s, 12.9 s | 0% | 0, 0 ns |
| volume.reading | none | 12 | 0 | 4.32 ms | 384 | 716 ns | 941 ns | 1.16 us | 1.16 us | 1.62 | 1.62 | 0 ns, 0 ns | 32% | 3781, 2.68 s |
| counter@blend/reach.rs:2772 | 4096 | 48 | 0 | 3.06 ms | 5 | 2.39 us | 2.47 us | 4.14 us | 474 us | 1.73 | 199 | 10.1 ms, 17 ms | 0% | 468, 244 us |
| embedding.walk | 65536 | 2 | 0 | 2.98 ms | 30 | 41.7 us | 144 us | 247 us | 247 us | 5.92 | 5.92 | 9.46 s, 16.2 s | 5% | 0, 0 ns |
| quad@props/quad/rotational.rs:2180 | none | 24 | 24 | 1.39 ms | 192 | 267 ns | 298 ns | 358 ns | 404 ns | 1.34 | 1.51 | 0 ns, 0 ns | 0% | 0, 0 ns |
| quad@props/quad/rotational.rs:2415 | 64000000 | 24 | 0 | 1.35 ms | 192 | 268 ns | 286 ns | 330 ns | 358 ns | 1.23 | 1.34 | 18.3 s, 21.1 s | 0% | 0, 0 ns |
| bisect@curves/on_carrier.rs:1057 | 4096 | 524 | 0 | 1.01 ms | 29 | 152 ns | 187 ns | 427 ns | 14.7 us | 2.8 | 96.3 | 765 us, 1.75 ms | 0% | 0, 0 ns |
| … 16 and more | | 144 | | | | 173 ns | 185 ns | 253 ns | 1.13 us | 1.46 | 6.54 | 758 us, 1.04 ms | | |
| quad@props/quad/rotational/torus_cover.rs:188 | 64000000 | 27 | 0 | 508 us | 384 | 31.6 ns | 42.9 ns | 80.3 ns | 141 ns | 2.54 | 4.47 | 2.75 s, 5.14 s | 0% | 0, 0 ns |
| line_patch::CELL_VISITS | 16384 | 36 | 0 | 46.2 us | 1 | 447 ns | 685 ns | 2.93 us | 5.49 us | 6.56 | 12.3 | 11.2 ms, 48 ms | 0% | 0, 0 ns |

bisect@curve_face/carrier_distance.rs:1250
   least     62.9 ns a step, 1 steps, 62.9 ns, answer, [(f64, f64)] m4_pr8_corpus::a_nodes_reads_evaluated_alone_are_the_whole_documents_results {'roots': 1}
   most       120 us a step, 1 steps, 120 us, answer, [(Sym<Interval>, Sym<Interval>)] the_lanes_record_alike_at_the_nominal_interval::vessel {'roots': 1}
   longest    120 us a step, 1 steps, 120 us, answer, [(Sym<Interval>, Sym<Interval>)] the_lanes_record_alike_at_the_nominal_interval::vessel {'roots': 1}
embedding
   least     48.1 us a step, 30 steps, 1.44 ms, holds, [Sym<Interval>] the_lanes_record_alike_at_the_nominal_interval::cup {'faces': 6, 'curved': 0, 'spline': 0, 'controls': 0, 'candidates': 18, 'splits': 12}
   most      1.23 ms a step, 7 steps, 8.64 ms, holds, [Sym<Interval>] the_lanes_record_alike_at_the_nominal_interval::vessel {'faces': 4, 'curved': 2, 'spline': 0, 'controls': 0, 'candidates': 7, 'splits': 0}
   longest   1.23 ms a step, 7 steps, 8.64 ms, holds, [Sym<Interval>] the_lanes_record_alike_at_the_nominal_interval::vessel {'faces': 4, 'curved': 2, 'spline': 0, 'controls': 0, 'candidates': 7, 'splits': 0}
WITNESS_CELLS
   least     2.81 ms a step, 1 steps, 2.81 ms, -, [Interval] the_lanes_record_alike_at_the_nominal_interval::vessel {}
   most      3.14 ms a step, 1 steps, 3.14 ms, -, [Interval] the_lanes_record_alike_at_the_nominal_interval::vessel {}
   longest   3.14 ms a step, 1 steps, 3.14 ms, -, [Interval] the_lanes_record_alike_at_the_nominal_interval::vessel {}
volume.reading
   least      707 ns a step, 384 steps, 271 us, -, [f64] m4_pr8_corpus::incremental_recompute_reuses_the_cone_complement {'faces': 4}
   most      1.16 us a step, 384 steps, 445 us, -, [f64] m4_pr8_corpus::a_nodes_reads_evaluated_alone_are_the_whole_documents_results {'faces': 4}
   longest   1.16 us a step, 384 steps, 445 us, -, [f64] m4_pr8_corpus::a_nodes_reads_evaluated_alone_are_the_whole_documents_results {'faces': 4}
counter@blend/reach.rs:2772
   least     2.37 us a step, 5 steps, 11.8 us, -, [] m4_pr8_corpus::incremental_recompute_reuses_the_cone_complement {}
   most       474 us a step, 5 steps, 2.37 ms, -, [] m4_pr8_corpus::incremental_recompute_reuses_the_cone_complement {}
   longest    474 us a step, 5 steps, 2.37 ms, -, [] m4_pr8_corpus::incremental_recompute_reuses_the_cone_complement {}
embedding.walk
   least     41.7 us a step, 30 steps, 1.25 ms, -, [Sym<Interval>] the_lanes_record_alike_at_the_nominal_interval::cup {'visited': 36, 'deepest': 1}
   most       247 us a step, 7 steps, 1.73 ms, -, [Sym<Interval>] the_lanes_record_alike_at_the_nominal_interval::vessel {'visited': 3, 'deepest': 0}
   longest    247 us a step, 7 steps, 1.73 ms, -, [Sym<Interval>] the_lanes_record_alike_at_the_nominal_interval::vessel {'visited': 3, 'deepest': 0}
quad@props/quad/rotational.rs:2180
   least      263 ns a step, 192 steps, 50.4 us, cap, [] m4_pr8_corpus::a_nodes_reads_evaluated_alone_are_the_whole_documents_results {}
   most       404 ns a step, 192 steps, 77.5 us, cap, [] m4_pr8_corpus::a_nodes_reads_evaluated_alone_are_the_whole_documents_results {}
   longest    404 ns a step, 192 steps, 77.5 us, cap, [] m4_pr8_corpus::a_nodes_reads_evaluated_alone_are_the_whole_documents_results {}
quad@props/quad/rotational.rs:2415
   least      265 ns a step, 192 steps, 50.8 us, open, [] m4_pr8_corpus::a_nodes_reads_evaluated_alone_are_the_whole_documents_results {}
   most       358 ns a step, 192 steps, 68.8 us, open, [] m4_pr8_corpus::incremental_recompute_reuses_the_cone_complement {}
   longest    358 ns a step, 192 steps, 68.8 us, open, [] m4_pr8_corpus::incremental_recompute_reuses_the_cone_complement {}
bisect@curves/on_carrier.rs:1057
   least      130 ns a step, 1 steps, 130 ns, -, [(f64, f64)] m4_pr8_corpus::incremental_recompute_reuses_the_cone_complement {'roots': 1}
   most      14.7 us a step, 1 steps, 14.7 us, -, [(f64, f64)] m4_pr8_corpus::incremental_recompute_reuses_the_cone_complement {'roots': 1}
   longest   1.13 us a step, 29 steps, 32.8 us, answer, [(f64, f64)] m4_pr8_corpus::incremental_recompute_reuses_the_cone_complement {'roots': 1}
quad@props/quad/rotational/torus_cover.rs:188
   least     29.8 ns a step, 384 steps, 11.5 us, floor, [] m4_pr8_corpus::exact_mass_pins_hold {}
   most       141 ns a step, 384 steps, 54.2 us, floor, [] m4_pr8_corpus::every_document_evaluates_green {}
   longest    141 ns a step, 384 steps, 54.2 us, floor, [] m4_pr8_corpus::every_document_evaluates_green {}
line_patch::CELL_VISITS
   least      342 ns a step, 1 steps, 342 ns, -, [f64] m4_pr8_corpus::incremental_recompute_reuses_the_cone_complement {}
   most      5.49 us a step, 1 steps, 5.49 us, -, [f64] m4_pr8_corpus::exact_mass_pins_hold {}
   longest   5.49 us a step, 1 steps, 5.49 us, -, [f64] m4_pr8_corpus::exact_mass_pins_hold {}
questions that charged nothing, of caps that no question above was charged to:
   volume.refine: 2175, 826 ms
   counter@ssi/certify.rs:1339: 1864, 15.2 ms
   counter@spline_trim/side.rs:1101: 36, 1.36 ms
   boundary_run: 4, 1.27 us
