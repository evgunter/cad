M29 INTERIM (reach-census lane): the crossing table. Measured. Branch boxfinish/reach-census @ 3490b3267a; probe/m29/ holds the raw lines and tab.py.

Tree: main plus counters behind M29=1, which change no computed value. One check is still running: 3 corpus rows fail with the probe off, and I am confirming they fail on clean main too.

How it counts: every lift door is counted (Interval::from_certified, lift::Bracket/Certified/CertifiedNoting, plus the from_computed re-entries L6/L7 and wire.rs:461), by call site, inside each drive leaf's replay.
- "At width" means the lifted value has width AND its Sym expression reaches a parameter whose bracket has width. Width from rounding is counted apart, and so is width with no expression (a second lift of a value that is already plain Interval).
- Leaves are counted where they compute; nodes served from the node store are not counted again.

Populations:
- the tour: demo-tour certified, 5 drives, 1,027 leaves;
- the editor-core corpus: the 54 test modules that drive, run one test at a time; 331 drives, 35,477 leaves;
- M19's tilted cut on main: ±0.05/0.1/0.2/0.4, 4 drives, 288 leaves.

Columns per lift: crossings in all / crossings at width / leaves that crossed at width. Rows: tour | corpus | tilted cut.
- L1 topo quad lane (props.rs:7541 field; check 7/10):
  1,052 / 88 / 1 | 119,574 / 4,960 / 159 | 85,752 / 6,952 / 288
- L2 loop winding: 0 | 0 | 0 (never crossed)
- L3 topo clearance engine (certified_lift):
  0 | 8,200 / 70 / 22 | 0
- L4 injective (its own lifts): 0 | 0 | 0
- L5 cell region: 0 | 2,728 / 0 / 0 | 0
- L6 deciding_walk volume, L7 quadrature contribution (from_computed): never reached
- G1 section_bounds, G2 ssi enclose/certify, G4 spline_face: 0 | 0 | 0 (never crossed)
- G3 carrier_net (lift_v, harmonic):
  177,928 / 34,440 / 358 | 1,948,148 / 219,623 / 3,340 | 448,416 / 43,861 / 288
- G5 pcurve_cache (twin span hulls):
  2,389,720 / 16,400 / 358 | 23,749,414 / 22,456 / 343 | 109,170 / 0 / 0
  Of these, 1.14 M / 11.35 M / 27 k are second lifts of values already plain Interval.
- not in my census list: within_band::measured_miss:
  51,104 / 19,680 / 358 | 3,181,772 / 466,392 / 3,470 | 873,072 / 126,528 / 288
- not in my census list: edge_nurbs::line_plane_ends:
  2,688 / 0 / 0 | 1,538,712 / 173,560 / 2,802 | 452,704 / 56,000 / 288
- W wire.rs:461 clearance bounds: 0 | 114 / 0 / 0 | 0
- geom net.rs:171, geom-core blossom.rs:198: 1.1 M / 1.7 M on the tour, never at width; their width is all second lifts of plain Interval values.

What this says, ahead of the report:
- The live lifts are the incidence certificates: an edge's residual on its face, read by carrier_net, within_band, edge_nurbs and pcurve_cache. These state an exact fact certified by a bound, so in your three kinds they go with injective and the winding, not with the bound/prune lanes. Then the quad lane, and the clearance engine in 22 leaves.
- Never crossed at all on these populations: injective, the winding, section_bounds, ssi, spline_face, cell region at width, L6/L7, and the clearance bounds at width.

First reading of part 3: bisections whose deciding escalation is a read at plain Interval inside a Sym leaf:
- tour: 0 of 813;
- corpus: 11 (clearance_margin, L3) of 33,059. Another 1,149 come only from the expression-off rows (r2_a_zero_term_budget…, the_tier_off_…, a stackup row);
- tilted cut: 4 of 161 (positive_volume_exact, L1, at ±0.2, ±0.4 and its two halves; clear of the band at every member).
The report follows, with parts 2–3 and the addendum (kinds; band at members; pair-read counts per leaf).
