# Review of PR 11709: a STEP import reads two crossing rods of nearly one radius back

Head `3276e7102a8`, against its merge base `7cdf33be92d`. Single full review.

**Verdict: NOT-MERGEABLE-AS-IS.** One MAJOR: the new path can import a wrong
body and say nothing. A one-sided check is the cause, and a trial cure of a
few lines stops it and keeps the rods. Everything else is MINOR or below, and
the repair does what it is for: of 64 bodies written and read back, main reads
4 and this PR reads 55, and none that main reads is lost or changed.

"Shown" below means that I ran it. "Read" means that I read the code only.

## MAJOR

### M1. An edge can be built the other way round its loop, and the body ships

`crates/step-import/src/build.rs:2362` (`read_back`), `:1638` (`own_piece`'s
doc), `:2205` (`running_within`). Shown, sure.

The third step of the proof asks that the built trim lie inside the printed
curve's tube. It does not ask the converse. The doc of `own_piece` says that
this step shows that the built trim runs beside the *whole* of the printed one
"and not round the rest of a loop". That holds only where the rest of the loop
is longer than the tube is wide. Where an edge is nearly a whole loop, the
short arc that it leaves out lies within the tube's radius of the edge's two
ends, so it passes.

Which way round is built rests on one reading: the printed curve's tangent at
its middle parameter. A curve that runs back on itself there gives the wrong
sense. The tube proof admits such a curve, because every point of it is on both
walls. On main the same wrong arc is caught by the band (10 ε_in). Here the
band is replaced by the tube's radius, which is four orders wider in the case below.

**End to end:**

1. A rod of radius 0.5 is united with one of 0.4 across it, 0.1001 off its
   axis, so the walls meet in one loop. A plug of radius 3 mm is cut out at the
   loop's lowest point. What is left of the loop is one edge 5.776 m long, with
   its ends 6 mm apart. The body is written to STEP.
2. In the file, that edge's spline is refitted to the same curve. It runs back
   on itself for 20 µm at its middle, and is slid by 6e-8 m along the walls
   where they cross at a small angle. ε_in is declared as 2e-8 m.
3. The file is read at ε 1e-9:

| file | main | PR 11709 |
|---|---|---|
| as exported | not run | volume 3.42124748 (the native body's) |
| slid, no fold | not run | volume 3.42124748 |
| slid and folded | refuses, `EdgeOnDescription` | **imports, volume 3.86415885** |

The at-rest gate passes the wrong body, although its two walls run through
each other. It reports `moved_by` 2.8e-3 m, while part of the printed edge
stands 1.06 m or more from the edge that was built.

The tube's radius there is 4.8 mm. With the plug at 6.5 mm the PR refuses the
same file, so the hole is as wide as the tube. At the level of the functions
alone (radii 0.5 and 0.49), gaps of 1e-4 to 3e-2 rad with a fold of 1e-5 or
1e-4 rad build an arc of 0.05 to 19 mm for a printed edge of 3.5 m in 14 of the
15 cases that ran, and `read_back` accepts each. On its old band it refuses all
14.

I made this file by hand. No exporter that I know of prints a 20 µm fold, and
I found no wrong body without one. I grade it MAJOR because main refuses it,
the PR's text says that the case is excluded, and nothing downstream sees it.

**A cure that I tried**: also read the printed trim against the *cut* built
trim (`stand_off` over the built window), at the band that `off` gives. The
wrong file then refuses ("at least 1.06 m"). The unfolded file, the 0.4999 rods
at 1e-9 and a turned pair at 1e-6 import as before. My trial refuses on a
proved miss alone. The real one must refuse too where the distance is not
settled.

## MINOR

### m1. Some of the rods the title names still do not read back

`build.rs:1660`. Shown, sure.

Radii 0.5 and 0.4999 at ε 1e-6, with the thin rod turned about its own axis by
45° or 135° (which only moves its seam), refuse with `EdgeOnDescription`. The
PR's table says "back" for that pair. Of 15 seam positions at 0.4999 that I
read at 1e-6 (axes at 90°), 13 come back. All eight at 0.4995 and all ten at
0.499 do.

The cause is the second tube, the one round the whole *built* turn. It
escalates (transversality margin 1.93e-6 in the band 1e-6 to 1e-5), though the
printed curve's own tube is proved at 7.3e-3 m. With that call switched off,
both files import with the native volume. Either the second proof goes (see
"A simpler form") or this needs a row.

### m2. The section-point check has no test

`build.rs:1672`, `:4026`. Shown, sure.

The PR body says that each new row goes red when the check it is about is taken
out. With `section_point_within` replaced by `true`,
`a_printed_curve_names_the_piece_it_runs_beside` still passes. Its neighbour
loop is about 0.2 m away at the nearest and the tube 0.03 m wide, so `off <= beside`
refuses it first. No row holds `read_back`'s tube check against the other way
round a loop either (read, likely), which is how M1 got through.

### m3. `moved_by`'s public doc is no longer true

`crates/step-import/src/lib.rs:679-681`. Shown, sure.

It says that the bound is loose by no more than the file band's zero, "which
any bound here is within". A file read at ε_in 5e-9 m now reports 1.14e-7 m.
The rods report 9 to 15 ε. A reader who takes the field to be at most ε_in is
now wrong.

The same premise is stale in `build.rs`'s module doc (step 2, "a printed
carrier the file band reads off the built one refuses as the file's") and at
the top of `on_built.rs`.

### m4. The suggested ε_in can be many times what the file needs, with no row

`build.rs`, `agrees_at`. Shown, sure.

The author is right that it can be larger, and it does matter to a person. I
slid the 0.4999 rods' curves by 1e-7 m near the closest approach. The file
refuses at 1e-9 and says to import with ε_in ≥ 1.2e-7 m. It reads at 5e-9 m,
24 times less. A person who follows the advice reads the *whole* file that much
more coarsely. On a similar file (pushed 3e-8 m out of the walls), a declared
ε_in of 2e-7 m refused on another question, "import with a much smaller ε_in".
CLAUDE.md asks for a file under `work/`, and `reviewer-style-lane.md` Q6 asks
that a disclosed gap be scheduled.

## NOTE

- **n1. How far a built edge may stand from the printed one.** From the printed
  curve to the built one, `moved_by` is a certified upper bound. From the built
  one to the printed, what is reported is `back.proved` (`build.rs:2395`), a
  *lower* bound. On main that hid at most 10 ε_in. Here the only certified
  limit is the tube's radius, which is millimetres. In every sound file I read
  the two agreed. Taking `back.sup` on this path would make the report true by
  construction. (Read, likely.)
- **n2. A refusal can change to one about another edge.** Four files that both
  trees refuse at 1e-6 now get past the first edge and stop at a later one. Two
  of them lose the ε_in offer: a 0.52-to-0.48 cone with a rod of 0.499 now says
  "where an edge's surfaces meet … is undecided", and 0.4 in 0.5, 0.0999 off at
  70°, says that an edge's section lies in the band. Neither imported before,
  and the new sentence names the real obstacle, so I do not call it worse.
  (Shown, sure.)
- **n3. Near-tangent cones do not gain.** Three cone-and-rod files at 1e-9
  refuse in the same words on both trees. The PR does not claim them.
- **n4. The at-rest gate passed a body whose walls cross** (M1). That is not
  this PR's, but the edge proof must not lean on the gate.
- **n5. The gate has not run**: the PR is a draft. The runs that its body
  reports are local ones, and the table is from an earlier head, as it says.

## The questions that were asked

1. **Can it accept a wrong edge?** Yes, by M1. The other attacks failed or are
   excluded by the proof:
   - *The neighbouring branch*: excluded, for each tube holds one arc and the
     point is in both.
   - *A tube so wide that another edge fits*: this is M1, and I found no other
     form of it.
   - *The ball in both tubes*: sound. The printed middle is within `off` of the
     built turn, so the ball of radius `round_built - off` about it is in the
     built tube, and `-add_up(-round_built, off)` rounds that down.
   - *The cube against the ball*: sound. √3·(1/2 + 1/16) = 0.974 < 1, and the
     root found lies on the cube's boundary.
   - *`off` read twice*: sound. Both readings are upper bounds and the lesser
     is kept.
   - *Near a node*: a tube with a node end answers no radius, so the edge
     refuses. (Read.)
   - *A curve that leaves the wall between samples*: limb 2 bounds the whole
     curve. A refit 9.5e-9 m off its wall was refused by it. (Shown.)
   - *Past its vertices*: the vertices are still held to the file's band.
     (Read.)
2. **`analytic_rung3` for other callers**: unchanged. The same checks run in
   the same order with the same errors. Only a clone became a move. (Read,
   sure.)
3. **Files that import on main**: the table below. Every line that main reads
   is identical on the PR, volume, pad and `moved_by` alike.
4. **How far, and is it said truly?** n1, m3, and M1 for the false case.
5. **Simpler form, public functions, tests**: next section and m2.
6. **The suggested ε_in**: m4.

### What was drawn

Bodies made natively, exported, and read on both trees: radii 0.4 to 0.4999
against 0.5; angles 90, 75, 70, 60 and 30°; offsets; seams turned; cones
against rods; union, cut and common.

| ε | files | main reads | PR reads |
|---|---|---|---|
| 1e-9 | 23 | 4 | 20 |
| 1e-6 | 41 | 0 | 35 |
| 1.37e-12 | 1 | 1 | 1, the same |

Each body that came back has the native edge and vertex counts, and its volume
is the native one within the two pads. A second file at 1.37e-12 did not finish
in 55 s on either tree. I made no body of nearer radii at that ε. Both senses
of the loop were read through the two loops of each body, and through M1's
file.

### A simpler form

- `off <= beside` already excludes any other piece that stands farther off than
  the tube is wide, which is why m2's test cannot fail.
- The carried component already holds a certificate of its own tube, at the
  run's ε (`CarriedComponent::certificate`, `geom-brep/src/pair_section.rs`).
  Reading that radius would save the second proof and cure m1. I did not check
  that the radius can be read from outside the crate. (Unsure.)
- `analytic_tube_radius` is owed. `section_point_within` is owed only if the
  "same piece" step stays in its present form.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q6, Q7. Q5 and Q8 only in passing.

- **Q4, the one that matters most.** The widened band was a premise of
  `read_back`: its own doc argues from "never by that". The change swaps the
  number and keeps the argument. (`build.rs:2347`, sure)
- **Q2.** `own_piece`'s doc hands a claim to `read_back`, and `read_back`'s
  hands it to "the ends the vertices fix". Neither function states what it
  proves alone, so the gap falls between them. (`build.rs:1638`, `:2347`, sure)
- **Q7.** `off` and `beside` travel as two loose `Option<f64>` through `Chosen`,
  `build` and `read_back`, though `beside` is never set without `off`. The
  comment on `beside` says which case it is. (`build.rs:192`, `:2351`, likely)
- **Q7.** `read_back` may run `stand_off` twice, the second time at the tube's
  radius, where "settled" means to within an eighth of millimetres.
  (`build.rs:2378`, likely)
- **Q1.** `running_with` and `running_within` differ by a band, as
  `spline_param` and `foot_within` do by a counter. It is a small family of
  pairs named by suffix. (`build.rs:2160`, unsure)
- **Q3.** The two rod tests cost 430 s and 212 s unoptimised, and stand on one
  seam position each. The 1e-6 pair at a turned seam takes seconds optimised
  and would have found m1.
  (`tests/rods_of_nearly_one_radius_read_back.rs`, likely)

## Not done

- I did not compile or run the PR's own integration tests or `geom-brep`'s. I
  ran one unit test of the PR's, with a fault planted.
- I did not check the claims about 168 moved-wall files, nor `wild.rs`.
- No interval or probe scalar run.

## Running the probes again

`git apply review/PR-11709/probes.patch` on the head adds a test target
`review_11709`, a unit probe in `build.rs`, and switches read from the
environment: `OWN` prints each step, `NOTB` drops the second tube, `NOPT` the
section point, `NOBACK` the tube check, `FIX` adds the trial cure.

- `scripts/make.sh` writes a body and `scripts/rd.sh` reads one, on the built
  test binary, copied beside them as `pr.bin`, `base.bin` or `dbg.bin`.
  `scripts/cases` and `scripts/g6` are the bodies drawn.
- M1: run the `plugged` test with `OUT=plug.step FOLD=1e-5 OFF=.1001 HALF=.002
  PLUG=.003 CAD_TOLERANCE_EPS=1e-9`, then
  `python3 -I scripts/slide.py plug.step.fold slid.step 6e-8 2.E-8`, and read
  `slid.step` at 1e-9.
- m4: `scripts/pushy.py` on the exported 0.4999 rods, with 1e-7.
