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
