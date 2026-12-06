# Fix pass: joint-lift (PR 8362), the adjudicated union of both reviews

Frozen head reviewed: `4c77762e30`. Both reviews: APPROVE-WITH-FIXES, no MAJOR.
Probe branches (port rows from both; they hold every probe and mutant switch
named below): `embed/joint-lift-review-a83f5a` @159e9fe0f (mutants by
`REVIEW_MUTANT=<id>`, rows `review_probe_*`) and
`embed/joint-lift-review-c1caeb` @c42a9d882 (mutants by `JL_MUT=<name>`,
probes p1..p9 in `crates/topo/src/pcurves/review_c1caeb_probes.rs` and
`crates/sweep/tests/review_c1caeb_pole_band_probe.rs`).

Standing discipline: `docs/prompts/implementer-discipline.md`. Every mutant
BUILT, red by row name, tree diffed clean after. No main-certified body may
refuse on the head. Long jobs `setsid`-detached and polled in the foreground;
gate-profile builds `CARGO_BUILD_JOBS=3`; your own target dir outside the
worktree.

Items are lettered; the report answers each by letter (done / not done and
why). Where an item says "your call", decide, and say what decided it.

## A. The certified zero leaves this unit and is filed on SCALAR's slate

Both reviews found the same thing by different probes: the requirement added
to `coordinate_line` is one reader of a class. The uncertified `[0,0]`
(`sqrt([-1,0])`) that `coordinate_line` now refuses is still read as a
structural zero by `Pcurve::stretched` (through `structure_bracket`),
`chart_region`'s `exact_zero(a) && exact_zero(b)` in the function this PR
edits, `cover.rs` (~1585), `link.rs` (~4178), `clearance::monotone_axes`
(through `injective::exactly`), `geom/curves.rs` (~241) and
`spline/weights.rs` (~95). At `Dual<Interval>` the new method reads the value
channel alone while `plain_constant` reads both, so a certified value with an
uncertified derivative holds a line. `Sym`'s answer is pinned by nothing. And
the method is a third "is this certified" beside `Interval::is_certified` and
`CertifiedEnclosure::certified_bracket`, on a required `Real` method in
SCALAR's ground. Your own count says no stored row reaches it (0 of 227,058).

So: a fix at one reader that mints the class is worse than the class filed
whole with its owner.

1. Remove `Real::is_uncertified` and every implementor's answer, the condition
   in `coordinate_line` (main's definition stands exactly), the pin
   `a_coordinate_lines_structural_zero_is_certified`, and the PR body's
   section and bullets about it.
2. File one row on SCALAR's slate (`python3 scripts/work.py territory --files
   -` confirms the owner; grep its directory first for a row to add evidence
   to): "a structural zero is read off an interval's bounds with its
   decoration unasked". P3 (latent unsoundness), cost M, `design: true` (where
   the requirement lives is a choice: both reviewers point at
   `SpanLocate::plain_constant`, whose own doc already calls `None` the
   conservative answer for a value carrying more than its value). The body
   carries: the witness and how to build it; every reader above BY NAME; the
   dual's two channels; `structure_bracket`'s `!is_poison`; your measurement
   and what it covered; the pin you are deleting, as text, so the owner can
   restore it.
3. Mutants a6 / A6 and b6 / M6 go with it. Say so in the mutant table.

## B. Two pinned verdicts turned, not one

With 6b reverted the base reads `[PositiveArea, TouchingBoundary]` at 6 AND
at 10 periods (both reviewers, by probe). Correct "one verdict … 6 periods"
in the PR body, the unit's row, the two-definitions row and the charttail
note. Restore to the re-stated pole-slit row's doc one sentence of the
measured account of why those periods read differently before.

## C. Rows for the mutants that survive (each red by name under its mutant)

1. An unshown sign reads `InRun` (b1 / M1): a row with a zero rate at both
   scalars, and at `Interval` a straddling rate and an uncertified `[1,1]`;
   expected `Reverses`. The same row pins that the kinds can differ by scalar
   on one image (an `f64` rate of 1e-300 is shown positive) and says so.
2. `enclosure` drops `entering` (b5 / M5): a corner over a computed span
   where entering is not the point (the reviewers' p8, entering y = ±1.8e-16).
   See F before writing it.
3. The length check (b3 / M3): see D.
4. `singular_joints` empty on a chart with a singular set (b2 / M2) is red on
   the sweep octant row only: add a topo row, so the fast set of the crate
   that owns it sees it.

## D. `SingularJoints` is checked against its lift once, at the door

`runs` on a one-row lift takes a seven-entry set and answers `Ok` (both, by
probe); the "# Panics" doc is false there. Check the length at `runs`' entry
(and wherever else a set is first read), pin it with a `should_panic` row,
and make the doc say what is checked. If you can tie the set to its lift in
the type without widening the unit, do; your call, say which.

## E. One decision of what a joint is

1. `kind()` and `corner()` each decide "a row meets a column"; only `kind`
   asks `singular`. So `Joint::point` at a `Singular` joint between a column
   and a row is the meet where its doc says the entering image's own value
   (both, by probe on a stated lift). Make the point follow from the kind
   (one decision), then make the doc say what it reads. Pin with the stated
   lift.
2. Each joint's kind is decided twice per face, two logged `prove` calls each
   (`lift.rs` ~554, ~563; `quad_lane.rs` ~1686). Decide it once.
3. `singular_joints` reads the face's stored chart where `Lift::decided`
   takes its own surface. Read the surface the lift was read on, or make it
   impossible to ask one of the other.
4. `singular_joints` answers all-off where `singular_points` is empty; the
   walk's `singular_at` answers `Collapsed` or `Undecided` on a spline chart
   with no collapsed side whose `u` reach is under or in the band. So "a
   joint the mint decided as a turn reads on it here" is false for that arm.
   Make it the walk's reading by construction, or, if that is out of the
   unit, correct the sentence and file the gap with its degenerate-net
   construction.
5. Two types named `Joint` in one crate (`lift.rs`, `fuse.rs`), and
   `lift.joint(i, s)` beside `body.joint(he)` returning different things:
   rename the new one.

## F. What has no reader

1. `Joint<Interval>::enclosure` has no production caller; `joint_defect` at
   `Interval` reads the three values separately. Either `joint_defect` reads
   it (one reading, values unmoved, shown by the six log rows the reviewers
   name) or it leaves this PR and is named on the parked row whose unit will
   read it. Your call; a method kept for a later unit is not kept.
2. `trim_rectangle` regroups consecutive runs by axis and exact value
   (`held`, `quad_lane.rs` ~1512–1530), so the breaks `runs` now makes by
   kind change nothing it returns (probe: a flagged pole equals an unflagged
   one at all three starts). Meanwhile `singular_joints`' `Indeterminate`
   gives `rectangle_patch` a `QuadratureUnsupported` main does not raise
   (probe: a sphere face whose joints sit δ off the pole errs for
   δ/5 ≤ ε ≤ δ; typed, no recourse, payload dropped). That is a new refusal
   bought for no decision. FIRST trace where the props band comes from and
   tell me, before building, whether it can differ from the mint's band on
   any path (one message, ≤10 lines). Then one of:
   - the reader takes `runs` as its one grouping and `held`'s regrouping
     goes, AND the new error is shown unreachable (same band by
     construction, said at the site); or
   - the reader does not ask the incidence at all, and `runs` keeps its
     breaks for the readers that need them.
   Two decisions of where a side breaks, one inert, is not a state to land.
   Update `trim_rectangle`'s doc ("grouped into runs on one held axis there
   are exactly four") to whichever holds.
3. The run line. The unit's row says "one run, its line the enclosure of its
   members' stated lines"; `HeldRun` has no line, and the PR does not say
   so. Build it if a reader needs it; otherwise strike the sentence from the
   row, say in the PR body it was not built and why, and correct
   `JointKind::InRun`'s "two images of one line" (the code compares the
   axis, never the value).

## G. Doc sentences false on the head (each: fix the code or the sentence)

- `JointKind` "never off a value": `InRun` against `Reverses` is a proved
  sign of each rate. `Reverses` also names a way not shown ("or is not shown
  for either" reads as "neither"; the code breaks where EITHER is not shown).
- `runs`' panic doc (D). `Joint::point` (E1). `InRun` (F3).
- A one-row closed loop's joint is to itself and reads `InRun`: say so, and
  pin it (the reviewers' p9).
- `chart_region.rs` ~2703: an iso arm left in the match as `unreachable!`
  after the early return; `quad_lane.rs` ~1687: `unreachable!` on
  `arriving == None` resting on a check upstream. Remove the arm the match
  no longer decides; for the other, carry the fact in a type or say at the
  site what upstream check makes it so.

## H. Tests that cannot fail, or hide a failure

- The sweep row's "bit for bit" equalities compare `Lift::joint` with the
  accessors it is built from: identities. Compare against an assembly that
  does not go through `joint`, or delete them and keep what can go red (the
  held coordinate at entry, the corner count per surface kind, runs against
  kinds).
- `bodies()`'s `filter_map(.ok())` drops a pose that stops building: fail
  loud.
- The collapsed-side rows (`quad_lane.rs` ~2013, ~3219) state "none
  singular" through the test door on a chart WITH a collapsed side, the thing
  `SingularJoints`' doc says no reader can do. Use the real reading there.
- `an_iso_image_holds_its_line.rs` ~558–620: the generic half restates
  main's row in the same file. Keep only what is new (after A, possibly
  nothing).
- `quad_lane.rs` tests: `off(lift.rows().len())` nine times, duplicated in
  `joint_kind_rows.rs`: one helper.

## I. Claims and filings

- "`PcurveCache::certify`, the only constructor of a stored row" is false
  (`stretched`, `mirrored_v`, `restated`, `certify_fitted/general/projected`):
  correct it and say what your count did not cover.
- At the symbolic scalar a cylinder ruling holds no line (your 82 images), so
  `runs` is `NotHeld` there and the reading differs by scalar. "Moot" holds
  for the withdrawn ruling only. File it on the slate that owns
  `coordinate_line`, with the count; the SELECT filing covers `harmonic_row`
  alone.
- The SELECT filing: `work/README.md` puts "two implementations of one
  underlying logic" at P1; re-band it, or write in the row why it is P3. Its
  header says "Read, not measured" above a section labelled "(measured)".
- The charttail row names two readers through the map; `mesh/walk.rs` ~1116
  is a third. Add it.
- The measured claims the unit rests on ("1928 vertices by at most 8.9e-16",
  "0 indeterminate", "82 images, 0 of 5827") have no guard and no reason at
  the claim site. For each: a guard, or one sentence at the site saying why
  it can have none.
- PR body: name sweep's two default-ε reds and seven at 1e-12; add to Seams
  that `rectangle_patch` gained a `band` parameter and a refusal text, that
  `interval.rs` and `dual.rs` are (were) edited, and that `pcurve_entry`'s
  iso arm panics; say `spline_trim`, `replace_face` and `spline_known` were
  dispositioned by reading, not measured; the meet row's time alone is
  0.41–0.56 s on the reviewers' boxes (slow set either way).
- Hosted run 47632394605 on the frozen head is red on two jobs, both
  main's: `lift_agreement_rows::no_file_outside_the_mint_pins_a_chart_branch`
  in `test (kernel)`, whose filing on CIW's slate is titled "red locally and
  green on the hosted kernel job" (add this run to that row as evidence that
  it is red hosted too), and `review_d18::torn_bodies_fail_reads_only_on_a_row_four_premise`
  in `corrupt input` (charttail's row). Name both in the PR body with their
  rows.

## Not taken

- That the tour walk says little about this unit (it asks at `f64`): true,
  recorded, nothing to change.
- The kinds `Corner` / `Singular` / `Unheld` having no production reader yet:
  they are the unit's deliverable for the certificate's half; F1 covers the
  one method that is not.

## Report (≤100 lines)

Per letter: done or not, with the row or mutant that shows it. The mutant
table re-run on the new head (the author's seven less a6, plus b1..b5, b7).
Before/after on the same populations as your first report (no verdict
moves; say the base). The new frozen head. What you ran and did not run.
Do not edit the PR body until I say: send me its new text as a file path
and I will PATCH it.
