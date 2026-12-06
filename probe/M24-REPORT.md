# BOXFINISH M24 — what a drive pays per leaf with the node store on main, and the tier-3 row's table (2026-12-06)

Probe: `boxfinish/probe-4`, cut from `origin/main` `c3b07ca163` (PR 7850's node store on it). Instruments, env-gated and
hand-written (none cherry-picked; the probe-switch-off branch's had drifted from main):
- the box arm off as a cargo feature, `topo/probe-box-arm-off` (forwarded by `pncad`, `sweep`, `demo-tour`): `Interval` and
  `Sym<T>` take the `f64` arm's shape (`Leaf = AtRestBody`, `TAKE_FINISHES = false`, the finish at the door). Two sweep test
  files that name the box lane's `Replay` type are gated out of the arm-off build (`a_boxed_motion_moves_a_finished_body`,
  `an_aimed_ray_keeps_its_line_over_a_box`).
- `BOXFINISH_STORE=nodes|table|off` overrides `DriveConfig::memo` (store off = `MemoDial::Table`); `BOXFINISH_SERIAL=1` sets
  `parallel = false`.
- `BOXFINISH_P4=<file>`: a DRIVE line per drive (leaves, verdict, certified/refused box-set hashes, accounting, total, wall,
  summed leaf time, store entries, ns in `NodeStore::take` and `settle`); a LEAF line per leaf (ns, verdict, refusal text);
  in a serial drive a NODE line per node run (outcome served / built under a claim / built with no key, ns, ns inside
  `AtRestBody::validate{,_assembled}` = the finish, ns inside `Sym::sign_within` and inside its ladder, the store key's four
  parts, and hashes of the result's `Debug`: payload, log (verdicts, escalations, marks), record); per drive, every `Sym`
  decision aggregated by (predicate, node kind, build/finish, outcome) and the ten slowest. Serial runs use
  `RAYON_NUM_THREADS=1` so a pool thread's decision is its node's.
- Build: ci.yml's env (opt 1, line-tables-only, LTO off, the opt-0 integration wrapper), `CARGO_INCREMENTAL=0`. The box: 4
  cores, 15 GB, nothing else running during any timed run. All numbers measured unless marked "read".

## M24a — what a drive still pays per leaf

### The tour (`demo-tour certified`), its first drive (the two-hole plate study)
| | arm on, store on | arm on, store off | arm off, store on | arm off, store off |
|---|---|---|---|---|
| replays / final leaves | 1,023 / 512 | same | same | same |
| certified / refused (class) | 211 / 301 (Budget) | same | same | same |
| certified fraction | 0.949069 | same | same | same |
| wall, 4 threads | 8.07 s | 29.56 s | 17.90 s | 73.54 s |
| summed leaf time | 30.3 s | 115.2 s | 66.6 s | 286.8 s |
| node runs asked / served / built | 11,253 / 8,100 / 3,153 | 11,253 / 0 / 11,253 | 11,253 / 8,100 / 3,153 | 11,253 / 0 / 11,253 |
| drive total sym / num / frozen | 99,719 / 103,455 / 8 | same | 196,483 / 283,018 / 428 | same |
| whole command | 61.2 s, exit 0 | 83.8 s, exit 0 | 112.6 s, exit 101 | 171.5 s, exit 101 |
- Store on against off: the certified and refused box sets (hashed), the accounting and the drive total are identical in
  both arms, on all five of the command's drives, and on all 90 (arm on) / 87 (arm off) drives of the suites below.
- Exit 101 with the arm off is M10's: `src/chaintol.rs:297` (the chain's Interval lane refuses at a stored curve that does
  not certify against its faces). With the arm on the command exits 0.
- M10 for comparison (read): arm off, no store, 328 s wall and 1,304.9 s summed leaf time on the same 1,023 replays.

**Where the time is, one thread, store on** (arm off: 68.0 s of leaf time; arm on: 27.6 s):
| | arm off | arm on |
|---|---|---|
| node ops | 50.7 s | 20.2 s |
| holes' Extrude (nodes 29, 37): 368 builds | 44.3 s, of it finish 25.8 s | 14.7 s, no finish |
| plate Extrude (node 20): 1 build | 64 ms, finish 44 ms | |
| Measure (node 87): 1,023 builds | 3.44 s | 2.87 s |
| Place (47, 62): 368 builds | 1.95 s | 1.92 s |
| Assertion (91): 1,023 builds | 0.24 s | 0.20 s |
| 8,100 served runs | 0.60 s | 0.45 s |
| leaf time outside node ops (not decomposed) | 17.3 s | 7.4 s |
- No finish runs in this drive with the arm on: its document places the holes and takes no finished body. The cut-wall
  drive (the command's fourth) finishes at its Subtract (402 ms of 1.6 s).

**Decisions, arm off, one thread** (time inside `Sym::sign_within`; margin building outside it is not in these figures):
479,501 decisions, 15.35 s, of it the ladder 13.0 s. Build 203,174 / 10.2 s; finish 276,327 / 5.2 s (so ~20.6 s of the
25.8 s of finish is outside deciding). Outcomes: proved on the ladder 196,483 / 12.4 s; **undecided after a climb 344 /
2.66 s (17% of decision time)**; numeric-definite 275,802 / 0.05 s; refuted or invalid, no climb, 6,872 / 0.28 s. Arm on:
203,174 decisions, 8.2 s (ladder 7.0 s), none undecided after a climb.
Top ten (predicate, phase: decisions, time, undecided after climb), arm off: `pcurve_cylinder_chart_incident` build 2,944,
6.20 s; **`curve_carrier_gap` finish 152, 2.37 s, 80 undecided**; `carrier_matches_mapped_source` build 26,604, 1.91 s;
`props_cylinder_circle_tilt` finish 2,944, 0.67 s; `props_meridian_on_surface` finish 2,944, 0.58 s;
`props_chart_junction_closed` finish 5,888, 0.42 s; `pcurve_map_residual` build 6,624, 0.40 s; `carrier_on_surface_2`
build 13,356, 0.39 s; `pcurve_envelope` build 2,944, 0.35 s; `carrier_on_surface_1` build 13,356, 0.31 s. All in the holes'
Extrude. The ten slowest single decisions are all `curve_carrier_gap` in a hole's finish, undecided after a climb, 111 to
170 ms each. The row that held the gap's climbs, `the-foots-gap-climbs-the-ladder-where-its-clearance-already-decides-the-point-off`,
is closed; I found no open row for these 80.

### Of the node runs still built: does any repeat?
- **Built under a key the drive already holds: none**, in the tour (both arms) and the suites (both arms). Nodes built with
  no key (the census bar): 181 (arm on) / 167 (arm off) in the suites, Place and Extrude, none repeating its key.
- **Built equal to a result held under another key** (same node; equal payload, log and record hashes):
  - **Tour, Measure node 87** (the hole walls' axis distance, `demos/tour/src/plate.rs:337`): 1,004 of its 1,023 builds,
    19 distinct results. The keys differ in content and naming (the hole bodies' radii move) and in the brackets on
    `hole_a_r` / `hole_b_r` (918 both, 76 a, 10 b); `half_spacing`'s bracket is equal. The axis distance reads no radius.
    3.37 s arm off (5.0% of leaf time), 2.80 s arm on (10%). No finish in it. E.g. brackets `hole_a_r` [−3.0e-5, 3.0e-5]
    against [−3.0e-5, 0], the rest equal; value `[0.0030000, 0.0030125]` in both.
  - **Tour, Assertion node 91**: 657, keys differing only in the radii's brackets (content and naming equal); 0.16 s.
  - **docm9 `the_directed_search_proves_ground_on_the_plate_the_level_drive_cannot`, Union node 64**: refuses in all 51
    leaves, `Naming(Escalated { Indeterminate { Enclosure [0, w] }, "name_frag_on_member_edge" })`, w the leaf's width on
    axis 1; 30 refusals equal to one held under a key at another position of the same width. The body differs per leaf
    (content key); only the refusal repeats. 20.9 s arm on (finish 12.9 s), 14.6 s arm off (finish 6.6 s), of a 71 s test.
  - Small: Extrude 17,131 (0.19 s, the 8,191-leaf m10_3 rows), Place 62 (0.31 s), Profile ~100 (0.02 s).
- **So, the row's question:** no finish is repeated where the leaf's box does not move the body. Every finish measured is
  under a distinct key with a distinct body. What still repeats under a key the result does not depend on is the
  Measure's build (its key reads the radii through the holes).

### The suites M10 used (m10_3 driver, m10_8 pins, docm9_range, m10_5 clearance, the sweep revolved circle), `-j 1`
Summed leaf time: arm on 75.0 s store on / 80.9 s off; arm off 94.4 s / 101.5 s. Of it docm9's directed search is
59 / 57 s. The store pays most on the 8,191-leaf m10_3 rows: 2.4 s → 0.6 s each. Built time by kind, arm off: Extrude
63.1 s (finish 32.9 s), Union 25.5 s (finish 11.5 s); arm on: Union 36.6 s (finish 22.5 s), Extrude 32.8 s.

### What the store costs
Tour, arm off: 89 ms in `take` (key + lookup) over 11,253 lookups (7.9 µs each, 0.09 ms per replay), 11.5 ms in
`settle`; 3,153 entries at the drive's end, 0 refusals, which is its peak (nothing is evicted). Suites: 0.10 s over 37,962
lookups; the largest store 8,192 entries. Bytes: not separable at process level. The whole arm-off tour command's peak RSS
is 886 MB with the store on and 892 MB off. The row that holds the store's memory is
`a-drives-node-store-holds-every-result-to-the-drives-end` (open).

## M24b — the tier-3 row's table, box arm off against switch on (main `c3b07ca163`, store on as shipped)
nextest `-j 1`, `--ignore-default-filter`, one run each, the box otherwise idle. Bar: fast set = the 1.0 s budget; slow set =
in `.config/nextest.toml`'s default-filter (nightly), line given. M10 figures are read from `probe/M10-REPORT.md`.
| row | switch on | box arm off | bar | M10 off (read) |
|---|---|---|---|---|
| slab `m10_3::a_macroscopic_box_certifies_at_the_shipped_depth_budget` | pass 0.031 s, 1 leaf, 440/496/0 | **pass 0.073 s**, 1 leaf, 788/1007/0 | fast | pass 33.8 ms, 792/971 |
| a0 plate `m10_8::m10_8_the_a0_set_is_a0_alone` | pass 0.431 s, 2 drives × 1 leaf, 975/1077/8 | **pass 0.744 s**, 1847/2276/8 each | slow (l.1069) | 1.72 s |
| two-parameter `m10_3::the_two_parameter_drive_certifies_after_bisection_and_accounts_for_all_of_it` | pass 1.90 s, 31 replays, 9 cert / 7 ref | **FAIL 6.10 s**, 31 replays, 0 cert / 16 ref | slow (l.902) | FAIL 27.1 s |
| band-parameter `m10_3::a_band_parameter_certifies_normally_and_prices_nothing` | pass 3.62 s, 2 drives, 62 replays | **FAIL 6.22 s**, 31 replays, 0 / 16 | slow (l.902) | FAIL 27.3 s |
| `m10_3::the_certification_width_is_no_longer_bounded_by_epsilon` | pass 3.36 s, 55 drives | **FAIL 6.03 s**, settles at **0.468896** | slow (l.1036) | FAIL 9.27 s, settles 0.21516 |
| `m10_3::driving_writes_nothing` | pass 0.062 s | pass 0.165 s | fast | 0.17 s |
| m10_8 plain pin `m10_8_the_shipped_set_is_inert_on_straight_geometry` | pass 0.073 s, 440/496/0 | **FAIL 0.176 s**, 788/1007/0 against 440/496/0 | fast | FAIL, 2376/3135/24 |
| sweep `a_revolved_circles_latitude_over_a_centre_box_is_exact` | pass 0.117 s | pass 0.956 s (0.923 s store off) | fast | 2.30 s (1.01 s `--exact`) |
| docm9 `a_parameter_field_boxes_directly` | 0.052 s | 0.088 s | fast | 0.127 s |
| docm9 `the_query_does_not_touch_the_input_document` | 0.035 s | 0.092 s | fast | 0.110 s |
| docm9 `a_side_with_nothing_to_find_reaches_the_seeds_end` | 0.035 s | 0.124 s | fast | 0.104 s |
| docm9 `one_side_does_not_starve_the_other` | 1.71 s | 9.00 s | slow (l.1054) | 7.26 s |
| docm9 `the_search_finishes_soon_after_its_answer_stops_moving` | 1.34 s | 6.02 s | slow | 4.72 s |
| docm9 `every_value_inside_the_proof_decides_as_the_witness_did` | 1.19 s | 5.34 s | slow | 4.36 s |
| docm9 `the_first_boundary_stops_the_proof_and_a_search_on_the_island_proves_it` | 1.02 s | 4.87 s | slow | 3.51 s |
| docm9 `a_gap_between_two_lines_is_proven_different_below_the_crossing` | 0.53 s | 2.55 s | slow | 1.98 s |
| docm9 `a_boundary_past_undecided_ground_is_proven_different` | 0.22 s | 0.95 s | slow | 1.87 s |
| docm9 `the_directed_search_proves_ground_on_the_plate_the_level_drive_cannot` | **pass 71.0 s**, 51 replays, 0 cert / 26 ref | pass 68.9 s | slow | FAIL 21.9 s (both) |
(Decision triples are the drive total, symbolic/numeric/frozen.)

The refusals, as printed (each failing finish's error, `BOXFINISH_P4_FAILED`):
- **Two-parameter and band-parameter plates**: the 16 refused leaves are the depth budget on the plate's Extrude (node 21);
  its finish refuses `Extrude(NotFinished { VolumeUncomputable { solid 1v1, Face { face 7v1, Escalated { Indeterminate {
  MarginDiag(Invalid), band (1e-9, 1e-8), "props_chart_junction_closed" }, check: Inventory } } } })` in 21 of 31 failing
  finishes, and `.. Enclosure .., "props_meridian_on_surface" }, check: Exact` in 10 (M10's refusal). Test text: "the box
  should certify SOMETHING: Receipt { certified: 0, refused: 16, splits: 15 }" / "a band must not stop certification: ..".
  **Held:** `the-two-parameter-plates-volume-refuses-on-a-junction-margin-that-is-not-a-number` (parked on the read door,
  `[ev]` PR 7852). The 27 s → 6 s is not the store (6.00 s of leaf time store on, 5.98 s off); what made it cheaper was not measured.
- **The width row** now settles at 0.468896 (1 − lo = 0.531); the refusal past it is `OrientationUndecided { solid 1v1,
  reading: Volume { Indeterminate { Enclosure .., "positive_volume_exact" }, aimed: 6, set_aside: [..] } }` (31 finishes),
  besides the zero-depth side's `ExtrusionEscalated "extrusion_normal_component"` (25; that side fails on the switch too,
  425 there). **Held:** `check-7s-volume-reading-is-loose-over-a-box` (open). The rays' part (M10's 0.2152) is gone.
- **The m10_8 pin**: 788/1007/0 against the pinned 440/496/0 (1.79× / 2.03×; M10 5.4× / 6.3×). The slab carries the same
  788/1007: the finish's own decisions, no refusal. **Held:** this row (tier 3 at every box leaf); with the box arm deleted
  it re-pins or the finish stops repeating the door's decisions.
- **docm9's directed search** passes on main now (M10: main's own red) and costs 71 s on either arm: its Union refuses in
  every one of 51 replays at `Naming(Escalated { Indeterminate { Enclosure [0, w] }, "name_frag_on_member_edge" })` after a
  ~420 ms finish (M24a). **New**: no `work/` row names that predicate (searched `name_frag_on_member_edge`); its store's
  memory is `a-drives-node-store-holds-every-result-to-the-drives-end`. The row is in the slow set, so no bar is crossed.
- **docm9's seven search rows**: 4.3× to 5.3× with the box arm off, all slow-set; no refusing finish counted at M10. Not
  decomposed today: they run a `RangeSearch`, which this probe's node lines (drive leaves only) do not see.
- **The revolved circle**: 0.956 s, inside its 1.0 s bar by 4%; not decomposed today (M10 read it as SYM's torus row).

Not taken: `a_boxed_rectangle_certifies_over_its_box` (M10's out-of-memory row; not in this row's sections); the docm9
search rows' and the revolved circle's per-node split; a second run of any row (each time is one run).

## M24c — what a finish adds (2026-12-06)
New instruments (env-gated): `BOXFINISH_P4_DECLOG` (a line per `Sym` decision: predicate, phase, node, symbolic id,
enclosure, path, sign, ns), `BOXFINISH_P4_BT` (the kernel frames that asked), `BOXFINISH_P4_FORM=<pred>` (that predicate's
plain and early form, and its outcome at every scalar, `f64` included), `BOXFINISH_P4_CORNERS` (the document at `f64` at
the corners of the first refused leaves and the root), RPROBE lines per `RangeSearch` replay, the revolved circle's split.
Serial (`RAYON_NUM_THREADS=1`, `-j 1`), box idle. "Same" = same predicate on the same symbolic node id (a content hash of
the expression), in the same leaf; the stricter of the two the tree offers (values were also logged).

1. Slab (one leaf): switch on 936 decisions (440/496), all build. Arm off 936 build (the same) + 859 finish = 788/1007.
   Of the 859: 732 the same as a build decision (0.62 ms of deciding), 127 new questions (2.90 ms). Finish 37.9 ms of a
   54.7 ms Extrude (switch on: 13.3 ms); deciding is ~3.5 ms of it, the rest is outside `sign_within`, not split.
   Repeats by path: check 2 `tier3_local_checks_marked → recertify_stated → certifying_reattach → run_checks` re-asks
   `carrier_on_surface_1/2` 108+108, `carrier_endpoint_start/end` 12+12, `witness_*` 36, `interval_span_forward` 12 (build:
   `certify_edge_spec → certifying_attach → certify_carrying`); the wedge reads `dihedral_arm/wedge` 168+168, `dihedral_sign`
   84 via `tier3_local_checks_marked → edge_wedge_at` and inside reattach's `wedge_decide` (build: `edge_wedge_read`,
   `edge_wedge_description`); `ssi_hull_sup` 24 via `read_or_derive` both times. New: `pcurve_line/point_chart_incident`
   24+24 (2.8 ms, check `read_edge/point_incidence`), `tied_vertex_ray` 24, rays (`side_at_infinity_*`) 36,
   `plane_eq_parallel` 12, `bool_ring_run_winding` 6, `session_box_reach` 1. The m10_8 pin's drive carries the same
   788/1007.
2. docm9 search rows: per probe 2 nodes built (Profile, Extrude; both read the axis), 0 served within a search; every probe
   a new box; the Extrude's finish 17-26 ms a probe; arm off minus finish = the switch-on time. A `RangeSearch` holds its
   own `DriveMemos` (store per search, not the drive's). `one_side_does_not_starve_the_other` runs two searches (depth 24,
   then 64): the second rebuilds 210 keys the first held, 3.94 s (finish 3.06 s) of 8.0 s.
3. `name_frag_on_member_edge` (`emit_union.rs`, a distance |p − q| between a union vertex and a member vertex): decision
   #47 of each leaf; Sym enclosure [0, w]; climbs, unproved, undecided (not deferred, not refuted). Early form
   `¼·sqrt(1 + 8x + 8x·sin(−atan2(1/16 + x/2 + x², 0)) + 16x² + 16x²·sin(−atan2(…,0)) + sin(−atan2(…,0)))·√2`, x the axis:
   0 wherever atan2(y>0, 0) = π/2 folds (y = (x+¼)²). `f64` reads exactly 0.0 at the nominal and at all six corner
   members taken (two refused leaves and the root). Decision #45, the same [0, w] enclosure, has form 0 and is proved.
   On `boxfinish/read-door` (b23c54871c, merged locally; it does not build its test binary alone: `m10_10_pins_interval`'s
   `SymRules` lack `read`, one line added locally): #47 is `read-door-decided Zero`; the level drive certifies 1 of 1
   leaves (0.89 s) and the row fails its own premise at `docm9_range.rs:924` in 2.06 s.
4. Revolved circle, mean of 3: see the M24c message table.
