# Review of PR 12491 at 23db8714a4f: one call cuts a thread

**Verdict: NOT-MERGEABLE-AS-IS.** Where the call builds from a right use, the
thread is the ISO one, in every size. But the call refuses faces by the way
they point, its advice for a whole shank fails or cuts into the bolt's head,
and its check of a hole accepts one with a seventh of a thread. The fixes look
small. Probes and logs: `newverbs/review-thread-call-iapcyg-probes`, `review-thread-call/`.

## Findings

**MAJOR 1. A hole whose face points along +y, and a shank whose end points
along -y, are refused.** `crates/pncad/src/thread.rs:449` (`same`), used at
`:513`, writes the mate with the identity orientation. The tap and the die are drawn
along y, so a face pointing exactly the other way is `mate_backwards`. The call
returns with no error, and the build then refuses. DEMONSTRATED (`p10.py y`):

| end points along | bar | plate |
|---|---|---|
| +y | built | **refused** |
| -y | **refused** | built |
| +x, +z | built | built |

Turned parts lie along y here, so a turned bar cannot be threaded at its lower
end, nor a turned or standing plate tapped from its top. The refusal tells the
person to write "the orientation x: +x, z: -z" on constraint 1 of a placement
that they did not write. Writing it by hand does build the right thread on the
plate (`p13.py`). Every row and the guide extrude along z, so none sees it.

**MAJOR 2. "Along a whole shank, write it longer than the shank" fails on a
plain bar, and on a headed bolt cuts the head with every assertion green.**
The advice is at `thread.rs:64-67` and in the stub (`pncad.pyi`, `Doc.thread`:
"along a whole shank, is written longer than it"). DEMONSTRATED:
- Bar 12 mm long, `length=13 mm` (also 12 and 12.3): the thread is right, and
  the fifth assertion always fails, since the die leaves no face there. It says
  that the reference "disagrees with the recipe ... Recourse: rebind it", which
  is no help, and the recipe did not change (`p2_wrong.py`, `p15.py`). So the
  body's "a thread that is right holds them all" is wrong.
- M6 shank 3 mm long under a 10 mm head, `length=5 mm`: the die goes 2 mm into
  the head and cuts a ring well out to 3.6 mm. 735.1 mm3 for a right 770.9.
  **All five assertions hold** (`p6_shapes.py neck`).
- The same bolt with `length` exactly 3 mm: the body is right (770.9) and the
  fifth assertion fails as on the bar.
So a fully threaded bolt is never both right and green.

**MAJOR 3. A hole with hardly any thread passes every assertion.** The most that
a hole may be is the size's whole diameter (`thread.rs:519`, used for both).
The body states the bound and not what it lets through. DEMONSTRATED, all
assertions hold (`p2_wrong.py`, `p10.py h`). The share is the bolt's crest over
the hole's wall, on the full depth:

| tapped | in a hole of | share of the depth |
|---|---|---|
| M7 | 6.8 (drilled for M8) | 14% |
| M18 | 17.5 (for M20) | 17% |
| M4 | 3.75 (for M4.5) | 26% |
| M9 | 8.5 (for M10) | 33% |
| M6 | 6.0 | none: a scratch 0.025 mm deep |

This is what one edit of the size gives, M8 to M7, where the hole was drawn by a
number. The guide says the two assertions say that the hole "has a diameter that
the size can be cut in". A shank has no such gap, as its two bounds are `fit` apart.

**MINOR 1. Three wrong threads leave all rows green.** DEMONSTRATED by mutants
of `thread.rs`, 8 of 8 rows passing:
- a **left-handed** thread, as the author suspects;
- **leaning flanks** (the root's flat moved a sixteenth of a pitch, about 24 and
  36 degrees for 30 and 30), which the author does not name. An area by height
  cannot see it, and both corners keep their radius;
- a **tap out of place in z**: started at 0.3 or at 1.1 pitches for 0.6, or a
  fifth shorter than asked.
No assertion of the call sees any of the three either. The body
names only the depth as "not caught", and the guide says that the others "fail
where the thread asked for is not on it". One row that checks points of the
walls by angle and height would hold all three.

**MINOR 2. Three bounds of the assertions are held by no row.** DEMONSTRATED,
each survives: a shank's least diameter without the clearance; the most diameter
at 1.1 diameters (no row sees `AtMost` fail); the second corner reading the
first one's edge.

**MINOR 3. `Recourse::OneRow` gives advice that cannot work.**
`crates/editor-core/src/coincide/replay.rs:883` (`gap`) takes any length of each
size. With `one` an M2 read by its diameter and `two` an M16 read by its pitch,
both 2 mm, `run_checks` says "make one and two name one row of a table, so the
two lengths are one". No row makes them one: a diameter is not a pitch.
DEMONSTRATED (`p5_rows.py`). M3 and M24, and M2.5 and M20, are the same. The
`OneVariable` arm is proved by a replay before it is offered, and this is not.

**MINOR 4. A tool that misses is told as a stale reference.** `length=0`, a die
past the end, a hole called as a shank and a bar called as a hole all fail with
"the recorded reference disagrees with the recipe as it stands ... rebind it".
Nothing is to be rebound: the thread is not there. DEMONSTRATED (`p2_wrong.py`).

**MINOR 5. `docs/GUIDE.md` 3.4 says that the clearance follows the size.** "Make
`screw` an M8 and the bar, the thread and its clearance all follow." It is 0.05 mm
before and after. DEMONSTRATED (`p11.py`).

**MINOR 6. A chamfered end or mouth is refused, and the guide does not say so.**
`crates/sweep/README.md` `[sweep.screw]` has it as
*Not yet*. The guide lists the other limits and not this. The rim of a chamfered
end would also fail the least diameter (4.8 for 5.95). DEMONSTRATED (`p6b.py`).

**NOTE 1. A nut blank whose bore is revolved cannot be tapped from either face.**
From -y, and from +y with the orientation mended, M6 of two bores and two heights,
M8 and M10 all refuse: "a face's boundary could not be mapped onto its surface
... a kernel defect ... report it". A disc turned solid and then drilled is
tapped. DEMONSTRATED (`p12.py` to `p14.py`). Likely the kernel's and not this
unit's, but I did not run it on main. I found no row for it.

**NOTE 2. A hole's clearance may be negative with everything green**: -0.05, -0.3
and -0.9 mm on an M6 all hold, and the bolt does not enter. A shank's is caught.
So does a bar called as a hole at -0.05. DEMONSTRATED.

**NOTE 3. Two clearances add up.** The guide's stud and nut have 0.1 mm of play
on the diameter and 0.058 mm along the axis. The guide states no play.

**NOTE 4. Refusals of arguments are typed but name other things.** `length=5.0`
is told of "slot loop 0 step 0 · point y", and `size="M6"`, the first thing that
a person tries, of "failed to extract enum VarArg". DEMONSTRATED (`p11.py`).

**NOTE 5. The dispatcher's claim 7 is not what the files do.** `coincide*.rs`
holds advice about a coincidence and no check of a fresh size. That check has
new rows here and no new code.

## Claims

1. **Held, where it builds.** All 23 sizes, shank and hole, 1e-9: every mesh
   vertex of the walls (7,400 to 32,000 a body) is within 8e-8 mm of the basic
   profile, written down apart from the code, as a right-handed thread. As a
   left-handed one they miss by 0.19 to 1.6 mm. About 17,000 points by winding
   number, 0 wrong. The die's foot is where asked in all 23.
2. **Held.** Radial gap 0.05 mm all round with the parts centred, M6 and M8,
   from both cut bodies. Nothing says the play (NOTE 3).
3. **Broken**: MAJOR 2 and 3, NOTE 2. Too thin, too thick, a cone, a
   length of 0 or less, a hole as a shank and a deleted or unknown size all fail
   or refuse. A length under a turn holds. A rim of the bar's other end gives the
   right thread. Not run: an end that leans, a rim off the end's axis.
4. **Broken**: MAJOR 2 is a right thread that goes red. The list of what is not
   caught is short (MINOR 1, MAJOR 3). At 1e-8 to 1e-6 and 1e-11 what is built
   holds.
5. **Held.** M6, M8, M10, M5 and back: the same names of every face, edge and
   vertex, shank and hole, and the same saved text on return. Held after load, in
   a pinned part (pin unmoved, then moved) and in a part split out. Undo itself
   was not driven, only the edit back.
6. **Held in Python.** Nodes read, edit and delete singly; a second thread at the
   other end and a second hole in one plate build, and both go to M8 (the bar).
   Repeating the call on the same rim refuses, since the rim is cut away. Lost
   after it: that the nodes are one thread; none has a label. **Viewer not run.**
7. **Broken** as MINOR 3. The size rows read right; no edit was fuzzed.
8. **Mostly held.** The guide's block runs, and both parts hold at M6 and M8.
   Wrong arguments raise typed. Words: MAJOR 2, MINOR 5 and 6.
9. **Held.** Opt 1, 1e-9, slower of two: rod 1.1 and 0.9 s, plate 2.7 and 2.1 s.
   Rod at 1e-6: 1.2 and 1.0 s. All below the body's figures. Tolerances: the
   body's table reproduces in every cell, and its hole at 1e-6, which it did not
   run, is refused in all 23. At 1e-11 all 46 hold.
10. **Broken**: 16 mutants, 7 red. Survivors: left hand, leaning flanks, three of
    the tap's z and length, the shank's least, the most, the second corner, and
    `RING` at 0.51, which changes no thread within the bounds.
11. By inspection: hand, starts and a letter fit as new arguments. What saved
    documents would keep is the fifth assertion of MAJOR 2, the bound of MAJOR 3
    and the identity orientation of MAJOR 1, so mend them before people save.
    Threads to 80 mm (80 turns) build, in 10.4 s.

## Deviations

- The row's call takes "M6" or "M6 x 1". This takes a size variable, so a person
  first declares a table and a size. **SILENT** in the row and the body.
- Fit by letter, tap's depth, shank with no clearance: disclosed, each with a row.
- MAJOR 1, and "a thread that is right holds them all": **SILENT**.

## Style

Exercised: Q1, Q2, Q3, Q5, Q6, Q7, Q8. Q4 only for the two limits.

- **(matters most, sure)** `crates/pncad/tests/all.rs`, `area`: the oracle reads
  `DEPTH` from the crate under test, so the volume rows move with it. At 17/24 of
  the height only the M1.6 hole row goes red, by its drilled width. The sibling
  tests write the number themselves (Q3).
- **(matters, sure)** `Threaded::checks` is a `Vec` read by position, whose length
  depends on shank or hole. The order is told again in the Rust doc, the stub and
  the tests. Named fields would say it once (Q7).
- **(matters, likely)** Orientation, hand and "past the end" live in comments
  (`thread.rs:330`, "its first end faces out of it") that nothing checks. MAJOR 1
  is in that gap (Q2).
- (sure) `.config/nextest.toml:61-64`: the new lines are put inside the list above
  them, so `topo census::face_pair` now reads as a thread's row (Q8).
- (sure) Docs of `die` and `tap` say less than the `Tool` that they answer (Q5).
- (likely) `place` picks the first output where `outputs(of).len() > 2`, a count
  that stands for "is it a screw". Its callers know which it is (Q7).
- (likely) The thread's depth, 0.541265877, is also in `screw_fit.rs` (twice),
  `a_document_sweeps_along_a_screw.rs` and `a_threads_mesh_runs_along_its_flank.rs`.
  All agree (Q1).

## What ran

- Two wheels of the frozen head, at opt 0 and opt 1, and 16 probe scripts on them:
  46 bodies against the profile; about 50 wrong uses; 184 bodies over 1e-6, 1e-7,
  1e-8 and 1e-11; edits, pins, a split; the guide.
- The thread rows of `pncad::all` at 1e-9: 8 of 8, then under 16 mutants.
- Not run: whole suites, clippy, fmt, the viewer, the thread rows at other tolerances.
- The hosted "gate ok" on this head is green with every test job skipped, so it is
  no evidence.
