# joint-lift (PR 8362): the delta reviews, adjudicated. The part with a reader lands now; the joint record waits for its reader

Frozen head reviewed: `42a1aecdf4`. Verdicts: NOT-MERGEABLE-AS-IS and
APPROVE-WITH-FIXES. Both reviewers found the fix pass closed their first
reports and minted nothing; both found the same new thing, at different
weights. Probe branches (port rows from both):
`embed/joint-lift-review-a83f5a-delta` @0d117715c2 (`REVIEW_MUTANT=<id>`,
rows `review_probe_*`) and `embed/joint-lift-review-c1caeb-delta` @901fbdf862
(`JL_MUT=<name>`, `review_c1caeb_delta.rs`, `chart_region_review_c1caeb.rs`).

## The ruling

**Nothing the unit adds to the lift has a production reader** (both, by grep:
`Lift::joints`, `LiftJoints`, `JointWhole`, `JointKind`, `Lift::runs(&LiftJoints)`,
`Lift::surface` are read by `joint_kind_rows.rs` and the sweep pins only).
My F2 ruling took away the one reader `runs` had, and left `trim_rectangle`
holding a private copy of main's grouping beside a `Lift::runs` that now
means something else. That is F1's defect at the size of the centre, and the
same rule applies that took the enclosure out: **a thing kept for a later
unit is not kept on main.** Its reader is the certificate's half
(`a-vertexs-reading-on-an-edge-is-spelled-privately-by-each-reader-that-joins-at-it`),
which is not dispatched until the units now in `injective.rs` land.

So the unit splits. Nothing you built is thrown away.

- **`embed/joint-lift` stays exactly as it is at `42a1aecdf4`** and is the
  branch the certificate's half starts from. Push nothing more to it. I
  convert PR 8362 to draft. What the delta reviews found in the centre
  (section C) is owed there, by that unit, and you write it into its row.
- **A new branch `embed/harmonic-corner` off `origin/main`** carries what has
  a production reader, as fresh commits (not a revert on `embed/joint-lift`:
  a revert merged to main would delete the centre from its own branch the
  next time that branch merged main). I open its PR.

Standing discipline: `docs/prompts/implementer-discipline.md`. Every mutant
BUILT, red by row name, tree diffed clean after. Long jobs `setsid`-detached
and polled in the foreground; gate-profile builds `CARGO_BUILD_JOBS=3`, one
heavy build at a time; your target dir outside the worktree. If a premise
below is wrong on the tree, say so first and do not build on it.

## A. What `embed/harmonic-corner` holds

1. `chart_region::pcurve_entry` taking the joint for every image on a
   coordinate line, harmonic as iso, through the accessors main already has
   (`joint_point` / `corner`). Whatever of `lift.rs`'s diff that reader needs
   and nothing else of it: if `LiftedRow::coordinate_line` and the accessors'
   reading of `Pcurve::coordinate_line` are this unit's and not main's, they
   come; `joints`, `LiftJoints`, `JointWhole`, `JointKind`, the kinds' breaks
   in `runs`, and `Lift::surface` do not. `Lift::runs` is main's, signature
   and grouping.
2. `quad_lane.rs` has NO diff from main (`trim_rectangle` reads `runs` as on
   main). `replace_face.rs`'s doc line comes if it is true of main's code.
3. Rows: `chart_region::tests::only_an_image_on_a_coordinate_line_enters_at_its_joint`;
   the re-stated pole-slit row (both turned verdicts, the twin's own readings
   asserted first); the topo and sweep harmonic-meet rows cut to what reads
   through `joint_point` and `corner` (corner counts per face kind; the meet
   against the two lines read off the images; each image's held coordinate at
   its entry). The rows about kinds, runs and the pole (`joint_kind_rows.rs`'s
   others, the octant and foot-parallel sweep pins) stay on the centre's
   branch. If a module declaration in `pcurves.rs` is not needed, it does not
   come.
4. Mutants on the new head, by name: a5 (`coordinate_line`'s harmonic arm
   removed) and a7 (`pcurve_entry` as main's), plus X4 / "a corner's point
   taken as the entering value" from the c1caeb-delta branch if a row here
   can see it. Say which rows go red.
5. The filings and notes that are true without the centre: SCALAR's row,
   PCERT's row, SELECT's row, the charttail note (third reader), CIW's
   evidence, the `two-definitions-...` dated section.

## B. Corrections the delta reviews found (all land on `embed/harmonic-corner`)

1. **"Vertices move by at most 8.9e-16" is false.** One reviewer extracted the
   minted polygons of four curved bodies on the head and under a7: 25 of 26
   vertices bit-equal; the seat corner of the turned verdict on the cylinder
   patch at 6 periods moved `0x400921fb54442d20` → `…d18` (π exactly),
   3.55e-15, 8 ulp. The charttail note and the `two-definitions` row carry
   the old figure, and the re-stated row's doc says "4 ulp at 6". Re-take the
   measurement (say over what population), then make all three say what was
   measured. A measured claim with no guard says at its site why it has none.
2. **The `SKIPPED` arm** (if the sweep meet row lands): it matches a substring
   of a `Debug` string (`memories/refusal-text-is-not-cause.md`), is not gated
   on the scalar its comment names, and prints with `println!`, which nextest
   hides on a pass. Neither reviewer could make it fire (all four poses built
   at 1e-12 on their boxes). Either show the refusal it exists for (the
   command, the ε, the pose) and make it a loud skip keyed on the typed
   error, at the scalar it happens at; or delete the arm and let a pose that
   does not build fail.
3. **Stale sentences**: SELECT's row line ~24 ("the plain constant zero,
   certified at `Interval`"); `two-definitions-...` ~51 ("the one verdict
   that turned"); the unit's row's "What else moved: nothing measured … each
   against main" (say what is measured and what is still running; your
   measures message fills it); PCERT's row names `runs` as what differs at
   the symbolic scalar, where the production difference is `chart_region`'s
   corner and `joint_point`; the SCALAR row's sentence on the dual (the fact:
   `Dual::plain_constant` reads the derivative's zero by bounds).
4. **Sweep's reds are still unnamed in the PR body** (item I of the first fix
   brief): the two at the default ε and seven at 1e-12, each with its row or
   "main's, filed as …".
5. `held-runs-doc-says-consecutive-images-on-one-axis-are-one-line-which-is-false-at-a-pole`:
   with `runs` main's again its doc is false again. Your call: correct
   `HeldRun`'s doc to what main's grouping does (it joins by axis; two
   meridians through a pole are one run) and close the row, or leave the row
   open pointing at the centre's branch. Its lines ~47-50 name `Lift::joint`
   and `Lift::singular_joints`, which exist nowhere.
6. **The cost bar**: `pcurves::staleness_posture::every_mutation_door_declares_its_pcurve_posture`
   read 0.255 s on the hosted gate, counted against this diff. With your six
   timings (base and head): if the unit moved it, say by what; if this
   branch's diff no longer touches its module the bar will not count it, and
   then say so and put the timings on GREEN's slate as evidence of drift
   (grep for a row first).

## C. What the centre owes, written into the certificate's row

Add a dated section to
`work/embed/a-vertexs-reading-on-an-edge-is-spelled-privately-by-each-reader-that-joins-at-it.md`
("The lift's half is built and waits here"): the branch and head
(`embed/joint-lift` @ `42a1aecdf4`), what it holds, that it was reviewed
twice by two reviewers, and what is owed before it lands with its reader:

- `Lift::joints`' `.expect()` on `surface` is `clippy::expect_used` (the
  hosted lint and mesh-meter jobs are red on it) and, by inspection,
  reachable: `Lift::read` of a loop with an `Empty` boundary on a pending
  chart gives an empty lift with `surface: None`. An invariant held by
  convention on a field; the reader's unit decides the type.
- Two surviving mutants: `joints` reading the face's stored chart in place of
  the lift's surface (no row asks `joints` of a `Lift::decided` on another
  surface, though `cover.rs` decides a lift on a cone); the structural
  shortcut widened back to every chart with no singular points (no row has a
  spline chart with no collapsed side whose `u` reach is under or in the
  band).
- Joints of another loop of equal length pass `runs`' check and answer the
  other loop's grouping (both reviewers, by probe). The length is the only
  tie.
- Two conventions for a joint's point: `JointWhole::point` is the meet only
  at `Corner`; `joint_point`, whose doc says "the convention, stated once for
  every reader", is the meet wherever a row meets a column, the singular set
  included, and every production reader is on it. `joints_on`'s `Corner` arm
  asks `corner()` again with a dead fallback. `JointWhole::point`'s doc says
  a reader at `f64` reads `joint_point`; `joint_defect` reads it at every
  scalar.
- `topo::pcurves::JointKind` beside the facade's public `profile::JointKind`,
  each with a `Corner`.
- `Lift::read` and `Lift::decided` clone the surface on every call.
- The mutant table's a1 is wider than its name (under "both ways shown and
  different read `InRun`" the unshown-way row stays green).
- `runs` and `trim_rectangle` disagree on a side that doubles back (two runs
  against one side, then a refusal); nothing reads both.

Then the tracker, in the same commit: the unit's row
(`the-lift-states-one-held-line-...`) gets a dated section saying what landed
with `embed/harmonic-corner` and that the joint record travels with the
certificate's half (`rides_with:` that row, status as it is); the
certificate's row is re-parked on what gates it now, the two units in
`injective.rs` (`the-embedding-question-levers-beside-a-shared-cell-at-how-far-the-narrower-face-runs`,
`no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question`),
in place of the lift's row. `python3 scripts/work.py lint` green.

## D. PR body

A new body for the new PR, sent to me as text pasted in a message (I open the
PR and set the body). It leads with what the PR does (the region reader takes
a harmonic corner as its meet; two verdicts turn), says in one paragraph that
it is the reader-bearing part of the unit reviewed at PR 8362 and where the
rest is, then: the two verdicts; the corrected vertex measurement; rows and
mutants; the before/after measures you have (they were taken on
`5c36ec074`: say which carry over because the code under measure is the same,
and re-take the ones that do not); the sweep reds named; seams
(`python3 scripts/work.py territory --base origin/main` on the new branch);
filed. Its gates line names its head.

## Not taken

- A `get(i)` or iterator on `LiftJoints`; the rows that build a pole fixture
  three ways (each pins a different property); `off` being `pub(crate)`.
  These belong to the centre and are listed for its unit only if you think
  they matter.

## Report (≤80 lines)

Per letter: done or not, with the row or mutant that shows it. `git diff
--stat origin/main...embed/harmonic-corner`, and one line confirming every
code hunk of it is a hunk of `42a1aecdf4`'s diff or is listed under B. The
frozen head, what you ran and did not run. Send the report with the PR body
text as soon as the branch is pushed; I open the PR at once (a branch with no
PR runs no gate), and you then poll the hosted gate on that head in the
foreground and send me its result. Then HOLD. The measures message you owed
for `5c36ec074` folds into this report.
