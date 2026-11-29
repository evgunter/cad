# M20 — the unlogged door over the driven documents

Tree: `boxfinish/probe-switch-off` (main merged, box arm off). Probe `k_stats::m20`: `unlogged`
reads its scope's frame before dropping it and writes one line per door that held an escalation
(ledger row, caller's line by `#[track_caller]`, document node, leaf); with a second switch, one line
per F23 / F31 door call. Populations: the tour's 4 drives (1,026 leaves), `editor-core`'s 312 drives
(32,933 leaves), `m19_tilted_cut` at 4 widths; form reading OFF, and ON (`BOXFINISH_M16_ON=7`).
Zero-width replay: the leaf lane once per drive over the root box collapsed to offset 0.
**Measured** unless marked *inferred*. Tabulators and the switch list: `probe/m20/`.

## 0. Corrections to the brief's premises

- `k_stats::choose` returns no tie on a driven node, of either kind (no undecided straddle, no
  decided Zero), at any site, in any population. (c) has nothing to replay. The least-band outcomes
  are F31's compound readers under `unlogged("F31")`.
- The witness is never in band at an F23 door. A certified leaf that holds an undecided F23 outcome
  has the witness's record because the witness, definite, and the leaf, undecided, take different
  paths that log alike (§3), not because both read a tie.
- Forwarding the door's escalations to its caller's frame changes nothing for F23 or F31: the
  caller's frame is the cast ladder's own `detached` run, which drops them (§4). It bites only on
  F41 and F43.
- The corpus shows no parted record with the reading ON; the parting is the tilted cut's alone.

## 1. Undecided inside the door, per row (reading OFF; ON in brackets where it differs)

| row, predicate, door's caller | band | tour | corpus | cut | on a node that built | what the caller does |
|---|---|---|---|---|---|---|
| F23 `side_at_infinity_winding`, `solid_contain::turned_inside` | 1e-9 | 11,212 | 1,389 [1,456] | 11 [49] | 11,212 / 1,278 / 7 | `Err` → `RayFault::InBand`; `aimed_ray` sets the aim aside, `cast_aims` takes the next |
| F31 `azimuth_near_cut_side`, `Azimuth::near` | least | 5,452 | 9,192 | 0 | all | `stable_azimuth_as` reads its second formula, as on Negative or Zero |
| F31 `period_near_mark`, `Period::near` | least | 5,537 | 2,200 | 0 | all | the astride pair's upper copy; NaN where none |
| F41 clearance engine, `Bound::run` | 1e-9 | 0 | 31 | 0 | all | none sees it: the engine's `BoundReport` is the outcome |
| F43 `segment_direction_axis`, `seg::axis_or` | least | 0 | 10 | 0 | none | `AxisUnsigned`, propagated: the node fails |

Invalid margins among F23's (the `atan2` over a box holding the origin, M17): 9,972 / 705 / 9.
No undecided outcome: F20 (22,248 calls, at the f64 witness only), F24 (34,323 leaf calls), F48
(7,008), F38, F25. The 15,307 and 12,215 least-band asks pass through the door: 10,989 on the tour's
drive leaves (+4,316 inside its member replays), 11,392 on the corpus's, all `unlogged("F31")`.

## 2. Today's certified leaves that hold one, and (a) zero width

Finally certified: tour 213, corpus 694 [604], cut 101 [47]. Holding a dropped undecided outcome:
tour **210** (F23 210, F31 168); corpus **100** (F23 90, F31 35, F41 10) [99]; cut 0. Their record
equals the witness's (they certified). (d) Member replays at f64, corners and three interior points:
tour 2,310 of 2,310 equal, corpus 882 of 882; leaves holding none, 33 of 33 and 3,262 of 3,262.
**No certificate found false today.**

| row | undecided at zero width | at the f64 witness | held by leaves / narrowest leaves |
|---|---|---|---|
| F23 | 0 in every drive | 0 | tour 1,020 of 1,023 / 262 of 262; corpus 349 of 1,690 / 116 of 220 |
| F31 azimuth | 0 | 0 | tour 638 of 1,023 / 170 of 262; corpus 164 of 295 / 42 of 90 |
| F31 period | tour drive 4: all 89 (margins ±8e-11); elsewhere 0 | 0 (drive 4 reads exact Zero) | tour 831 of 1,024 / 171 of 263; corpus 170 of 295 / 48 of 90 |
| F41 | yes, all 4 drives (`cell_region_vertex_gap` at [−2e-16, 0.71]) | door not reached | 21 of 22 / 6 of 6 |
| F43 | 0 | 0 | 10 of 127 / 1 of 44 |

So F23 and F31's azimuth are width effects that the budget does not reach on the tour; F41, and
F31's period on tour drive 4, are ties no box decides.

## 3. Why a certified leaf that holds one has the witness's record

One line per F23 / F31 door call (at `turned_inside` the face; at `Period::near` the copy `k`), for
the f64 witness, the zero-width replay and every leaf; one line at each ending of
`side_reader::side_at_infinity` and for the walk's verdict in `validate::plus_v_errors`.

- **F23: witness definite, the other path, the same log.** At the same node and face the witness
  read a definite sign at every undecided leaf call: tour (2,320 calls, 210 leaves) Negative 1,696,
  Positive 624; corpus (387) Positive 249, Negative 128, both 4, no call at that face 6. In band: 0.
  Witness: the cast answers (6 winding calls on a tour hole node). Leaf: `aimed_ray` sets the aim
  aside and `cast_aims` takes the next; on all 420 such tour nodes the cast ends `Rays::Unread` with
  4 aimed and 4 set aside, and `side_at_infinity` reads its `volume` closure, the walk's
  `PlusVVerdict`, a decided `Pass`, as `SolidContainment::Out`. It then logs `side_read` Positive
  (`k_stats::answered`), which is what the witness's cast logs. On the corpus (three tests traced,
  93 certified leaves) both endings occur: the fallback's decided `Pass` (8 nodes), a later aim's
  cast (4). No certified leaf has a fallback verdict that is undecided or absent; the three found
  (`WALKED Undecided`, fallback refuses) are on leaves that fail that node and bisect.
- **F31: a door the witness never reaches**, except one drive. In tour drive 1 neither the witness
  nor the zero-width replay makes any F31 call; the leaf's come from `solid_contain::ray_crossings` →
  `curved_edges::passes` → `Curve3::foot_within` → `param_near` → `Azimuth::near` under `aimed_ray`
  (two backtraces sampled, the rest *inferred*): inside the casts that are then set aside. Corpus:
  no witness call from that site on that node, 1,416 + 256 of them. Tour drive 4 is the tie: the
  same 296 and 504 calls on two nodes at witness, zero width and leaf; the witness reads exact Zero
  at each of the 89 and takes copy k = 0 (75), 1 (12), −1 (2); the leaf, undecided, takes the same k.
- **F41**: the engine does not run at the f64 witness (the assertion is refused there), and its
  node is no row of the certifying vector. **F43**: no certified leaf holds it.
- **The tilted cut's 38 parted leaves (ON)**: one undecided F23 call each; the witness read Negative
  at that face (11v3 on 36, 3v1 on 2); the next aim's winding calls are at the same faces with the
  opposite signs, and that aim's cast logs differently: the record parts.
