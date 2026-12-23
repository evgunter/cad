# Re-read `q`: PR 9799's fixes at `faefbf0f6a7`

**Verdict on the fixes: APPROVE-WITH-FIXES.** The principle is in the code: a trim meeting is the crossing's only where `Stored::until` certifies the span on the surface up to it. I found no curve that leaves the band and is still read as one meeting, and no meeting refused wrongly. One thing should land before a merge: the two rows below, because the certificate itself had no row (N1).

Rows: `scalar/review-trim-side-q` at `acdfe83163` (on the frozen head, no trailers), two rows in `crates/geom-brep/src/curve_face/end_rule_rows.rs`, both GREEN at the head.

## My first findings

- **F1 (a crossing read as a meeting past a dip): closed, by the principle.** My row is in the head and green. A sweep of the same dip through the wall at 12 depths, two slopes each: under one zero band the door reads one meeting; 1.5 to 9 zero bands refuse in band (the pose's own `InBand`); 10.5 to 40 read `In` at A. No depth reads the rim's meeting for A. Mutant "a point decided off reads `Stays`" reds five rows, mine among them.
- **F2 (the fallback's missing two-places check): closed.** One list, one check; the mutant with the check off reds two rows.
- **F3 (a spline fragment refusing `Tangency` after the split): not re-read.** It is the lane's item 10 and waits on the merge with PR 9771, as the brief says.
- **F4 (nine unpinned guarantees): rows added for the ones I re-ran** (the end meetings, the lone vertex, the cone, the unread member past the stretch). I did not re-run all nine.
- **F5 to F7:** F5 was main's. F6 and F7 I did not re-check beyond seeing F7's caveat now stated at `boundary_near` with a filed row.

## New findings

**N1. MINOR, DEMONSTRATED (mutants green, rows supplied). `Stays` being a certificate was unpinned.**
- Mutant "a piece whose middle reads zero is settled with no bound" (that is, `Stays` by sampling middles): GREEN over the 53 topo rows and over `a_run_between_two_points_stays_leaves_or_is_undecided`.
- Mutant "a cone read with unbounded reach" (no curl in a piece's bound): GREEN over the same.
- My rows redden both: `a_run_whose_middle_is_on_the_surface_is_not_read_as_staying_by_it` (a unit circle square to a plane, read over a whole turn between two crossings) and `a_line_touching_a_cone_is_not_read_as_staying_on_it` (a tangent line round a cone at slant √2, a millimetre each way). The unmutated head reads `Leaves` on both, so the cone bound does its work.
- This is the mutant that would bring F1 back, so it must land before a merge.

**N2. MINOR, DEMONSTRATED (mutant green). A fallback point over an undecided stretch can be dropped silently.** With `Between::Undecided` treated as `Leaves` in the fallback loop only, all 53 rows stay green. The same mutant on the pass's meetings is red. Not blocking; it owes a row.

**N3. NOTE, BY-INSPECTION. On a spindle's sheet every step 2 meeting now refuses.** `near` is the whole span there and `between` answers `Undecided(None)` at once, so a crossing inside the face whose edge meets the trim anywhere else strictly inside the span refuses as `Stretch`, where main read `In`. Typed, and conservative. I did not find it named in the fix list; say it in the body or file it.

**N4. NOTE, BY-INSPECTION. `between` rests on `speed_between` and `curvature_hi_over`, which at `f64` are computed, not certified, for a rational spline.** Same caveat as the prefilter's, and here it is under a certificate. The filed row for the prefilter should name this reader too.

## Claims

1. **`between` is a certificate: held.** `Stays` needs every piece's middle decided zero and the upper end of `piece_range` within the zero. `Leaves` only ever comes from a middle decided off. Everything else is `Undecided`.
   - Cone: `ρcosα − |h|sinα` is exactly the distance to the double cone, and it is 1-Lipschitz. `cone_reach`'s `ρ|h|/r` is no more than the distance to the axis or to the apex plane, with rate at most one. Where it is not positive, `piece_curl` gives no curl and only the Lipschitz bound reads. Demonstrated on the tangent line.
   - `to_zero`: it only settles a gap piece as `Undecided`; it cannot produce `Stays`.
   - Rational spline: N4.
2. **Closed by the principle: held** (F1 above). The opposite direction: none found. At 0.9, 0.99 and −0.9 zero bands over the edge, line and straight spline, `f64` and `Interval`, all read `edge`; at 1.01 and 1.1 they refuse.
3. **`near` holds every place that can be one with the crossing: held by inspection.** Unchanged in direction from the first head; it now reads from the stored parameter alone, and the mutant on `over` is moot since `over` is gone.
4. **One list, one check: held**, with N2.
5. **`stored_beside`'s tangent: held by inspection, not executed on another kind.** The member's parameter drops out because `db·(db × (da × db)) = 0`; the slope is `|da × db|²`, flat exactly where the two are parallel; a wrong incoming tangent on `t` enters only through the gap, to first order. At a vertex the equation is the closest point's.
6. **The remaining items:** item 7 is done one way (`disagree()` at both sites; the containment door's `None` is a decided "off", so it is a contradiction and not a band effect). Item 5: `TrimUnread` carries three worded cases to the refusal; I read the words, not a rendered message. Items 3, 9, 11, 12, 14, 15, 16 not re-read.
7. **Rows pin what they say:** of ten mutants on claims 1 to 4, seven red (decided off read as `Stays`; a gap piece settled; a budget overrun read as `Stays`; an undecided meeting skipped; the fallback's `until` removed; the unread filter removed; the two-places check off). Three green: N1's two, N2's one.

## Executed
- Built `faefbf0f6a7`; the 53 rows of `boolean::face_reading`, `reduce::arc_end_rows`, `reduce::planar_lane_rows` green; `a_run_between_two_points...` green.
- Ten mutants by an environment switch; two probes (the dip by depth; the table near the zero band's edge); two new rows, run plain and under their mutants.
- Not executed: the suites, the 24 cubic bodies, a merge with main, duals, a spindle fixture, the gates, the public Boolean.

## Before a merge
- N1's two rows (or the lane's own for the same two mutants).
- N2 and N3 can follow as filed rows.
