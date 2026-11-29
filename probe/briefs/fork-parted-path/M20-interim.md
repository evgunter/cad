M20 interim note: items 1, 2 and (a) (probe lane). Tree: `boxfinish/probe-switch-off` (main merged, box arm off) plus a probe in `k_stats::unlogged` that reads the scope's frame before it is dropped and writes one line per door that held an escalation, with the ledger row, the caller's line (`#[track_caller]`), the document node and the leaf. Populations: the tour's 4 drives (1,026 leaves), `editor-core`'s 312 drives (32,933 leaves replayed), `m19_tilted_cut` at 4 widths; form reading OFF and ON. Zero-width replay = the leaf lane (`Sym<Interval>`) run once per drive over the root box with every varying axis collapsed to offset 0. All measured unless marked. Forwarding / note / exempt-F31 switch runs are under way (items 3, 4, b, d-under-switch).

CORRECTIONS TO THE BRIEF'S PREMISES FIRST
- `k_stats::choose` returns NO tie on a driven node, of either kind: no undecided straddle and no decided Zero, at any `choose` site, in any population, off or on. So (c) has nothing to replay; the least-band outcomes are all F31's COMPOUND readers under `unlogged("F31")`, not `choose`.
- Rows with an undecided outcome inside the door on a driven leaf are four: F23, F31, F41, F43. F20 (20,124 + 2,124 calls, at the f64 witness only), F24 (22,011 + 12,312 leaf calls), F48 (2,892 + 4,116), F38, F25: none.
- The corpus shows no parted record with the reading ON (0 of 32,523 leaves); the parting is the tilted cut's alone (38 leaves ON, 0 OFF).

1. UNDECIDED INSIDE THE DOOR, PER ROW (leaf doors: tour / corpus / cut, reading OFF; ON in brackets where it differs)
- F23 `side_at_infinity_winding`, `solid_contain::turned_inside` (band 1e-9/1e-8): 13,532 / 1,412 [1,479] / 11 [49]. On a node that then built: 13,532 / 1,288 [1,299] / 7 [45]. Invalid margin (the `atan2` over a box holding the origin): 11,681 / 713 / 9. Caller: the `Err` becomes `RayFault::InBand`, `aimed_ray` sets the aim aside and `cast_aims` takes the next aim (another path; M19a).
- F31 `azimuth_near_cut_side`, `Azimuth::near` (least band): 6,652 / 9,192 / 0, all on nodes that built. Caller: `stable_azimuth_as` reads the second formula (`atan2(−y, −x) + π`) on `Err` as on Negative or Zero; a value, no failure.
- F31 `period_near_mark`, `Period::near` (least band): 6,495 / 2,200 / 0, all built. Caller: `Err(WalkStop { astride })` takes the astride pair's upper copy, NaN where there is none; a value, no failure.
- F41, the clearance engine `Bound::run` (band): 0 / 31 / 0, all built, on assertion nodes of four `m10_6` / `m10_5` drives (`cell_region_vertex_gap`, `clearance_margin`). Caller: none sees it; the engine's `BoundReport` is the outcome.
- F43 `segment_direction_axis`, `seg::axis_or` (least band): 0 / 10 / 0, none built: the `Err` is `AxisUnsigned`, propagated, and the node fails (one drive, `an_undecided_axis_sign_reaches_the_driver_as_a_cue_to_bisect`).
- The 15,307 and 12,215 least-band asks: yes, they pass through the door: tour 13,147 on drive leaves (+2,158 in work the tour does between drives), corpus 11,392 on drive leaves, all `unlogged("F31")`.

2. TODAY'S CERTIFIED LEAVES HOLDING ONE (leaves the drives finally certify: tour 213, corpus 694 [604 ON], cut 101 [47])
- tour: 210 of 213 (F23 210, F31 168). corpus: 100 of 694 (F23 90, F31 35, F41 10) [ON 99 of 604: F23 89]. cut: 0.
- Record equal to the witness's: all, by `classify_replay`'s own comparison (they certified); confirmed.
- (d, today, no switch) member replays at f64, corners and three interior points: tour holding leaves 2,310 of 2,310 equal; corpus 882 of 882 (F23 828, F31 385, F41 54); leaves holding none 33 of 33 and 3,262 of 3,262. No unequal member: no certificate found false today.

(a) ZERO WIDTH, PER ROW
- F23: 0 undecided at zero width in every drive (3,242 + 116 + 120 door calls there), 0 at the f64 witness. A width effect. But not one narrowing reaches inside the budget on the tour: 1,020 of 1,023 leaves hold it and all 262 narrowest leaves do; corpus 358 of 1,690 leaves in its 21 drives, 116 of 220 narrowest.
- F31 `azimuth_near_cut_side`: 0 at zero width, 0 at the witness. Width effect; held by 639 of 1,023 tour leaves, 171 of 262 narrowest; corpus 164 of 295 leaves in 9 drives, 42 of 90 narrowest.
- F31 `period_near_mark`: MIXED. Tour drive 1 and the corpus: 0 at zero width (6,406 and 2,200 leaf outcomes). Tour drive 4 (one leaf): 89 at its leaf and the same 89 at zero width, margins like [−2.7e-15, 4.0e-15]: a tie no box decides. That drive ends at `Budget` OFF and certifies ON.
- F41: undecided at zero width too in all 4 of its drives (5 doors there against 31 on leaves; `cell_region_vertex_gap` at [−2e-16, 0.71]): no box decides it; 21 of 22 leaves hold it.
- F43: 0 at zero width; 10 of 127 leaves, 1 of 44 narrowest.

NOT MEASURED / CAVEATS: "at zero width also" is matched per drive by row, site and predicate, not ask by ask. The node label is a thread-local set by `eval`'s node step; every leaf ran one evaluation (evals=1), so no door line is from a retry. Door lines written between drives (other lanes of the tour and of some tests) are excluded from every count above. The corpus run has the same 30 failing tests as the M19 corpus run (probe env, not the door probe). Probe: `k_stats::m20`, commit on `boxfinish/probe-switch-off` (pushed next); sinks under tr21 in the lane's scratch.

M21's corpus and cut figures came with the same runs (certified volume is unchanged by the reading over the corpus, 235.71 of root volumes both ways with 694 → 604 leaves; the tilted cut's falls 2.83 → 0.71 of 4); they go in M21's note with the tour's.
