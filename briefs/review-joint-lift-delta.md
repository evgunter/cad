# Delta review: joint-lift (PR 8362), the fix pass

You reviewed PR 8362 at the frozen head `4c77762e30`. The fix pass ran off the
adjudicated union of the reviews of that head. This is its delta review. The
same rules as your first brief hold (`briefs/review-joint-lift.md`: work alone,
read no other reviewer's branch, report or probe, message no session but the
orchestrator, never name your model, no trailer on a commit), and
`docs/prompts/reviewer-style-lane.md` still binds.

**The frozen head is `42a1aecdf494d2e8c35a9059c5d14f86523d0b10`**
(`git fetch origin embed/joint-lift && git checkout --detach 42a1aecdf4`). It
has merged `origin/main` at `4840536970`; the unit is
`git diff 4840536970...42a1aecdf4`, and the fix pass is the three first-parent
commits `54cdbbae84`, `b71d15c69f`, `5c36ec0741` (then the merge of main,
whose one conflict was the slow-set comment block of `.config/nextest.toml`).
Review the whole unit as it now stands, not only what moved: a fix pass this
size rewrote the unit's centre (`Lift::joints`, `LiftJoints`, `JointWhole`).

The PR body is the author's account of the head; read it once, as a
hypothesis. The fix brief the lane worked from is
`briefs/fix-joint-lift.md` on `origin/embed/w3-briefs` (lettered A to I); it
is the adjudication, so a finding of yours that is not in it was either not
taken (its last section says which) or was raised by another reading.

## Claims to falsify

1. **The certified zero is gone without residue (A).** `geom-core` and
   `geom-brep` have no diff from main; `Pcurve::coordinate_line` is main's to
   the letter; no caller, doc sentence, row or PR-body claim on the head still
   leans on a structural zero being certified. The SCALAR filing
   (`a-structural-zero-is-read-off-an-intervals-bounds-with-its-decoration-unasked`)
   names every reader you know of, carries a witness someone can build, and
   its band and `design` flag are right by `work/README.md`.
2. **One decision of what a joint is (D, E).** `Lift::joints(body, band)` is
   the only maker of `LiftJoints`; each joint's kind is decided once per lift
   and its point follows from its kind (the meet only at `Corner`, the
   entering image's own value elsewhere); incidence is `decision::singular_at`
   on the surface the lift was lifted on, which `Lift` now carries. Find: a
   second place that decides a kind or a corner; a path where the lift's
   surface and the face's chart differ and the wrong one is read; a
   `LiftJoints` made, cloned, defaulted or reached from production any other
   way (`joints_stated_for_tests` included: can non-test code reach it?); a
   joint whose `point` disagrees with its doc at some kind, at either scalar.
   Is "E4 by construction" true: does every chart, a spline chart with no
   collapsed side included, read the walk's own answer?
3. **`runs(&LiftJoints)` and its check (D).** The length is the only tie
   between a set of joints and a lift. Build two lifts of equal length on
   different loops (or one lift read at two bands) and hand one's joints to
   the other: what does `runs` answer, and does anything a production reader
   does make that reachable? Say whether the length is enough for the readers
   that exist, not whether a stronger tie is imaginable.
4. **Kinds at each scalar (C1, G).** A way that is not shown breaks the run;
   the proof is read at the image's own scalar, so one stated loop reads
   `InRun` at `f64` and `Reverses` at `Interval`. Is that difference sound in
   both directions for each reader of `runs` and of kinds on the head (name
   them), or can a reader at `f64` join two rows that the certified scalar
   would break and decide something from the join? A one-row loop that closes
   reads `InRun` to itself: right for every reader?
5. **`trim_rectangle` asks no incidence (F2).** It groups rows by axis and
   exact held value itself, starting at the side the closure runs through,
   and `rectangle_patch` and `joint_defect` are main's. Check against main's
   function line by line: is the head's grouping main's on every input,
   including a loop whose closure falls inside a side, a side of one row, and
   two sides on one axis and value that are not adjacent? Is anything left in
   `quad_lane.rs` that the unit no longer needs (an import, a helper, a doc
   sentence about runs or kinds)? Then the other direction: `runs` now breaks
   at singular joints and reversals and `trim_rectangle` does not read it. Is
   there now a face on which `runs` and `trim_rectangle` disagree about where
   a side ends, and does any reader see both?
6. **What has no reader is gone (F1, F3), and what stayed has one.** No
   enclosure method, no run line. For each public or `pub(crate)` item the
   unit adds (`JointKind`'s variants, `JointWhole`'s fields, `LiftJoints`'
   methods, `Lift`'s `surface`), name its production reader on the head. An
   item whose only reader is a test, or "the next unit", is a finding.
7. **The two turned verdicts (B).** At 6 and at 10 periods below, the face
   read `TouchingBoundary` on main and reads as its principal twin on the
   head; the row asserts each against the twin's own reading; the control
   `r2_probes::r2_flush_cylinder_seat_declines_touching_boundary` is unmoved.
   If you measured this at the first head, re-take it here; otherwise check
   that the row would go red if either face read `TouchingBoundary` again AND
   if the twin's own reading changed under it (a row that compares two
   readings of one function can pass with both wrong).
8. **The mutant table.** Twelve on the head, each "built, red by name, tree
   diffed clean". Re-run by definition the ones whose rows are new since your
   review (b1, b2 on the topo row, b3, e1) and two others of your choosing.
   e1 was green at `b71d15c69f` and is red only after `5c36ec0741` changed
   the row: read that commit and say whether the row now pins the property or
   was bent to the mutant. Add mutants of your own against the new centre: a
   kind decided from the wrong pair of rows (off by one at the closure);
   `joints` reading the face's chart where the lift was decided on another
   surface; `point` taking the arriving image's value in place of the
   entering one at `Singular`. Each survivor is a finding with the row that
   should have caught it.
9. **Tests that could not fail (H).** The sweep row's identities are gone and
   what it keeps can go red (say under what); `bodies()` fails loud except
   one documented refusal that prints `SKIPPED` (is that a loud skip by
   `implementer-discipline.md` §8, and is the refusal really the documented
   one and not any `Err`?); `quad_lane`'s collapsed rows and
   `an_iso_image_holds_its_line.rs` are main's again.
10. **Docs and claims (G, I).** Every doc sentence on `JointKind`,
    `JointWhole`, `LiftJoints`, `Lift::joints`, `Lift::runs`, `HeldRun`,
    `trim_rectangle` and the re-stated pole-slit row is true on the head on
    every path. The PR body's population section says what the probe did not
    cover. The filings (SCALAR, PCERT, SELECT with its argued P3, the notes on
    charttail's, CIW's and the certificate's rows) say what was measured and
    no more, and each band is right. The unit's own row and the
    `two-definitions-...` row match the head.
11. **Nothing main certifies refuses, and nothing a reader sees moved
    unsaid.** The author's before/after measures are still running and are
    not in the PR body; the hosted gate on this head is read by the
    orchestrator. Yours: spot-check that `chart_region`'s polygons and the
    volume certificate's joint defects on four curved bodies of your choosing
    are what main reads, apart from the two turned verdicts, and say what you
    compared.
12. **Your own first report.** For each finding you raised: fixed, fixed in
    part (say what is left), not fixed, or not taken (and whether the reason
    given in the fix brief holds). A fix that mints a fresh instance of the
    defect it closes is the finding this round exists for.

## Emphasis for the style lane

- `lift.rs` whole, again: the fix pass added about as much as the first head
  did. Is there now one spelling of each thing (one joint record, one
  incidence reading, one corner), or did the consolidation leave the old
  accessors (`corner`, `joint_point`, `exit_point`, `stored_corners`) beside
  the new one with overlapping jobs? Name which readers use which.
- `joint_kind_rows.rs` (413 lines) and the sweep file (357): rows that restate
  each other, fixtures built twice, helpers that exist once.
- Comments that argue for the fix rather than state the invariant.

## Runs

As before: unique signal only (your probes and mutants; the author's mutants
re-run by definition). One `CARGO_TARGET_DIR` outside the checkout; build
once; gate-profile builds with `CARGO_BUILD_JOBS=3` and one heavy build at a
time; long jobs `setsid`-detached and polled in the foreground. Your probe
branch is the one you used before, continued (merge the new head into it or
start `-delta` beside it; say which).

## The report

To the orchestrator by `send_message` (`session_018u3gVFQSECnnYvnvggrF2a`),
at most 150 lines, then end your turn. Never name your model. It carries: a
verdict on the ladder (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS ·
REJECT); MAJOR / MINOR / NOTE findings with each claim answered, each MAJOR
marked DEMONSTRATED or BY-INSPECTION with its defect class; claim 12 as a
table; a `## Style` section in the style lane's form; the rubric (idiom and
structure, test quality, doc and comment honesty, each 1 to 5 with one line);
what you executed against what you only read; the wall-clock time and, if
your harness shows it, the tokens this round took.
