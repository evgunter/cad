# M29 — which of tier 3's lifts a driven document's leaf pays for

Reach-census lane, 2026-12-06. Tree: `main` at `e6f43bfca9` plus probe counters behind
`M29=1` (branch `boxfinish/reach-census`; `crates/geom-core/src/m29.rs` and hooks listed
below). **Measured** unless marked. Raw lines: `probe/m29/{tour,corpus,tilted}.m29.gz`;
tabulator `probe/m29/tab.py`; corpus module list `probe/m29/corpus-modules.txt`.

## Instrument (what is counted, and what it cannot see)

- **Lift crossings**: `Interval::from_certified` (`#[track_caller]`), `lift::Bracket`, the
  sealed `lift::Certified` / `CertifiedNoting` sites (wrapped in `lift::Tagged`, a
  pass-through lift that tags the site), the function-path uses of `from_certified`
  (rewritten as closures, so the site reports its own line), the `from_computed`
  re-entries L6/L7 (`props.rs` deciding walk, quadrature contribution, `mid_pad` fold) and
  `eval/wire.rs:461`. Each crossing is classed: zero width; width whose `Sym` expression
  reaches a parameter whose bracket has width (**PARAM**, "width from the document's
  parameters"); width with an expression that reaches no wide parameter (rounding); width
  reaching an opaque/hull/free node; width with no expression at all (a second lift of a
  value already plain `Interval`).
- **Undecided reads**: every `k_stats` classification that comes back indeterminate, by
  predicate and by the scalar it was read at (`sym`, plain `interval`, `f64`).
- **The deciding escalation**: the first escalation on the deciding node's log
  (`drive::log_read`), the one that makes a leaf bisect or refuse as a sliver.
- **Members**: for each leaf that is not certified and crossed a lift at PARAM width, the
  document rebuilt at `f64` at the box's centre and every corner (2^d, d ≤ 3), recording
  each predicate's outcomes (negative / zero / positive / undecided). Budget per drive:
  tour 120 leaves, tilted cut 64, corpus 12.
- **Pair reads** (addendum 3): every `Sym` `lo`, `hi`, `certified_bracket`, `is_bounded`,
  `is_poison`, `told_reading` (`#[track_caller]`, by reader file) and every lift of a
  `Sym`, with the distinct expression nodes read, per leaf; "prune" readers are `bvh`,
  `topo::boxes`, `geom::curves::boxes`, separation and `aabb` files.
- Inert: the probe reads values and counts. With `M29=1` the corpus ran 457 passed, 3
  failed, and the same 3 fail on clean `main` (built separately:
  `m10_sym_drive_memo_interval::every_leaf_reports_one_column_…`,
  `sym_9_retry_interval::sym_9_the_drive_writes_the_ladders_receipt`,
  `witness_premises_rows::a_point_replay_states_the_witnesss_vector_on_curved_documents`);
  the bit-exact golden drive rows pass with it on.
- Cannot see: a node served from the drive's node store is not recomputed, so its
  crossings count once, in the leaf that computed it; a leaf that bisects on a FAILED node
  (no escalation on its log) has no deciding read to attribute.

## Populations

| population | drives | leaves | certified | bisect | refused |
|---|---|---|---|---|---|
| tour, `demo-tour certified` (now runs past chaintol) | 5 | 1,027 | 214 | 813 | – (budget refusals are not replayed) |
| editor-core corpus: the 54 driving modules' default tests, one test at a time | 331 | 35,477 | 1,426 | 33,059 | 991 |
| M19's tilted cut on main, ±0.05 / 0.1 / 0.2 / 0.4, 64 leaves | 4 | 288 | 127 | 161 | 0 |

(Tilted cut on main: ±0.05 certifies whole in 8 leaves, ±0.1 and ±0.2 certify whole, ±0.4
45 certified / 19 refused.)

## Part 1 — crossings per lift: all / at PARAM width / leaves at PARAM width

| lift (census id) | kind | tour | corpus | tilted |
|---|---|---|---|---|
| L1 quad lane (`props.rs:7541` field; check 7/10) | a bound read against a sign | 1,052 / 88 / 1 | 119,574 / 4,960 / 159 | 85,752 / 6,952 / 288 |
| L2 loop winding | exact fact | 0 | 0 | 0 |
| L3 clearance engine (`certified_lift`) | bound (cell decisions) | 0 | 8,200 / 70 / 22 | 0 |
| L4 injective (own lifts) | exact fact | 0 | 0 | 0 |
| L5 cell region | bound | 0 | 2,728 / 0 / 0 | 0 |
| L6 / L7 (`from_computed` of volume, quadrature) | number back | never reached | never reached | never reached |
| G1 section_bounds, G2 ssi, G4 spline_face | bound / prune | 0 | 0 | 0 |
| G3 carrier_net (`lift_v`, `harmonic`) | exact fact by a bound (incidence) | 177,928 / 34,440 / 358 | 1,948,148 / 219,623 / 3,340 | 448,416 / 43,861 / 288 |
| G5 pcurve_cache (twin span hulls) | exact fact by a bound (incidence) | 2,389,720 / 16,400 / 358 | 23,749,414 / 22,456 / 343 | 109,170 / 0 / 0 |
| `within_band::measured_miss` (not in the census list) | exact fact by a bound (incidence) | 51,104 / 19,680 / 358 | 3,181,772 / 466,392 / 3,470 | 873,072 / 126,528 / 288 |
| `edge_nurbs::line_plane_ends` (not in the census list) | exact fact by a bound (incidence) | 2,688 / 0 / 0 | 1,538,712 / 173,560 / 2,802 | 452,704 / 56,000 / 288 |
| W `wire.rs:461` clearance bounds | number into a bound | 0 | 114 / 0 / 0 | 0 |
| `geom/net.rs:171`, `geom-core/spline/blossom.rs:198` | second lifts | 1.1 M / 1.7 M, never PARAM | 8.7 M / 13.5 M, never PARAM | never PARAM |

G5's second lifts (no expression): 1.14 M / 11.35 M / 27 k.

**Kinds, corrected against the code.** The live lifts are the *incidence certificates*:
`carrier_net` (a carrier as a net so the composite bounds `S(P(t)) − C(t)`),
`within_band::measured_miss` (an edge point's distance floor from its face decided past the
band), `edge_nurbs::line_plane_ends` and `pcurve_cache`'s twin span hulls (`|f|` of a
pcurve on its surface). Each states an exact fact (this edge lies on this face, which holds
at every member) certified by a bound, so in the designers' three kinds they go with
`injective` and the winding, not with the bound/prune lanes. The quad lane decides a sign
(`positive_volume_exact`, the roles) on a volume enclosure: a bound read against a sign,
not a number handed back. The number-back routes (L6, L7) were not reached by any leaf.

## Part 2 — what the lanes concluded at the leaves that crossed at width

- **No incidence lane (G3, G5, `within_band`, `edge_nurbs`) left an undecided read** in
  any leaf of any population. Wherever a leaf crossed them at width and was not certified,
  it was decided elsewhere, by a read at `Sym`.
- Outside the expression-off rows, only three predicates are ever undecided at plain
  `Interval` inside a leaf:
  - `cell_region_vertex_gap`: 62 reads in 21 corpus leaves;
  - `clearance_margin`: 54 reads in 21 corpus leaves (L3);
  - `positive_volume_exact`: 4 reads in 4 tilted-cut leaves (L1).
  Tour: none.
- **The price of a lift** (deciding read inside a lifted lane, and every sampled member
  answers):
  - Tilted cut, L1: **4 leaves**, the roots ±0.2 and ±0.4 and ±0.4's two halves.
    `positive_volume_exact` reads one sign, clear of the band, at the centre and both ends
    of every one of them, so this is width that subdivision cures. They cost 4 splits; no
    verdict depends on them.
  - Corpus, L3: **11 leaves**, all in
    `m10_6_clearance_assertion_interval::{the_drive_answers_each_certified_leaf_through_the_assertion,
    an_undecided_clearance_is_not_split_on_a_variable_beside_it}`. Their members could not
    be tested: the clearance lane does not run at `f64`, so `clearance_margin` is not asked
    at a point member. Unknown whether the members answer.
  - Tour: **0**.
- Leaves that crossed at width and did not certify bisect on a `Sym` read (counts with
  members run):
  - tour: `assert_bound` 257, `curve_carrier_gap` 1;
  - corpus: `assert_bound` 280, `curve_pair_pose_clear` 60, `extrusion_normal_component`
    102, `segment_gap` 49, `arc_span` 32, `carrier_line_circle` 30, and smaller;
  - tilted: `side_at_infinity_edge` 83, `bool_join_nearest` 47, and smaller.
  These are the read door's ground, not a lift's.

## Addendum 2 — the deciding quantity at the members (leaves with members run)

- Clear of the band, one sign at every member (width that subdivision cures):
  - corpus `curve_pair_pose_clear` 60;
  - tilted `side_at_infinity_edge` 83, `positive_volume_exact` 4,
    `bool_pierce_sector_side_curved` 2, `plane_eq_parallel` 2.
- Both signs across the members (a real crossing inside the leaf):
  - tour `assert_bound` 99;
  - corpus `assert_bound` 261, `extrusion_normal_component` 85, `segment_gap` 39,
    `carrier_line_circle` 30, `name_frag_on_member_edge` 12;
  - tilted `bool_join_nearest` 47, `enters_material` 5.
- Inside the band at every member (an exact fact read wide): corpus `arc_span` 32,
  `collinear_overlap` 9, `carrier_matches_mapped_source` 7, `carrier_endpoint_end` 7,
  `line_span` 2. All are `Sym` reads, not lifted lanes.
- Mixed (clear at some members, in the band at others): tour `assert_bound` 21; corpus
  `assert_bound` 40, `extrusion_normal_component` 18, `segment_gap` 10; tilted
  `curve_carrier_gap` 1.
- The one lifted-lane decider with members run (`positive_volume_exact`) is "clear". None
  is "inside the band".

## Part 3 — bisections that start at an undecided read inside a lifted lane

| population | bisections | deciding read at plain `Interval` | of which a lifted lane | of which the expression-off mode |
|---|---|---|---|---|
| tour | 813 | 0 | 0 | 0 |
| corpus | 33,059 | 1,160 | 11 (L3 `clearance_margin`) | 1,149* |
| tilted | 161 | 4 | 4 (L1 `positive_volume_exact`) | 0 |

\* 1,149 = `path_fillet_joint_turn` 1,023 + `carrier_endpoint_end` 126, all in three rows
that drive with `SymbolicDials::off()`:
`m10_7_r2_probes_interval::r2_a_zero_term_budget_reproduces_the_tier_off_verdict`,
`m10_3_driver_interval::the_tier_off_reproduces_the_pre_e12_refusal` and
`m10_4_stackup_interval::no_drive_or_a_refused_nominal_marks_local_only_and_gates_nothing`.

Of the corpus's other bisections:
- 4,222 decide at `Sym`;
- 27,632 bisect on a failed node with no escalation on its log, and these leaves have no
  undecided read at all. 27,579 of them crossed no lift at width. The other 53 are Extrude
  and Loft failures in `contradiction_corpus` (29), `m10_sym_drive_memo` (20) and
  `e6_split_reads` (4); their failure class was not recorded.

## Addendum 3 — bracket reads of pair values (`Sym`) per leaf

| population | reads / leaf: median, mean, max | distinct nodes / leaf: median, mean, max | reads per distinct node | prune readers |
|---|---|---|---|---|
| tour | 262, 2,356, 161,041 | 90, 456, 11,018 | 5.2 | 192 reads, 36 nodes in all |
| corpus | 9, 1,577, 187,588 | 3, 149, 13,801 | 10.6 | 9,912 reads, 2,301 nodes in all |
| tilted | 74,082, 67,768, 74,950 | 7,491, 7,136, 7,515 | 9.5 | 0 |

- **By kind (corpus):** `is_poison` 12.9 M, `certified_bracket` 11.0 M, `lo` 7.6 M, `hi`
  7.6 M, `is_bounded` 7.2 M, lift 6.7 M, `told_reading` 3.1 M; 56.0 M in all.
- **Readers by file (corpus):** `within_band` 12.4 M, `pcurve_cache` 9.8 M, `real.rs`'s
  generic defaults 8.8 M, `carrier_net` 8.1 M, `linalg/vec` 6.7 M, `edge_nurbs` 6.0 M,
  `rigid_motion` 2.2 M, `unit_vec` 0.9 M, `expr` 0.4 M.
- **What this means for the memo:** the box tree's reads are negligible, under 0.02 %. A
  per-node per-leaf memo of the pair's bracket would answer 5 to 11 reads per node it
  computes. The readers are the incidence lanes and the linear algebra under them.

## Not run, and least sure

- Not run:
  - the slow set and the `#[ignore]` probes, which include ~10 of the off-mode drive rows;
  - the nightly drives `tests/chaintol.rs` (2–4 links);
  - Python;
  - member rebuilds beyond the per-drive budgets: 1,565 corpus leaves were skipped and 137
    tour leaves.
- Least sure:
  - the store's effect on counts: a served node's lift is counted once;
  - the 11 clearance leaves, whose members cannot answer at `f64`;
  - whether the incidence lanes' width ever costs a certificate on a curved document with
    a wider box than these. None of the drives here has one; the tilted cut is planar.
