# Review report, PR 10228

**Verdict: APPROVE-WITH-FIXES.** Head `209ebeba5e`. No wrong certificate found in about 26,000 adversarial asks; the fixes are test gaps and stale text.

## What was run
Built topo's unit harness in CI's settings (opt-0 wrapper), with run-time mutant switches in a scratch copy of the source, since reverted.
- The four new rows pass; topo's unit fast set passes (4,755; integration binary not run).
- `sweep`'s tee row passes, and is red with the cylinder notch off (`Refused(Uncertified{Departure})`).
- My probes, all against a brute-force oracle I wrote (sampled points of both conics, membership with the edges' true curvature), which agrees with `Pose::meet` on all 1,296 table pairs:
  - 19,448 pairs: φ from 0 through 1e-9…0.1 (nearly tangent cylinders, where the other conic crosses the cell and `Pose::meet` is not valid) to ±1.5707; turns 180.5° to 359.5° incl. own edges within 0.1° of vertical in the chart (very flat ellipse); partners 1° to 179.5° both sides; cells 0.002 to 0.2; lifts. 8,905 certified, 7,100 true crossings, **0 certified crossings**.
  - 2,400 pairs with partner edges tangent to the continued conic (179.9°…180.1°), reflex partners, cells off centre (V near a cell edge or corner): 548 certified, 1,097 crossings, 0 wrong.
  - A partner bounded by the shared conic run on through V (its edge inside the notch's face): 160 asks, never certified.
  - Cover (claim 1): 2,176 corners, 180.001° to 359.999°, flat conics, off-centre cells, 61×61 grid over the whole cell: 0 face points in neither piece. Read only between 181° and 359°; nearer a straight angle or a full turn it is not read.
  - Before/after (claim 5): 4,312 asks with the notch off and on: only `Split → Certified` (52); no other outcome changed.

## Findings

**MINOR 1. The restriction on the shared edge has no row.** `crates/topo/src/injective.rs:17964` (`conic(c.read)`). Dropping it leaves all four rows green (demonstrated). The PR body's argument ("passes no point twice … so both edges must be conics") is about this edge; the row "a shared row with no form past the vertex" keeps the ellipse carrier and is refused by `stops`, not by `is_notch`. The body's mutant table tests only the own edge. Sure.

**MINOR 2. `is_curved` in `is_notch` has no row, and the row's doc names cases it does not hold.** `injective.rs:17958`; `cylinder_notch_rows.rs:373-375`. The doc of `a_cylinders_corner_that_is_no_notch_is_not_cut` lists "an own edge that runs on along the shared conic, and one that is a circle of the chart's own"; the body has neither (convex, a line-carrier spline, a spline shared row). Dropping `is_curved` stays green (demonstrated); by inspection the rim-circle case is then refused downstream (`graph_read`'s straight arm gives no `GraphRun::Notch`), so it is defence. Sure.

**MINOR 3. Stale "torus only" text (claim 8).** `injective.rs:4607-4610` (`Presentation::Pair`: "returns a torus notch's two pieces"). The tracker row `work/embedchart/a-reflex-corner-read-only-as-one-run-…-as-a-notch.md:4` keeps the title "the two-piece notch reads only a torus wedge of two wall images" above a section saying otherwise. Sure, by inspection.

**NOTE 4. The table does not reach nearly tangent cylinders.** `cylinder_notch_rows.rs:471`: φ ∈ {0, 0.3, −0.5, 1.0}. `Pose::meet` treats any φ ≠ 0 as transversal, which is false once the cell holds the other conic (φ ≲ d). My probe covered it and found nothing; the row would not. Likely worth a few small φ with an oracle that knows the second conic. Sure (demonstrated the gap is benign today).

**NOTE 5. "A conic" is decided on the 3D carrier, the curve read is the chart row.** `injective.rs:14098`, `17958`. Nothing in `is_notch` ties the row's parameter to the carrier's; "less than a turn passes no point twice" is then the body's invariant. Any harmonic row with unit `u` rate satisfies it anyway. Unsure, by inspection.

**NOTE 6. Claim 6 by inspection only.** Each piece concedes at V alone (`on_vertex`, the corner's value within ε), both about the one stored point; I found nothing that sums. Not demonstrated.

**NOTE 7. The along-conic partner is refused, but not by the guard I expected.** It stays refused with `past_read` admitting a past curve and with either piece check skipped, so `past_read`'s notch bullet still has no witness on a cylinder. Unsure which gate refuses.

**NOTE 8. Body's mutant table confirmed** for all five rows it lists (off; first piece; second piece; non-conic own edge; convex corner cut). Also: any-surface (cone admitted) stays green, as expected with no cone row.

Claims 2, 3, 4: no falsification. Undecided angle, lens, &gt;2 walls, seam, closed edge, second shared edge/vertex: by inspection of `reading_in`, `corner_of`, `chart_walls`, `notch_apart` (`near.edges.len() == 1`, one shared vertex); only the undecided angle was also run (180.001°–180.5° not read).

## Style
- **(matters most)** `is_notch`'s restriction on the *own* edge to a conic has no stated reason: nothing reads O past its vertex, and its doc sentence "each is a curve `present_notch` may read past its vertex" is true of E only. The one with a reason (E) has no row; the one with a row (O) has no reason. `injective.rs:17946-17948`. Likely.
- `is_notch` returns `Option&lt;bool&gt;`; its one caller treats `None` and `Some(false)` alike (`17926`). Sure.
- `enum On { A, B }` (`cylinder_notch_rows.rs:19`) shadows injective's own `On` (the separator's listing) under `use super::*`; `shared_run_rows.rs:17` does the same. A class: fixture names over production names in these row files. Sure.
- `rim()` writes each curve twice by hand, a 3D ellipse and a harmonic row (`cylinder_notch_rows.rs:160-206`); nothing in the file checks they agree. I checked the algebra by hand and my 3D oracle agrees. Likely fine; the class is hand-paired carriers in fixtures.
- `a_cylinders_notch_is_held_by_its_two_pieces`: `rising` is true at every φ used, and the `XLo`/`XHi` arms were probably never taken (`:347-352`); it samples three circles inside radius d, not the cell's corners, and a straight-edged sector with a 0.02 rad margin. Unsure.
- The tee's volume check gets easier as `volume_pad` grows (`a_rods_wall_at_a_node_is_read_as_a_notch.rs:64`). A premise check; sure but small.
- Disclosed and unscheduled (Q6): a valid tangent partner within about 4–10° of the notch's edge, and one on the notch's own side parting at order two, are refused. The reflex row's "still open" list (cone, plane, non-conic) names neither. I did not search all of `work/` for an existing row. Unsure.
- "One 5° away is refused" (PR body) is asserted by no row; the table leaves 0–10° unasked. Sure.
- The "non-conic own edge" row changes carrier and row together (`:416-420`); the mutant shows the carrier check is what bites. Fine, noted.

## Ratings
- **Idiom and structure: 4.** A 16-line predicate opens an existing arm; no new separator or threshold. The tri-state return and the unexplained O restriction cost a point.
- **Test quality: 4.** Closed-form table with a sound oracle at its places, real must-refuse poses that redden per piece; gaps in MINOR 1, 2 and NOTE 4.
- **Honesty of docs and comments: 4.** Refusals and non-coverage are stated plainly and proved true; one row doc over-promises, two "torus" leftovers.

## Style questions exercised
Q1 (fixture copies, name clash), Q2 (invariants nothing enforces), Q3 (each assertion; mutants), Q4 (stale premises in source and tracker), Q5 (row doc against body), Q6 (unscheduled narrowings), Q7, Q8 (read `reading_in`, `corner_of`, `through_of`, `graph_read`'s notch arm, `leaves_curve`, `present_quadrant`, `parted_at_its_vertex`, `past_read`).

## Not checked
- topo's integration binary, the other ε values, sweep's fast set, clippy, fmt, gates (only `work.py lint`: clean).
- Skewed (non-principal-axis) ellipse carriers, cones, a helix as shared edge; real bodies other than the tee.
- `Crosses`: no pose of this fixture yields one, on or off, so "no `Crosses` is lost" rests on the unchanged call order, by inspection.
- The torus's rows under my mutants (only the unmutated fast set).
- `graph_pieces`, `tied_apart`, `copy_misses` internals.


