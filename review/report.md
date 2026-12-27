# Review of PR 11916 at `b927df0395`

**Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 2 MINOR, 4 NOTE. The code change
is right by everything I ran. Both MINORs are in documents.

## MINOR

**M1. The F103 row stands inside another list.**
`docs/predicate-dimension-audit.md:3558`. DEMONSTRATED (by reading the file).
The row was put after the paragraph "The audited POPULATIONS move under #877 ...
all audited probe suites are green:" (3554), as the first item of the list that
the paragraph introduces. So F103 reads as a population that #877 moved, and
that paragraph's own items (sphere and torus `props_rim_level_group`,
`props_rim_side`) are cut off from it. The rows end at F102, before "Every
`props/curved.rs` row above" (about 3548). No gate sees this: the census only
looks for the `- **F` bullet.

**M2. The closed row's own sketch does not meet its "done when" at this head,
and the row does not say so plainly.**
`work/ovoid/a-sketch-with-an-ellipse-arc-certifies-over-no-box.md`, "Closed" and
the table's "the spike above". DEMONSTRATED. The criterion is "certifies in one
leaf at ±1e-3, in seconds". At this head the spike does certify in one leaf, in
**37.6 s** at ±1e-3 and 26.6 s at ±1e-6 (unoptimised, box shared with other
builds). The row says "Not in seconds in every case", which does not say that the
case that misses is the criterion's own document. The table gives "3 to 5 s \*",
which needs a change to the foot's search that is in no branch. The rest is filed (`a-moving-foots-bracket-...`), so closing
is reasonable once the row states the figure at this head. The PR body's table has
the same line.

## NOTE

**N1. The profile row covers whole ellipses only.**
`crates/profile/tests/round_leg.rs:600`. A whole ellipse has no joints, so
`EllipseRoundCorner`, the smooth-joint readings and a neighbour's reading are
never asked, and escalations are compared by count. My probe covers those
(below) and found nothing. BY-INSPECTION.

**N2. F103 does not say what an undecided question loses.**
`docs/predicate-dimension-audit.md:3558-3575`. `dropped_under` drops the
escalation and the K samples too, and neither is named. Neighbouring *answer*
rows (F78, F101) say what happens to their escalations. Dropping is right here (question 2). BY-INSPECTION.

**N3. The question is still on the log, in both lanes, for a kept ellipse arc
smooth beside a leg stored as a circle.** `turn_in_metres`
(`crates/profile/src/round_leg.rs`) asks the neighbour's roundness inside the
circle leg's own choice. With an exactly round first leg, 8 kept outlines log
`EllipseRound` this way, 5 of them with an open escalation. Choice and replay
agree, so nothing parts. "An ellipse arc's on neither" (the row's doc) is
true of the leg's own question only. DEMONSTRATED.

**N4. Such an outline is refused near round.** A half circle, or a round ellipse
leg, joined smoothly to a half ellipse of factor `1.0005 + s`, ±1e-3, 8 leaves:
3 certified, 5 refused on the budget, undecided. At `0.6 + s` and `1.01 + s` each
is one certified leaf. The refusal is honest. The PR claims nothing about it, and
its table has no such outline. DEMONSTRATED.

## The questions

1. **A kept ellipse arc does not rest on the dropped answer.** `circle_for`'s
   answer leaves `round_legs` only as `round[k]`. For a kept leg it is `None`,
   and no refusal or value of the run is used. Downstream reads the segment's
   kind: the joints' `carriers` is re-read only where a leg took a circle; the revolve
   takes a sphere or a torus from an arc and a spheroid from an ellipse arc, by
   `SweptKind`, with no roundness question; nothing in `editor-core`
   names these gates, and its resolver compares whole logs. *Run:* 13 kinds of
   outline with an ellipse arc (half on its chord, smooth into a line, corners far
   and near the band, into arcs of radius 1, 1.05, 0.8 and −0.9, two halves, half
   ellipse with half circle, a slot, a round leg then a stretched one, clockwise)
   at 24 distances from round. In all 277 that validate, choice and replay
   log the same verdicts in the same order, and as many escalations.
   *Over boxes with a round member:* the slot, 7 boxes, all certified, and each
   sampled member (41 a box and the ones near round) validates freely and guided with the same
   joints, segment counts and verdicts. Through the drive,
   `1.0005 + s` ±1e-3 (whole, and half on its chord) and `0.95 + s` ±0.1
   certify in one leaf. The other raw outlines leave the vertices-on-carrier
   question open over a box at plain `Interval`, so they say nothing here.
   I did not get a revolve over a box: my revolved half ellipse refuses at the
   nominal, on an edge of the spheroid. That part is by inspection.
2. **Not silent where someone should be told.** `[verdicts.consumers]` has an
   in-band lane choice take the general lane, and calls it no finding. The
   one actor on a node's escalations is the drive, over a leaf, and the
   leaf's replay asks nothing. An ellipse whose witness is 2 ε from round, ±1e-3, is one certified leaf; before, it was
   refused on the budget. Trouble from the circle's own construction
   (`as_circle`, `one_circle`) concerns the circle alone.
3. **Yes.** With the old line put back, all 102 records where no ellipse arc
   stayed are identical, order, escalations and marks included. All 199 where
   one stayed differ. The replay refuses a non-round member: a witness at round,
   ±1e-3, is refused as a flip of `EllipseRound`, and
   `a_replay_keeps_the_recorded_form` passes.
4. **Form and kind right, place wrong (M1).** *Answer* fits
   `flagged_census`'s definition, "holds of every member whichever way it went".
   `flagged_census` passes, 13 of 13, and `scripts/run-gates.sh` exits 0.
   F103 is free on `origin/main`.
5. **Red without the mend, both**, with the readings spliced in both cases:
   `a_choice_and_its_replay_log_alike`, and
   `a_sketch_with_an_ellipse_arc_certifies_whole` (`Parted`, every width).
   *Body's table:* whole ellipse 1/1/1 leaf, 24 to 61 ms; half on its chord
   1/1/1, 0.45 s; half ellipse on upright walls 1 and 1 (±0.1 not run), 6 to 7 s
   against the body's 11 s; ellipse as a hole refused at `f64` for the reason
   given. The spike: 1 and 1 without the search's change, slowly (M2).
6. **`a-boxed-line-...`: met.** Its row
   `an_ellipse_arcs_pair_leaves_one_answer` asserts clear and nothing open at the
   six widths, and passes. **`a-sketch-...`: M2.** The new rows cite code that
   exists as they describe it (`proved`, 48 tries doubling from one unit;
   `roots_between_extremes`, `placed_between`, `SubSide`). Their measurements were
   not repeated. Lint: 0 problems, and one warning on a row that this PR does not touch.
7. **None moved.** The changed line is behind `SegKind::Ellipse`. The outline
   without an ellipse arc has an identical record under old and new code, and the
   `profile` suite passes.

## Style

Questions exercised: Q1 to Q8.

- **The "look, then splice or drop" arm is written by hand again** (Q1).
  `crates/profile/src/validate.rs:3116-3122`; also
  `crates/geom-brep/src/locus.rs:1177-1183` and
  `crates/geom-brep/src/within_band.rs:163-170`. `Sealed` has `splice_where`,
  which splices or supersedes, and no twin that splices or drops. Here the shape
  also costs a second `unwrap_or(None)` on a value already matched, and a
  `_kept` binding that names what is thrown away. One of a class: look at the other
  `dropped_under` sites. *Confidence: likely. The one that matters most here.*
- **One argument in five places** (Q2). Why the question is dropped is told in
  `round_legs`' doc, its `expect` reason, the README, F103 and the closed tracker
  row, each in its own words. The code is seven lines. *Likely.*
- **The nine-row table is in the PR body and in the tracker row** (Q1, Q6), and
  nothing takes it again. Two entries depend on code in no branch. *Likely.*
- **A test's doc says more than it checks** (Q3, Q5).
  `crates/profile/tests/round_leg.rs:595`: "a choice of form and its replay log
  alike", over one outline (N1). *Sure.*
- **The new drive test sits in a suite about walls that draw level** (Q5).
  `crates/editor-core/tests/a_sketch_whose_walls_draw_level_certifies_over_a_box.rs:279`.
  An ellipse has no walls, and the file's header does not cover it. *Unsure.*
- Q4, Q7, Q8: `PINNED_UNDER_GUIDANCE`'s doc ("its log is the recording's less
  these") was false for ellipse arcs before, and is true now.

## What I ran, and did not

- `profile`, `ci` profile: 1,078 of 1,078, my two probes included.
- `editor-core`: the suite the new row is in, `an_f64_profile_log_...`, and my
  drives. `geom-core`: `flagged_census`. All gates, and the tracker's lint.
- Two mutants of `round_legs`: spliced in both cases, and the old line.
- **Not run:** the rest of `editor-core`, `sweep`, `topo`, clippy, other
  tolerances, the table's other lines, and what the new tracker rows measured.
- My target directory reached 4.6 GB for a while, over the 4 GB asked. It is
  deleted.

The probes are beside this file. To run one, copy it into its crate's `tests/` as
`review_u9_probe.rs` and add it to `all.rs`.
