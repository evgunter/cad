REVIEW OF PR 11299

Frozen head 1c57c6924fd, base 5f9930b0e32.
**Verdict: REQUEST-CHANGES.** Two MAJORs, each shown on both trees.
Rows: branch `scalar/review-what-is-left-of-the-bounds`, commit 1501efb2b5d, off the frozen head. Four of its five rows are red there; the fifth is green.
The base ran the same inputs through my probes (and the sweep twin as written), not through the four topo and geom-brep rows in their final form.

## Findings

**1. MAJOR, sure, DEMONSTRATED. A closed chart's last boundary row is refused: a pass turned into a refusal.** `crates/geom-brep/src/nurbs_iso.rs:406` (`if is_end(h0)? .. else if is_end(h1)?`).
On a net closed along the axis, the rows at u0 and u1 are one curve. For `at = u1` the first question now measures 0 against a bound past the band, escalates, and the `?` returns before the second end is asked.
- `iso_boundary_row` at u = 1, f64 and Interval: base Ok(1.0), head Escalated.
- Offset of a closed spline wall whose wrap edge is stated at u = 1 (twin of `one_segment_loop.rs::a_moved_closed_walls_wrap_edge_is_a_row_of_its_fit`): base PASSES, head refuses, "whether an edge lies on the boundary of its face's fitted surface is undecided ... Recourse: move the geometry". The existing row at u = 0 passes on both.
- Reach: a user gets there through the public `set_edge_curve` and the offset. By reading, the builders I followed (loft, step-import, the edge join) state the wrap column at u0; I found none at u1.
- By reading, any net whose two end rows coincide is hit, not only one the band calls closed.
- Rows: `each_end_of_a_closed_chart_is_its_own_row`, `a_moved_closed_walls_wrap_edge_stated_at_its_last_column_is_a_row_of_its_fit`.

**2. MAJOR, sure, DEMONSTRATED. A false definite gap where the exit is past a closed channel's domain.** `crates/topo/src/pcurves/decision.rs:2408-2409` (`from` holds the exit to the domain on every channel).
The entry is read a period back and the exit is clamped. So for an exit at u = 1.2 the step is measured from S(1.0): metres, for a gap of about an ε. Images do end past the domain, e.g. the rim across the seam in `barrel_solid`.
- `decide_plain_joint`, closed loop net, gap 1.5 ε in u, ε 1e-9, 1e-6 and 1.37e-12, f64 and Interval. Exit inside: undecided on both trees. Exit 1.3 (entry 1.3 or 0.3): base undecided, head Discontinuity. At 1e-9 the exit -0.2 (entry 0.8) is Discontinuity on the head too.
- WHOLE BODY, `barrel(1, 0)` cut at (0.2, 0.7), two images each certified and about 1.4 ε apart where they join at u = 1.2. Base: `Escalated`. Head: `LoopDiscontinuity`, "repair the face's boundary". The same at all three ε.
- No passing body is refused by it. What changes is that a limit is now told as the body's defect, which is the fault this PR sets out to remove.
- By reading, a fit on that joint reads through the same `reach`, so it says Discontinuity where main could say FitGap.
- Rows: the first two of `joint_past_a_seam_rows.rs`.

**3. MINOR, sure, DEMONSTRATED. `PcurveMintError::Escalated` drops the lever that answers, at one producer.** `crates/topo/src/pcurves/mint.rs:353`: "Each decision here passes on a zero alone, or picks a branch, so no smaller tolerance is its recourse."
False for a vertex in band of a pole or apex: that passes on a definite "off". Run: a vertex 3 ε off a sphere's pole, images 1 rad apart. At band ε: undecided, "Recourse: move the geometry". At band 0.1 ε and 0.01 ε the joint closes. The same at three base ε. Main's sentence rendered the whole escalation, tolerance arm included. By producer:
- the spline joint's gap: the new lever is right;
- the singular set, through `joint_refusal`: wrong, as run;
- `loop_windings` (`tier3.rs:199`), incidence on the singular set: wrong, by reading (likely);
- `row_interval` (`mint.rs:800`): passes on a zero, so no tighter ε helps. But the row's interval is the kernel's copy of the edge's, so "move the geometry" is weak there (likely).

**4. MINOR, sure, DEMONSTRATED (mutants green). Four parts of `JointStep` are pinned by no row.** Over the 149 rows that `test(pcurves::)` selects at the default ε (not topo's whole suite, not sweep), these leave all green:
- the free channel measured as any other (`:2411`);
- no clamp to the domain (`:2408`), exit and open entry both;
- `moved` = 0 (`:2475`);
- the period shift one way only, the +1 copy dropped (`:2424`).
Red, as they should be: the -1 copy dropped (1 row); the ends alone measured (2 rows); `moved` a metre too large (9 rows).

**5. MINOR, sure, DEMONSTRATED. A copy a period off is not the same point: it is off by the closing error, which nothing charges.** `decision.rs:2423`. The net's ends agree within one zero, so `reach` can exceed the true length by that much. On a slow net closing 0.9 ε short, with band (ε, 1.05 ε), a step whose ends are 0.90 ε apart measures 1.27 ε and is called a gap. It needs escalate/zero below about 2; at the default ratio of 10 the same steps are undecided. Main called them gaps too, so it is no regression.

**6. MINOR, likely, by reading. A net whose closing is itself in band still answers definite.** `spline_net_closes` folds "in band" into "open", so the step from u1 to u0 runs round the sheet and reads as the body's gap. `a_step_that_comes_back_is_measured_between_its_ends` pins that answer for "a chart whose closing was not decided". As on main; the fold has a row (`work/pcert/chart-u-period-folds-an-in-band-net-closure-into-no-period.md`), which does not name this consequence as far as I read.

**7. NIT, sure, by reading. The two ends in one margin are of two quantities.** `decision.rs:2466`: the upper is one channel's share, the lower is the whole step's. Where the step is longer than the share, `held_below_by` clamps the lower to the upper, so the margin printed can understate the step.

**8. NIT, sure, DEMONSTRATED. f64 evaluation rounding is under the band to 1e4 m and not at 1e5 m.** At ε 1.37e-12, on a side of speed 0, `reach` is 4.8e-13 at 1e3 m, 5.1e-12 at 1e4 m, and past 1.37e-11 at 1e5 m, where f64 says a gap and Interval says undecided. Main said a gap at all of them.

## Claims

1. **Falsified** in its second half, by finding 1. At the joint I found no reader that goes on after a definite answer and stops at an open one. By reading: `walk_cycle` returns either; `site_rows` clears the rows on either; `split_cache`, `turn_element` and `run_lift_refusal` refuse on either; `not_owed` excuses neither. `decide_joint` on a closed collapsed side turns an escalation into `Singular(ClosedSide)`, so a gap that is now open changes its words there; still a refusal. First half: held by reading, since the closing bound is main's.
2. **Falsified**, finding 2; also 5 and 6.
3. **Falsified in part**, findings 2 and 5. At a corner each copy is the same model point to within the closing errors, by reading.
4. **Held** as far as I took it. Interval agreed with f64 in every joint probe but the 1e5 m and 1e6 m ones. By reading, `structure_ends` at a dual and at the symbolic scalar is the value part's, so `reach` is not nought there. I ran no dual.
5. **Held for polynomial nets**: `eval` extrapolates at f64 and at Interval (run at u = -0.1 and 1.1). The refusal's words are then about the extension. The sup stretch is over the domain and does not bound the extension; main closed by the same bound. Rational nets by reading only: a poisoned distance shows nothing and escalates.
6. **Held by reading**: `reach` is the same for each channel, so the order cannot change a definite answer. One change of side: two channels each in band can now be a definite gap together, as the length is. An open joint asks `reach` once a channel, so up to twice, and twice more with a fit. I did not run editor-core's re-valuation rows or k-lint.
7. **Held by reading**, but for finding 2's path.
8. Not settled: I built no chart where more parts change the side. By reading, fewer parts can only lower `reach`, so the cost is an escalation. Rounding: finding 8.

**The PR body's three:**
- "`describes` refuses a spline face before it walks": **held, run** on both walls of a barrel body (`a_spline_face_is_refused_before_its_joints_are_walked`).
- "I found no reader that goes on past an open gap": held for the joint by reading; false for its sibling `IsoRow::AtDomainEnd` (finding 1).
- "No whole body was built with the false gap": I built none with the gap that main calls falsely. I built one with a false gap that this head adds (finding 2).

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7.

- **Q1, sure, the one that matters most.** `JointStep::reach`'s `on_domain` is a second reading of a spline chart's cover. `crates/geom-brep/src/chart_cover.rs` says that it is what the cover is, and `eval_in_cover` is public and reads a coordinate past a seam by its own copy, hulling the two across one. Finding 2 is what the second copy got wrong. Class: any hand-made period shift of a net's coordinate in topo.
- **Q4, sure.** The doc of `reach` (`decision.rs:2403`) says that a lift can carry the step past an end. An image can too, before any lift; that is the premise missed.
- **Q2, sure.** The comment at `mint.rs:353` states a rule about every producer that nothing enforces, and it is false (finding 3).
- **Q5, likely.** `JointStep`'s doc says that the bound and the distance are "one decision" on the step's length; the code makes one decision a channel (finding 7).
- **Q3, sure.** `the_step_is_measured_over_a_box` and the seam row use exits inside the domain only, so no row's premise reaches the case that breaks.
- **Q7, unsure.** `STEP_PARTS` and `ROW_PARTS` are two constants of 4 for one idea, "measure at even points and keep the greatest".
- **Prose, likely.** The docs of `JointStep` and `spline_gap_closes` are plain. The last paragraph of the second, on which of two open reads stands, is hard to follow at first reading.

## Executed

- Both trees: the boundary-row probe; joint probes for an exit off the domain, a narrow band and far from the origin; the whole barrel body; the joint and body probes at ε 1e-9, 1e-6 and 1.37e-12; the sweep twin with its original, at the default ε.
- Head alone: the pole probe, seven mutants with a control run, the final topo and geom-brep rows.

My whole-body probe's last pose (0.9 ε off) panics on my own `unwrap`, as the generator no longer certifies alone; it is no finding.

## Not reached

- A dual at the joint, a rational net off its domain, a free channel or a fit past the seam on a run.
- editor-core's re-valuation rows, k-lint, the slow rows, the full suites (yours), the doc gate.
- The two sentences at `contact.rs` and `iso_side`, and the `MAX_REFINE` doc and its table: read in the diff, not measured.

## Deviations

The disclosed ones (the sector cap to its own P2 row; `SideEnd`, `PoleJoint` and the others left) are scheduled or argued. The silent one is finding 1.
