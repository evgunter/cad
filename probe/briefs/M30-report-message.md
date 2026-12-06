probe-5 (M30) report. Full text: probe/M30-REPORT.md on boxfinish/probe-5 @ d4ea6ad47. Main 13a8c849f, default eps, CI profile, local. Measured unless marked "read". No job left running.

ITEM 1: as in my interim. Sym<Interval> escalates at the nominal in 233/3,259 editor-core builds (7.1%); 110 of those are f64-decided with every node built (3.4%); plain Interval 9.7%. Tour 3/583 (0.5%) against M13's 54%.

ITEM 2: by first predicate, Sym, to 95% (17 rows; full table in §2). f64 columns = clean / escalates the same / escalates another.
- curve_pair_pose_parallel: 126 builds; f64 80/6/9. Margin Invalid; the tier is not asked (form ⊥). TRACED at pose.rs route, from line_line's rate s/|u1·u2| (pose.rs:1567). Two perpendicular line spans meet at one point: dot [0,0], overlap 0. At Interval the rate is 1/[0,0] = NaN; at f64 it is +inf, the margin -inf, decided Negative. The node builds (124/126); the escalation stays on the log.
- germ_side: 29; f64 0/29/0. TRACED at order.rs:96: g = -h exactly (antiparallel germs at a notch or pinch tip). (g×h)·n reads 0.0 at f64 too and the nonzero gate refuses it in both lanes; at Sym the tier PROVES the zero; the caller places the germ by its sense. Not a box-lane-only escalation.
- curve_carrier_gap: 20; f64 20/0/0. TRACED at on_carrier.rs:197: the foot's t on a circle encloses a whole turn [-3π/2, π/2] at both box scalars, so the gap is [0, 0.114]. The clearance then decides Positive (0.0806) and the call returns Off, but the escalation stays on the log. The tier ran and proved nothing. Why t spans a turn: not traced.
- mate_chart_pole 15 (f64 escalates the same in all and fails): wholly in band, a pole-band-edge fixture. Read.
- The rest are 1-5 builds each: slivers in band, ties against a 5e-324 band, escalate-edge straddles, 3 Invalid. Causes read, in §2.

ITEM 3: which documents.
- No escalating build is a document any CI-set row drives: 66+1 driven documents (198 builds), none escalate.
- None of the 233 has a toleranced parameter, so they replay over a box of no axes.
- Exception: the tour's cut plate is driven by a nightly row outside the CI set. Its toleranced build escalates at all 512 plate-verdict grid offsets (curve_carrier_gap).
- 123 of the 233 escalate at f64 too: fixtures built at the band on purpose (tip splits, pole-band edges, slivers).
- The 110 f64-clean builds are ordinary authored geometry:
  - parallel 80: extruded boxes unioned, intersected or subtracted with two edges meeting square at a point; 37 files (emit_*, union member orders, g_family, wire_legal...).
  - carrier_gap 20: the die's composed selection (12 and 10 tests), a sunk-boss slot, a shell over a revolved ball.
  - a holed plate chamfered all round (3); a split through a reflex corner (2).

ITEM 4: held or new.
- carrier_gap: boxfinish/a-foots-overruled-gap-escalation-stays-on-the-log-where-its-clearance-reads-the-point-off (open, P3) holds the traced case exactly. Its "none inside a drive" holds for the CI sets, not for the cut plate's nightly drive.
- No row: the parallel NaN rate, germ_side's refused-then-resolved Zero, link_offset_tie, mate_slides_independent, path_corner_reach_arc, kc_sphere_on_axis.
- Other rows only name the predicate in another context (list in out/item4.txt).
- The two-parameter plate's junction margins (props_chart_junction_closed, props_meridian_on_surface) appear on no escalation in either population.

ITEM 5: width. I chose ten documents: Sym-escalating, f64-clean, ranked by how many tests evaluate the same document, each predicate's top document kept. Each replayed at Sym with half-width 1e-6 on its first continuous parameter (a length; not chosen for relevance to the site).
- Control: that parameter as an axis at width 0 reproduces the zero-width replay in 10/10, so what changes is the width.
- Nothing decides at 1e-6 that escalated at zero width.
- 3 keep the same escalations; 3 unions add predicates (curve_pair_meet_same, ...).
- 4 fail a node that built at zero width: the die's Subtract (CrossingInsertion/DescriptionUncertified, two documents), the slot's Subtract (EdgeOnFaces), the chamfered plate's Chamfer (DescriptionUncertified).

YOUR ADDITION: standing differs, nothing logged.
- Fillet SurgeryInvariant (18+33): ONE cause, TRACED in 10 of 10 editor-core test files; the tour's 33 not traced.
  - Predicate 3 mints the SpineRegular token; the mint takes it only if token.certifies(spine, tube) (surfaces.rs:659), which compares by same_value, else by a-b read ≤0 both ways.
  - The spine radius is an enclosure a few ulps wide, and the token holds the same enclosure.
  - Interval: same_value is same_enclosure, so true. f64: same bits, true.
  - Sym: same_value is false by its impl (sym.rs:5548). a-b reads ±2e-16..±6e-15, le_zero is undecided, certifies is false, and the mint refuses Unregulated with nothing logged. The tube, a point, passes.
  - No open row. inlane/held-value-equalities-... is the nearest neighbour, a different site.
- Loft CarrierWeightNotAPoint (6): fails at Interval too, so it parts from f64, not between the box lanes. TRACED in 3 of 3 files.
  - A half-turn arc: θ is π's enclosure, so the weight cos(Δ/2) = [0.7071067811865468, 0.7071067811865482] where f64 has a point.
  - weight_channel (net.rs:200) takes point weights only.
  - The knot case (1): not traced, read (knot_values.rs:289).
  - Held: inlane/an-enclosure-carrier-holds-point-weights-and-knots.

NOT MEASURED:
- The slow set and the tour's nightly rows; an M13-keyed count (the record instrument was not ported).
- The all-parameters-symbolic box variant: dropped. It cost about 10x and ran out of memory at 3 threads; on a 74-test sample it escalated as rarely as the chosen box, but 9 Fillets failed SurgeryInvariant.
- Hosted CI.
