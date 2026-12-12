## For Ev

**Decision on point 1, an arc that starts on the surface: nothing for you to rule.**
- An end meeting is owed there, and your end rule (PR 7887) already says so.
- On these carriers the state answers the end meeting, as owed.
- Main answers "no meeting" on 24 of them. The state answers 22 of those and refuses 2. Main's answer on those 24 is the defect, not the state's.
- So the state still newly refuses nothing that main answers correctly.

**Decision on point 2, where the 16 values are read:** keep them in double-double. The reason is the principle, not the answers.

**Terms.**
- **ε, the band:** a point within ε of the surface is on it.
- **The arc:** the part of the curve the edge covers. It runs from the arc's start to its end.
- **End meeting:** a meeting reported at one of the arc's ends, rather than strictly inside it.
- **The end rule:** the kernel's one statement of what an arc's end owns (C5 in `crates/geom-brep/README.md`, its home `Span::place_root`). You decided it on PR 7887 on 2026-11-30. It reads: "a root joined to an end by a run of the carrier everywhere decided on the other object is that end's meeting, whatever its chord to the end and whichever side of the end it lies on."

**Point 1: what the contract owes such an arc.**
- On these 864 carriers the true crossing lies just *before* the arc's start, 1e-8 to 1e-5 m back along the curve.
- Between the crossing and the start, the curve stays within 0.103·ε of the surface, so that stretch is decided on the surface. By the end rule, the crossing is therefore the start's meeting. One end meeting is owed.
- **The state:**
- It answers that end meeting on 118 carriers.
- It answers it on 22 carriers where main reports none. On those 22 the state is right and main is wrong.
- It refuses 2 carriers where main reports none. Both are on the nearly closed ring R 100 / r 99.9, Villarceau-like, at ε 1e-9 and 1e-12, with the start 2.8e-14 m off the surface. An end meeting is owed there too. The refusal is honest but short of the contract. Main's "no meeting" is wrong.
- **Main:** it answers the owed end meeting on 84 carriers and misses it on 24.
- **The earlier tally scored main's "no meeting" as right.** It counted only roots strictly inside the arc, so it measured against the oracle's count, not against the end rule. Read by the end rule:
- main has 24 missed end meetings on these carriers;
- the state has 0 wrong answers and 2 refusals where an answer was owed.
- **Two defects to file, neither for you to rule on:**
- main's crossing readers drop an owed end meeting when the crossing lies just past the start;
- the state refuses rather than giving the end its meeting when an unplaced root's refusal window reaches an end that stands on the surface.

**Point 2: where the 16 values are read.**
- With the values and their transform at `f64`, no answer changes on either battery (0 of 2,982 and 0 of 3,426). But at `f64` the bound's rounding was measured past the admission floor on ellipses on nearly closed rings:
- 33 to 180 units on R 300 / r 299.99;
- 250 to 500 units on R 495 / r 494.99;

against a floor of 16.
- The principle is that a computation is either well conditioned at `f64` or re-posed. It is not kept because a battery happened not to notice.
- Read in double-double and rounded once, the sum's only error is its final rounding, so it is a well-conditioned `f64` value.
- **This rests on the same footing as the root step's double-double arm**, the "Float rounding" sentence I asked you to ratify.
- **If you decline that sentence,** the sums cannot be read in double-double either. They would be read at `Interval`, with the walk taking the upper end of the enclosure as the bound. That form is unbuilt; it is the shown form, and its cost is unmeasured.
- **The walk's sentence in "Float rounding" should say:** "on a torus the walk steps the surface's polynomial formed from the distance, bounded from amplitudes of its values at points round the turn, read in double-double and rounded once (at `Interval` where double-double is not admitted), never from an expansion about a centre."

## For the orchestrator

**Provenance checked.**
- The end rule's text is C5's curve × face clause in `crates/geom-brep/README.md`, around line 1523 on `origin/main`: "A root joined to a span end by a run everywhere decided on the other object is that end's meeting, whatever its chord to the end".
- It was written in `aece98e459` and merged through PR #7887 (`splice/ev-end-stretch`) on 2026-11-30. The fork log records Ev's decision at `1f8c0e9054`.
- The module docs in `crates/geom-brep/src/curve_pair/span.rs` ("The end rule") state it as the one statement every end reading obeys.

**Reading the lane's figures by it.**
- Main's 84 end meetings are right, and its "no meeting" on the 24 is a missed owed meeting.
- The state has 0 wrong answers; its 2 refusals are owed an answer.
- The lane's "main answers wrong: 0" counted against roots strictly inside the arc. It should be re-scored by the end rule before the PR states it.
- The state's "newly refuses nothing main answers correctly" holds.

**One assumption, not measured.** The run from the root to the start is decided on the surface, because the start is within 0.103·ε. That assumes the distance grows monotonically over at most 1e-5 m of a curve hugging at 1e-7 to 1e-5 m. The lane can confirm it from `run_on` on the 24 rows.

**Two issues to file** (`python3 scripts/work.py new …`, citing `curve_pair/span.rs` and the C5 clause):
- main's circle-torus door misses an owed start meeting (24 edge rows);
- under the recommended state, an unplaced root's refusal window that reaches an end lying on the surface should be read by the end rule, not refused (2 rows).

Do not design the second beyond that.

**Point 2.**
- I hold double-double. The lane's own caveat says the `f64` sum carries rounding of up to about u·max|F|·8⁴ on either side, with nothing to account for it, and it was measured past the floor.
- Zero verdict changes on a battery is not conditioning.
- Under the alternative (sentence declined), the sum moves to an `Interval` upper end, which is unbuilt.

**Taken, not run.** Every figure is the lane's (`4f7509ecc`). I read only `origin/main` text and log, and made no scratch directory. `/home/user/cad` is untouched.
