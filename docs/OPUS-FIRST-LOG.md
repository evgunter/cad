# Opus-first dual review — experiment log

**This is process data (an experiment log), not a design
reference** — nothing here binds kernel design; it moves out of
`docs/` when the experiment concludes.

Standing experiment (Ev, in-chat, 2026-12-24). **The protocol in
force lives in `docs/OPUS-FIRST-PROTOCOL.md`.** Each row is one file,
`docs/opus-first-log/rows/PR-<n>.md`, naming the protocol its unit was
drawn under by commit hash, so `git show
<hash>:docs/OPUS-FIRST-PROTOCOL.md` reads that version. This file
holds the dated entries: opening, instrument notes, protocol changes,
readouts' rulings and the close.

## Entries

- **Opened (Ev, in-chat, 2026-12-24).** A dual-tier unit's first
  reviewer is Opus, and a draw makes the second a Fable (OF) or another
  Opus (OO). It is a new experiment, not a continuation of the reviewer
  comparison: its question and its draw differ, and no row there is
  pooled with these. The opening era is Opus 5.6 and Fable 5.2.
- **2027-01-02: the stopping point is reached** (rule 11: 25 fair
  concurrent pairs in each arm, in the opening era). The count by the
  rows on main at `bf53dc00ac5` is about 37 fair pairs in OO and 32 in
  OF. It was made by a scan of each row's arm, kind of review and
  fairness line, and a readout counts again. Nothing was read for a
  result. **Ev ruled (PR 12450, 2027-01-02): read it out now, by an
  agent that hands out no reviews, and the draws go on until Ev rules on
  the readout.**

## Later escapes, single reviews

Rule 10's lines for single-reviewed units.

- **2026-12-25, PR 10933** (SCALAR, M). It left two readers of what it
  changed behind, and both were red on main within the day: a slow row
  that counts the margins one decision keeps
  (`a_dropped_first_reading_leaves_no_decision_at_sym`, mended by PR
  11004), and `tools/k-lint`'s roster, which looked for a wrapper that it
  took out (mended by PR 11015). The review raised neither. It had listed
  the slow rows as not run, and did not name the tools outside the
  workspace.
- **2026-12-25, PR 10920** (SCALAR, M). It added `topo::Mass` and two sums
  of `MassProperties` to the façade and left `pncad-py`'s binding census
  (`crates/pncad-py/tests/test_binding_census.py`) red, two tests of
  fourteen, until PR 11033. The review did not raise it; it listed the
  Python suite as not run. Another program saw it within the hour. Its fix
  pass after the review also asked two slow rows' whole volume bracket within
  1e-9, tighter than the reading's own resolution, and both were red until
  PR 11036.
- **2026-12-25, PR 10892** (SCALAR, M). Three `sweep` rows were red on main
  from its merge until PR 11028: a seam in the band inside its chart's side
  lost its line. The fix pass after the review did it (`7280c72ed75`, which
  made a measured line enter by its row's certificate), and no `sweep` run
  was asked for at the final commit. The review had asked for that change,
  and had noted by reading that the mint "refuses there and does not fall
  through to the general lane"; it named no row that would show it.
- **2026-12-25, PRs 10934 and 10940** (SCALAR, M each). The first added two
  rows and the second one that were red off the default ε, at 1e-6, at the
  least ε or at both, until PR 11082: a length written once stood beside ε,
  and the kernel was right in all three. The first review listed every ε but
  1e-9 as not run. The second did not say which it had run.
- **2026-12-25, PR 10970** (SCALAR, M). Check 6 began to say that it had
  not read a spline face's side (`SplineSideUnread`), and one `sweep` row
  that compares a body's whole list of findings, `offc_r1_probes`' stranded
  spline cap, was red on main from its merge until PR 11058. The review did
  not raise it; it listed the changed `sweep` rows as not run.
- **2026-12-25, PR 11042** (CENSUSREAD, no letter logged). It left two lint gates red on
  main from its merge until PR 11145: a new search with no escalation marker,
  and a marker whose site had gone. The review did not raise it, and the
  orchestrator merged on a compile check, with `scripts/run-gates.sh` not
  run.
- **2026-12-25, PR 11092** (SCALAR, single, no letter logged). Its count of
  how often a torus's faces claim it refused two sound bodies, and two slow
  rows of `sweep` were red on main from its merge: a bend at `Sym` whose major
  radius has a box of a micron, whose faces the count could not enter though
  their closed form reads them (PR 11343), and a torus less a groove that only
  touches it (PR 11325). The review found sound rings with a slot newly
  refused, and neither of these. `sweep`'s slow set had not been run before
  the merge, and the PR's body did not say so.
- **2026-12-26, PR 11129** (SCALAR, M). Its gate refused sound unions of plain
  solids whose joined faces share a rim and no area, where one of them passes a
  point of that rim twice: 30 of 11,520 random orders, until PR 11305. Three
  slow rows were red on main from its merge: two of `sweep`'s notch, for the
  same reason, and a seat's row in `topo` whose own expectation was wrong. The
  review asked whether anything sound newly refuses, and found another class
  that did; its grid had no face that meets a point twice. Nobody ran the slow
  rows. Four lint gates were red as well, until PR 11269.
- **2026-12-26, PR 11219** (SCALAR, M). It refused sound bodies that rest on a
  plate at one point beside a corner on record, with nothing left to record: a
  disc on its rim, a ball, a leaning ring, until PR 11319. No row went red,
  because the rows' helper dropped every undecided pair. The first review
  found one sound body newly refused, a ring on its lowest circle, and none of
  these. The count that found them had been promised in the PR's body, and was
  taken after the merge.
- **2026-12-26, PR 11260** (BOXFINISH, M). It made `geom-brep` read a graze of
  a far-centred conic against a plane wrong at `f64`, at every seed: up to 182
  of 2,000 poses at a centre 1e6 off. The new bound is read from the start of
  the run, and over a whole turn that start is as far from the graze as the
  centre is. A slow row was red on main from the merge. The review did not
  raise it, and the hosted runs left the slow set out. ATTEMPTS found it five
  hours later.
- **2026-12-26, PR 11204** (SCALAR, M). It refused sound balls whose one loop
  passes both poles and one of them twice: a hole on the revolve's seam, less a
  wedge over both poles, until PR 11362. Of 2,537 results of 600 random scenes,
  34 that built before it refused after. No row went red. The count of its own
  that found nothing was over the faces of the fast sets, and no body there has
  such a face. The review of PR 11306 met it the same day.
- **2026-12-27, PR 11671** (BOXFINISH, single). No box that read an edge's
  touch on a face along a tangent line certified any more: the reading of where
  each member's touch can be logged six verdicts that `f64` has not, so every
  leaf parted from its witness. The union of two discs that touch along a ruling
  had certified before it. No row went red, because the unit's rows compared
  the answers and what was left open, and never the verdicts. The review did not
  raise it, nor did the PR's body say that whole records were not compared. The
  review of PR 11788, which used the same reading at a second place, found it
  the next day.
- **2026-12-27, PR 11705** (BOXFINISH, M). It named two solids clear over a
  finding of its own about them, where the gate separates their boxes: two
  blocks that cross at a corner, their tops in the band of one plane and their
  undersides in the band of another. The finding still refused the body, so
  nothing certified on it. The review asked that a pair left open be unread,
  and the fix pass after it wrote that for the probe's side alone. The
  orchestrator read the fix and did not raise it. The author's own count over
  topo's fast set, run after the merge, found it the same day: 4 readings of
  1,049.
- **2026-12-27, PR 11693** (BOXFINISH, M). It newly refused `wlong/41`, which
  main built under a wrong name, and refused `wlong/1405`, which its own head
  had built before the fix pass. The review asked that a parted line belong to
  the faces that it runs in or along, and not to those that it only touches,
  and nobody asked what that says at a corner where the line ends: the corner's
  copies had nothing left to divide them. Another lane's run of the 2,100 wedge
  documents saw it the same day.
- **2026-12-27, PR 11156** (BOXFINISH, no letter logged). Four of 2,600 drawn
  bodies that built before it refuse `RingIslandUnread` since, each a cut
  through a loft's spline wall, and one that refused builds
  (`a-loft-cut-by-a-leaning-rod-refuses-its-ring-since-pr-11156`, found by
  IMPORTGATE's survey). The review did not raise it: of the families that the
  body lists for its draws (over 100,000 operations) none has a spline wall, and
  the body said that no row pins an aim that such a wall offers no path to.
- **2027-01-02, PR 11605** (ONEROUND, M). It moved what eleven slow rows read,
  from its merge on: nine of `geom-brep`'s, two of which refuse on another limb
  and seven of which leave a node off its ray or refuse there, a lobe row at the
  least ε, and a turned node pair (mended by SECTARMS). GREEN bisected them. The
  review did not raise them: it listed `geom-brep`'s slow set as not run, and so
  did the PR.
- **2027-01-02, PRs 11815, 11713 and 11642** (ONEROUND, single, full). Each left
  one or two slow rows red, found by GREEN's bisections. 11815: a union's two
  orders 1.9e-12 apart in volume at 1e-6, and a turned node pair at the default
  ε. 11713: a torus lens refused at every ε until PR 12387, and a plate certified
  in four leaves for one at 1e-6. 11642: eight poses of a split census that stop
  elsewhere at 1e-9. No review raised them, and each had listed the slow rows of
  that crate as not run.
- **2027-01-02, PR 11711** (ONEROUND, single, full). One probe row refuses at the
  least ε since its merge. Also, a fuzz row that the PR added is red at a seed
  where the kernel is right: its judge counts one root for a touch that has two
  within ε
  (`work/oneround/main-red-a-circles-crossing-of-a-cone-is-missed-at-a-seed.md`).
  The review raised neither.
