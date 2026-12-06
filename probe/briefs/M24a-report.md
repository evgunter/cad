probe-4 M24a (full text: probe/M24-REPORT.md on boxfinish/probe-4 @ 7ad15666a3). Main c3b07ca163; box arm off as a cargo feature (f64 arm's shape for Interval and Sym<T>); store off = MemoDial::Table by env. CI opt-1 build, 4 cores, nothing else running. All measured unless "read".

TOUR first drive (two-hole plate study): 1,023 replays / 512 leaves, 211 certified / 301 refused (Budget), 0.949069, in all four states.
- wall (4 threads): arm on 8.07 s store on / 29.56 s off; arm off 17.90 s / 73.54 s. Summed leaf time: 30.3 / 115.2 s; 66.6 / 286.8 s. (M10, read: arm off, no store, 328 s wall, 1,304.9 s leaf.)
- node runs: asked 11,253, served 8,100, built 3,153 (both arms).
- STORE ON vs OFF: certified and refused box sets, accounting and drive total identical, in both arms, on all 5 tour drives and on all 90 (arm on) / 87 (arm off) drives of the suites.
- whole command: arm on 61 s exit 0; arm off 113 s exit 101 at chaintol.rs:297 (M10's exit, unchanged).

WHERE THE TIME IS (one thread, store on; arm off 68.0 s leaf / arm on 27.6 s):
- holes' Extrude (nodes 29, 37), 368 builds: 44.3 s, of it finish 25.8 s / arm on 14.7 s, no finish (this document takes no finished body). Plate Extrude: built once, 64 ms.
- Measure node 87, built 1,023 times: 3.44 s / 2.87 s. Place 1.95 s. Assertion 0.24 s. Served runs 0.60 s.
- leaf time outside node ops: 17.3 s / 7.4 s (not decomposed).
- decisions (time inside Sym::sign_within only), arm off: 479,501 in 15.35 s, ladder 13.0 s; build 10.2 s, finish 5.2 s, so ~20.6 s of the 25.8 s finish is outside deciding (margin building, not split). Undecided after a climb: 344 decisions, 2.66 s = 17% of decision time. Arm on: 8.2 s, none undecided after a climb.
- top predicates (arm off): pcurve_cylinder_chart_incident (build) 6.20 s; curve_carrier_gap (finish) 152 decisions 2.37 s, 80 undecided after a climb; carrier_matches_mapped_source 1.91 s; props_cylinder_circle_tilt 0.67; props_meridian_on_surface 0.58; props_chart_junction_closed 0.42; pcurve_map_residual 0.40; carrier_on_surface_2 0.39; pcurve_envelope 0.35; carrier_on_surface_1 0.31. The ten slowest single decisions are all curve_carrier_gap in a hole finish, undecided, 111-170 ms each. Its row (the-foots-gap-climbs-...) is closed; I found no open row for these 80.

THE ROW'S QUESTION: of the node runs still built, any repeat?
- built under a key the drive already holds: NONE (tour and suites, both arms). Census-barred, unkeyed builds: 181 / 167 in the suites, none repeating its key.
- built EQUAL to a result held under another key (same node; equal payload, log and record hashes):
  * Tour Measure 87 = the hole walls' AXIS distance (demos/tour/src/plate.rs:337). 1,004 of 1,023 builds, 19 distinct results. Keys differ in content+naming (the hole bodies' radii move) and in the hole_a_r / hole_b_r brackets (918 both, 76 a, 10 b). half_spacing's bracket is equal, and the axis distance reads no radius. 3.37 s arm off (5% of leaf time), 2.80 s arm on (10%). Not a finish.
  * Tour Assertion 91: 657, keys differing only in the radii's brackets (content and naming equal), 0.16 s.
  * docm9 the_directed_search_proves_ground... Union node 64: refuses in all 51 leaves with Naming(Escalated name_frag_on_member_edge, Enclosure [0, w]), w = the leaf's width. 30 refusals equal one held at another position of the same width. The body differs per leaf; only the refusal repeats. 20.9 s arm on (finish 12.9 s), 14.6 s arm off (finish 6.6 s), of a 71 s slow-set test.
  * small: Extrude 17,131 (0.19 s), Place 62 (0.31 s), Profile ~100 (0.02 s).
  => No finish is repeated where the box does not move the body. Every finish measured is under a distinct key with a distinct body. What still repeats under a key its result does not depend on is the Measure's build (3-5 s on the tour).

SUITES (m10_3 driver, m10_8 pins, docm9_range, m10_5 clearance, sweep revolved circle; -j 1): summed leaf time arm on 75.0 s store on / 80.9 s off; arm off 94.4 / 101.5 s. docm9's directed search is 59 / 57 s of that. The store pays most on the 8,191-leaf m10_3 rows (2.4 to 0.6 s each).

STORE COST: tour arm off: take (key + lookup) 89 ms over 11,253 lookups (7.9 us each, 0.09 ms per replay), settle 11.5 ms. 3,153 entries at the end = its peak (no eviction), 0 refusals. Suites: 0.10 s over 37,962 lookups, largest store 8,192 entries. Bytes not separable: the whole arm-off tour command's peak RSS is 886 MB store on vs 892 MB off. The open row for the store's memory is a-drives-node-store-holds-every-result-to-the-drives-end.

M24b next (most runs done), ~30 min.
