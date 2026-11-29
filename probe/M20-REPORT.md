# M20 — the unlogged door over the driven documents

Tree: `boxfinish/probe-switch-off` (main merged, box arm off). Probe `k_stats::m20`: `unlogged` reads its scope's frame before dropping it and writes one line per door that held an escalation (ledger row, caller's line by `#[track_caller]`, document node, leaf); a second switch adds one line per F23 / F31 door call.
Populations: the tour's 4 drives (1,026 leaves), `editor-core`'s 312 drives (32,933 leaves), `m19_tilted_cut` at 4 widths; form reading OFF, and ON (`BOXFINISH_M16_ON=7`). Zero-width replay: the leaf lane once per drive over the root box collapsed to offset 0.
**Measured** unless marked *inferred*. Tabulators: `probe/m20/`.

## 0. Corrections to the brief's premises

- `k_stats::choose` returns no tie on a driven node, of either kind (no undecided straddle, no decided Zero), at any site, in any population: (c) has nothing to replay. The least-band outcomes are F31's compound readers under `unlogged("F31")`.
- The witness is never in band at an F23 door. A certified leaf holding an undecided F23 outcome has the witness's record because the witness, definite, and the leaf, undecided, take different paths that log alike (§3).
- Forwarding the door's escalations to its caller's frame changes nothing for F23 or F31: that frame is the cast ladder's own `detached` run, which drops them (§4). It bites on F41 and F43 only.
- The corpus shows no parted record with the reading ON; the parting is the tilted cut's alone.

## 1. Undecided inside the door, per row (reading OFF; ON in brackets where it differs)

| row, predicate, door's caller | band | tour | corpus | cut | on a node that built | what the caller does |
|---|---|---|---|---|---|---|
| F23 `side_at_infinity_winding`, `solid_contain::turned_inside` | 1e-9 | 11,212 | 1,389 [1,456] | 11 [49] | 11,212 / 1,278 / 7 | `Err` → `RayFault::InBand`; `aimed_ray` sets the aim aside, `cast_aims` takes the next |
| F31 `azimuth_near_cut_side`, `Azimuth::near` | least | 5,452 | 9,192 | 0 | all | `stable_azimuth_as` reads its second formula, as on Negative or Zero |
| F31 `period_near_mark`, `Period::near` | least | 5,537 | 2,200 | 0 | all | the astride pair's upper copy; NaN where none |
| F41 clearance engine, `Bound::run` | 1e-9 | 0 | 31 | 0 | all | none sees it: the engine's `BoundReport` is the outcome |
| F43 `segment_direction_axis`, `seg::axis_or` | least | 0 | 10 | 0 | none | `AxisUnsigned`, propagated: the node fails |

Invalid margins among F23's (the `atan2` over a box holding the origin, M17): 9,972 / 705 / 9. No undecided outcome: F20 (22,248 calls, at the f64 witness only), F24 (34,323 leaf calls), F48 (7,008), F38, F25.
The 15,307 and 12,215 least-band asks pass through the door: 10,989 on the tour's drive leaves (+4,316 inside its member replays), 11,392 on the corpus's, all `unlogged("F31")`.

## 2. Today's certified leaves that hold one, and (a) zero width

Finally certified: tour 213, corpus 694 [604], cut 101 [47]. Holding a dropped undecided outcome: tour **210** (F23 210, F31 168); corpus **100** (F23 90, F31 35, F41 10) [99]; cut 0. Their record equals the witness's (they certified).
(d) Member replays at f64, corners and three interior points: tour 2,310 of 2,310 equal, corpus 882 of 882; leaves holding none, 33 of 33 and 3,262 of 3,262. **No certificate found false today.**

| row | undecided at zero width | at the f64 witness | held by leaves / by narrowest leaves |
|---|---|---|---|
| F23 | 0 in every drive | 0 | tour 1,020 of 1,023 / 262 of 262; corpus 349 of 1,690 / 116 of 220 |
| F31 azimuth | 0 | 0 | tour 638 of 1,023 / 170 of 262; corpus 164 of 295 / 42 of 90 |
| F31 period | tour drive 4: all 89 (margins ±8e-11); elsewhere 0 | 0 (drive 4 reads exact Zero) | tour 831 of 1,024 / 171 of 263; corpus 170 of 295 / 48 of 90 |
| F41 | yes, all 4 drives (`cell_region_vertex_gap` at [−2e-16, 0.71]) | door not reached | 21 of 22 / 6 of 6 |
| F43 | 0 | 0 | 10 of 127 / 1 of 44 |

So F23 and F31's azimuth are width effects the budget does not reach on the tour; F41, and F31's period on tour drive 4, are ties no box decides.

## 3. Why a certified leaf that holds one has the witness's record

Call log: at `turned_inside` the face, at `Period::near` the copy `k`; one line at each ending of `side_reader::side_at_infinity` and for the walk's verdict in `validate::plus_v_errors`; witness, zero-width replay and every leaf.

- **F23: witness definite, the other path, the same log.** At the same node and face the witness read a definite sign at every undecided leaf call: tour (2,320 calls, 210 leaves) Negative 1,696, Positive 624; corpus (387) Positive 249, Negative 128, both 4, no call at that face 6. In band: 0.
  Witness: the cast answers (6 winding calls on a tour hole node). Leaf: `aimed_ray` sets the aim aside and `cast_aims` takes the next. On all 420 such tour nodes the cast ends `Rays::Unread`, 4 aimed, 4 set aside, and `side_at_infinity` reads its `volume` closure: the walk's `PlusVVerdict`, a decided `Pass`, as `SolidContainment::Out`; it then logs `side_read` Positive (`k_stats::answered`), which is what the witness's cast logs.
  Corpus (three tests traced, 93 certified leaves): both endings occur, the fallback's decided `Pass` (8 nodes) and a later aim's cast (4). No certified leaf has a fallback verdict that is undecided or absent: the three found (`Undecided`, fallback refuses) are on leaves that fail that node and bisect.
- **F31: a door the witness never reaches**, except one drive. In tour drive 1 neither the witness nor the zero-width replay makes any F31 call; the leaf's come from `solid_contain::ray_crossings` → `curved_edges::passes` → `Curve3::foot_within` → `param_near` → `Azimuth::near` under `aimed_ray` (two backtraces sampled, the rest *inferred*): inside the casts that are then set aside. Corpus: no witness call from that site on that node, 1,416 + 256 of them.
  Tour drive 4 is the tie: the same 296 and 504 calls on two nodes at witness, zero width and leaf; the witness reads exact Zero at each of the 89 and takes copy k = 0 (75), 1 (12), −1 (2); the leaf, undecided, takes the same k.
- **F41**: the engine does not run at the f64 witness (the assertion is refused there) and its node is no row of the certifying vector. **F43**: no certified leaf holds it.
- **The tilted cut's 38 parted leaves (ON)**: one undecided F23 call each; the witness read Negative at that face (11v3 on 36, 3v1 on 2); the next aim's winding calls are at the same faces with the opposite signs, and that aim's cast logs differently: the record parts.

## 4. The switches

Plain = `unlogged` hands its escalations to its caller's frame. Note = the door leaves a note on the node and `classify_replay` bisects a record that parts with no turned decision when a note sits at or before the first differing node. Deep = a door's undecided outcome makes its node undecided to `classify_replay` wherever the caller sits; added because plain is absorbed (for F23 and F31 the caller's frame is the `detached` run under `ladder::climb_evidence`, *inferred* from the backtrace).
Cells: certified volume in root boxes, leaves certified, leaf time. Tour = its first drive (under deep the tour stops after it). Corpus = without the two clearance drives that never end. n/m = not run.

| population | today | plain | note | deep | deep, F31 exempt | deep, F31 + F41 exempt |
|---|---|---|---|---|---|---|
| tour OFF | 0.9526, 211, 387 s | same, 391 s | same, 372 s | 0.5000, 1, 339 s | 0.5000, 1, 368 s | 0.5000, 1, 344 s |
| tour ON | 0.9526, 211, 621 s | n/m | same, 650 s | 0.5000, 1, 756 s | n/m | n/m |
| corpus OFF | 232.7125, 691, 521 s | 230.2730, 666, 531 s | same, 518 s | 229.0152, 665, 564 s | 229.0152, 665, 559 s | 230.6246, 673, 592 s |
| corpus ON | 232.7125, 601, 798 s | n/m | same, 829 s | 229.0074, 571, 881 s | n/m | n/m |
| cut OFF | 2.8281, 101 | n/m | same | same | same | same |
| cut ON | 0.7148, 47, 38 flips | n/m | 3.8594, 110, no flip | 3.8594, 110, no flip | n/m | n/m |

- **Plain** changes no leaf on the tour (1,026 of 1,026) and none for F23 or F31 on the corpus. It bites on F41 (four clearance drives lose 0.625, 0.984, 1 and 1 of their certified volume) and F43 (the drive of `an_undecided_axis_sign_reaches_the_driver_as_a_cue_to_bisect` fails).
- **F41 is the row no box decides.** Under plain and deep, `equal_over_a_clearance_is_violated_off_either_bound` and `the_at_least_arm_reads_violated_off_the_faces_upper_end` bisect without end on `cell_region_vertex_gap`: 8,240 leaves each under plain, widths 4e-15, still splitting when stopped by hand (3,647 each under deep at the 430 s watchdog); today each certifies its root. The other two clearance drives lose 0.625 and 0.984 of their volume to `Budget`. With F41 exempt all four are as today and no drive runs away.
- **Note**: nothing changes with the reading OFF (no record parts anywhere). ON it changes the tilted cut alone and reproduces M19a item 3: all 38 parted leaves carry an F23 note and bisect; the parted interval certifies in leaves of width 0.0125 at every half-width; corpus and tour are unchanged.
- **Deep, (b).** Tour: all 210 certified leaves that hold a dropped outcome end at `Budget`; 1,020 of the first drive's 1,023 leaves bisect on a door note (F23 on every one; F31's comes first on 14); certified volume 0.9526 → 0.5.
  Corpus, today's certified leaves by row held: F23 alone (55) → 22 certified again at narrower widths, 1 partly, 32 at `Budget` (volume 4.2207 → 4.0078); F23 with F31 (35) → all at `Budget` (1.875 → 0); F41 (10) → 8 at `Budget`, 2 in the drives that never end (3.6094 → 0); holding none (594) → the same leaf.
  Exempting F31 changes nothing: every certified leaf that holds F31 holds F23. Exempting F41 as well returns the ten F41 leaves and leaves F23's losses as they are.
- **(d) Members** of every certified leaf under each switch, corners and interior: all equal. Deep: corpus 3,622 of 3,622 (360 on 72 newly certified boxes), ON 3,152 of 3,152, tour 11 of 11; note, cut ON, 550 of 550 (380 new). **No unequal member under any switch.**
- Zero-width replay: under plain and deep 4 more corpus drives bisect at zero width (the F41 drives); under plain so does tour drive 4 (the F31 tie).

## 5. Not measured

- (c): no tie occurs, so no candidate was forced. Tour drives 2 to 4 under deep (the tour stops after the first). Plain with the reading ON.
- The member replays' own door outcomes (they hold undecided F23 and F31 lines, some with interval margins, though each replay's vector equals the witness's).
- Callers of the corpus's F31 doors (the tour's were sampled by backtrace).
- The corpus has 30 failing tests under the probe's environment in every run (the M19 set); plain has 35 and deep 33, the additions being tests of the drives named above (two of them stopped by hand or by a 420 s watchdog); deep with F41 exempt has the 30.
- Door lines are attributed by a thread-local leaf label and cut at the leaf's end line (an earlier count without the cut was corrected); a node evaluated on another thread inside a leaf would be missed, and the tour's per-leaf counts show none.
- The call log is kept gzipped; several raw outputs were deleted when the container's disk filled, after tabulation.
