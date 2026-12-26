# Review of PR 11607: a spheroid face writes as a `SURFACE_OF_REVOLUTION`

Frozen head `9fc734b085`, and the small commit `c6fd8c0ba8` on top of it.
Line numbers are at `c6fd8c0ba8`.

**Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 4 MINOR, 4 NOTE.

The files are right: both forms are the kernel's surface to rounding, facing
the right way, at every ratio and pose tried. The main finding is that the
spline chosen is the reason for the 2.3e-4 volume error, and that another
exact spline reads about 420 times better.

## Findings

### MINOR 1. The 2.3e-4 comes from the spline's interior knot, and a knot-free exact form reads 5.5e-7

`crates/step-export/src/writer.rs:557` (`half_meridian`),
`crates/step-export/tests/fixtures/spheroid_wedge.expect`,
`work/export/a-revolved-half-ellipse-loses-digits-in-open-cascades-volume.md`.
DEMONSTRATED; the mechanism is inferred.

The PR takes the error as Open CASCADE's integral and accepts it. The surface
is right: my own 40-point flux integral over the face that FreeCAD imported,
split at the knot, gives the exact volume. But what defeats the integral is
in the file. The two quadratic spans meet at the equator with a jump in the
second derivative, and the error behaves as one quadrature rule run across
that jump would. In the committed zone, which ends at the equator, the
shipped form reads 2.3e-9; cut at other angles, so that a knot falls inside
the zone, the same zone reads 5e-6 to 1e-5.

A semi-ellipse is also exactly **one rational cubic Bezier**: control points
`(0,-c) (2a,-c) (2a,c) (0,c)`, weights `1, 1/3, 1/3, 1`, knots `(4, 4)` at
`(0, 1)`. It has no interior knot, four points and positive weights.
`review/cubic.patch` is that writer. FreeCAD 1.1.2, relative volume error:

| body | shipped, two quadratics | one cubic |
|---|---|---|
| whole, and the 4 rad wedge | -2.3e-4 | +5.5e-7 |
| zone | +2.3e-9 | +1.4e-9 |
| 2 rad band | +1.7e-9 | +1.0e-9 |
| hemispherical pit in a block | -4.6e-10 | +2.9e-10 |

This is at ratios from 1e-3 to 1, in three poses, all valid. At 1e-6 the
whole and the wedge are the same, and the others are 1e-8 to 7e-6 in both
forms once tilted. In 50 digits the cubic is as near the kernel's surface as
the shipped form. So the wedge's tolerance could be about 1e-6 where it is
2.5e-4, and most of the P3 row goes. More quadratic spans do not help: 3, 4
and 8 read 8e-5 to 1e-4 out.

### MINOR 2. A cavity with a spheroid wall still refuses, and nothing says so

`crates/step-export/src/lib.rs:108` ("What still refuses"), the PR body's
first sentence, the EXPORT log entry. DEMONSTRATED.

A block with the unit ball subtracted from its middle, stretched at any of
12 ratios, answers `ShellUnclassified`: "a spheroid face's area and volume
are not measured yet". A solid of several shells is classified by volume
before anything is written. It is a typed refusal and it should go when the
volume unit (PR 11566, open) lands, so the code is right to refuse. But the
text says that a spheroid face writes, and claim 5 fails here. No test covers
a void's reversed spheroid face either, so that path is still unread. It
belongs in the row and on `a-spheroid-face-is-read-by-every-reader-at-rest`.

### MINOR 3. The row filed on GREEN is already fixed on main

`work/green/main-red-tier-gate-refuses-bulb-shallow-cut-at-a-coarse-ambient.md`.
BY-INSPECTION.

`753b76783b` ("The shallow bulb's neck is wider than the escalation at
1e-6"), merged by PR 11606, redraws `bulb_shallow_cut.step` for this very
reason: its two sides stood exactly 1e-5 m apart. The merge of main should
drop the row, or run the test at 1e-6 and close it. That run would also reach
the three new files at 1e-6, which the PR says it did not. I did not run it.

### MINOR 4. The limit of the millimetre comparison is recorded only in the PR body

`crates/step-export/src/writer.rs:513`, and the P3 row, whose "One sliver
still meets it" section the small commit removed. DEMONSTRATED.

The commit does what it says (below). Its limit is an importer that works in
another unit. Over 300000 random pairs of neighbouring radii, the share that
the writer calls longer and that another unit calls equal is 14 % in
centimetres, 11 % in inches, 4 % in micrometres and none in metres. Those
pairs would get the ellipse, and by the mechanism the PR describes would be
misread there. It is a very small case, but the row now says that nothing is
left of it, and the comment does not name it.

### NOTE 1. The read-back rejects a correct file

`a_spheroid_writes_as_a_surface_of_revolution.rs:231` (`Revolved::off`).
DEMONSTRATED. It takes the `AXIS1_PLACEMENT`'s location for the spheroid's
centre. The entity gives only an axis line. A writer that slides the location
1 m along the axis writes the same surface, and all four read-back rows go
red.

### NOTE 2. No row pins that the comparison has no small margin

Same file, line 406. DEMONSTRATED. Margins of 4 rounding steps and of 1e-13
are green, all six rows. "A margin of 1e-9" is red, as the doc says. If
having no margin is a rule, the row holds it only above 1e-12.

### NOTE 3. The informal rules of ISO 10303-42 are unsettled for the ellipse form

BY-INSPECTION, from memory, `unsure`. I recall an informal proposition that a
`surface_of_revolution` shall not self-intersect. The whole ellipse covers
the surface twice. I could not reach the text either. The spline form has no
such question.

### NOTE 4. `kernel_sidecars::kernel_sidecar_fields_match_live_kernel` is red at the head

DEMONSTRATED. The PR says so, and its row exists.

## On the ruling of two forms

It is sound on today's evidence, and I would keep it for one reason: the
ellipse is what a reader can recognise, and it measures to 1e-14. The case
for one form is stronger than when it was ruled, though. With the cubic the
cost of the spline everywhere is 5.5e-7 and not 2.3e-4, and one form would
remove the comparison, its unit, its limit and the doubly covered surface.

## The claims

1. **Held.** `review/check.py` parses the files, evaluates the curve by de
   Boor on the file's own knots in 50 digits, and turns it by Rodrigues. 180
   files: five bodies, three poses (the third 890 m from the origin), 12
   ratios from 1e-6 to 1e6, equal radii and 1 ± 1e-15 included. The worst
   distance is 1.3e-16 of the size. Weights, knots and multiplicities are
   right.
2. **Held** for a solid's outside and a pit, by the same run, with the normal
   by finite differences. Not settled for a cavity (MINOR 2).
3. **Held by reading** STEPcode's `AP214E3_2010.exp`: `advanced_face` wr1 and
   wr6 admit a swept surface over a conic or a B-spline curve, the knot count
   and multiplicities satisfy the B-spline rules, and the complex instance
   lists its parts in order. FreeCAD reads both forms. Informal rules: NOTE 3.
4. **Held.** The writer has no pcurve, seam or trimmed-curve record, and none
   of the 180 files holds a pcurve or seam. The docs say that `v` is not the
   latitude.
5. **Broken in part** (MINOR 2). Otherwise held: none is written as something
   else. No committed fixture changed, and the golden test over them passes.
6. **Held.** My 11 mutants at the frozen head are each red in the read-back
   rows, a weight off by 1e-9 and a flipped `same_sense` included. One of
   them was a correct file (NOTE 1). At the small commit, metres and
   centimetres are red, and two small margins are green (NOTE 2). The choice
   of form is checked by the writer's own expression (Style 2); the geometry
   is not.
7. **Held.** `restated` is behind `cfg(any(test, feature = "test-support"))`,
   and `scripts/gates/test-features-dev-only.sh` passes: no manifest wires the
   feature onto a shipped edge.
8. **Broken as stated.** The tolerances fit the files shipped (2.323e-4 and
   2.27e-9 read here), and the imported surface is exact. But the wedge's
   error follows from the spline that the file carries (MINOR 1).
9. **Broken in part**: MINOR 2, 3 and 4, and Style 4.

**The small commit: held.** I compared the writer's rule with what FreeCAD
does to the whole ellipse on 900 pairs of radii from 1 mm to 316 m, one to
1000 rounding steps apart: 900 agree, and 7 of them are equal in millimetres.
The committed pair is red when compared in metres.

## Spec deviations

- The unit's row asks for an `ELLIPSE` always. Two forms are the
  orchestrator's ruling, and the row says so.
- "Every body unit 5 builds writes" is open, disclosed and scheduled.
- ISO 10303-42 was not read. Disclosed, with no follow-up scheduled.

## Style

Exercised: Q1 to Q8. The first two matter most.

1. **The volume error was accepted before the form was questioned** (Q6, Q7;
   `sure`). `spheroid_wedge.expect` and the P3 row explain at length why the
   tolerance is loose. The table in the row holds the clue: a zone is 1e-5
   out and a cap 3.6e-11. "Depends on the face, and not on the ratio" stops
   one step short of asking what differs between those faces.
2. **The choice of form is written twice, in the same words** (Q1, Q3;
   `sure`). `1e3 * polar > 1e3 * equatorial` stands at `writer.rs:527` and in
   the test at line 310, so that assertion repeats the writer. The row at 406,
   which fixes a pair of radii, does the real work, though it goes through
   the same assertion.
3. **The test's spline reader accepts one spelling only** (Q3, Q7; `likely`).
   `TwoSpans::read` asserts the text `((3, 2, 3), (0.0, 0.5, 1.0)`, and
   `latitude` assumes the weights. Any other exact form is red, the better
   one in MINOR 1 included. A general de Boor evaluation is about ten lines.
4. **`export_fixtures.rs:7` is stale** (Q4; `sure`). Its header says that
   `tests/export.rs::committed_fixtures_are_byte_golden` keeps all the files,
   the three spheroids now among them. Another test keeps those.
5. **`unconfirmed`'s module doc no longer describes the module** (Q5;
   `sure`). `validate.rs:25040` speaks of a finished body holding a record no
   gate confirmed. `restated` replaces the whole body. The rule for its
   callers ("only a door that reads the body and its records") is enforced by
   nothing.
6. **Two paths to one door** (Q1; `sure`). `step-export` names
   `topo::validate::unconfirmed`; every other crate's tests use
   `topo::test_support::unconfirmed`.
7. **The same facts are told in five places** (Q2, Q8; `likely`): the crate
   docs, `spheroid_surface`'s doc, the P3 row, the EXCH row and the `.expect`
   files all tell how Open CASCADE misreads the ellipse. `spheroid_surface`'s
   doc is longer than its code. A change of form, as in MINOR 1, has to find
   them all.
8. **A bare `1e3` for one importer** (Q7; `unsure`). The writer writes metres
   and now holds another program's internal unit in a closure. The reason is
   given, but it reads oddly beside "no hardcoded millimetre lie" in the crate
   docs.
9. **"Exactly one exception" and "is everywhere"** (Q4; `unsure`). `lib.rs:51`
   and the paragraph on conics now sit beside an exception. The next
   paragraph reconciles them, but the older sentence is still absolute.
10. **`Revolved::off`'s doc** (Q2; `likely`). It says "a fraction of the
    lesser radius". The value is a fraction along the ray from the centre,
    which on a flat spheroid's equator is of the greater one.
11. **Unwrapped lines** (`sure`): the test file's line 3 and
    `export_fixtures.rs:6`.

## What I ran

- `check_step.sh` with FreeCAD 1.1.2 (checksum verified): all 22 files pass, at both heads.
- `cargo test -p step-export` at the frozen head, my probe file added: one
  red (NOTE 4).
- `review/check.py`, `review/occ.py`, `review/sliver.py`, the cubic writer,
  and 15 mutants of the writer.
- `test-features-dev-only.sh`, and `work.py lint` at the frozen head.
- `step-import`'s `every_corpus_import_passes_the_shared_gate` at ε 1e-9, at the
  small commit: green, the three spheroid files refused as pinned.

Not run: any suite at ε 1e-6, clippy, the full gate, any importer but
FreeCAD, and a cap (my fixture for it was refused by the test support; the
pit is a hemisphere with its pole). CI has not run on the PR: its one check
is a failed merge ref, from the conflict in `lib.rs`.

The probe `crates/step-export/tests/review_n4_probe.rs` and everything under
`review/` are for this branch only.
