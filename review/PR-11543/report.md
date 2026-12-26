# Review of PR 11543, "a ruled vase whose ring turns comes back", at `a60e6a55cf5`

**Verdict: APPROVE.** 0 MAJOR, 0 MINOR, 6 NOTE, 4 style. Base is main at
`1dd45bbf6b`. All code is in `crates/step-import/src/build.rs`.

I found no wrong body, and nothing that main imports is lost. It gains more
than it says (NOTE 1).

## Claims

**1. `side_piece` answers only where a side of each wall holds the edge:
holds.** In a unit probe the second wall's side crosses the first, touches it
at a point, meets it at the edge's end, bends away, or ends inside the edge:
each is left to the section reader. So is a side that stops 3 ε short. At
0.5 ε short, or 0.99 ε off, it answers; at 1.01 ε off it does not. Columns and rows,
either direction, and a quarter circle on two different parameters all read
right.
- *Nearly closed.* Ends 0.5 and 3 ε apart are withheld; 20 ε apart answers,
  with the right stretch.
- *Two sides of one wall in the band.* On a wall 0.3 or 0.9 ε wide the first
  found wins, that far off the edge, and its distance is recorded.

**2. The distance from the second wall is stated or caught: holds.** I moved
one side of one wall in the exported text of a vase with *curved* sides
(rational walls), 48 files at each offset:

| side moved by | imports at 1e-9 | 1e-6 | 1.37e-12 | largest stated gap |
|---|---|---|---|---|
| 0.1 ε | 48 | 48 | 48 | 0.22 ε |
| 0.5 ε | 40 | 40 | 40 | 0.99 ε |
| 0.9 ε | 24 | 23 | 24 | 0.99 ε |
| 1.5 ε | 1 | 3 | 0 | 0.70 ε |
| 3 ε | 0 | 2 | 0 | 0.90 ε |
| 9 ε and up | 0 | 0 | 0 | |

- The gap is the largest that any `PcurveCertificate` states. The files at
  1.5 and 3 ε that import have certificates within ε. I take it that the wall slid
  mostly within itself, but did not check.
- **Coarse files:** read at 1,000 times the run's ε, a side a tenth of the
  file's own precision off refuses typed, as does everything past it. So a
  coarse file cannot give a wrong body unsaid.

**3. `straight_iso_end` moves no vertex main builds: holds, by the code.** It
is asked only where the vertex had no construction and no singular point,
which main refused. It gives an end only where exactly one of the two is
within the file's band of the printed point. If that wall's end is not on the
others, the body fails its certificate.

**4. A curved side comes back too: yes.** A loft builds one: a middle ring of
six arcs between two squares, or a circle and a square. Of the bodies I built,
43 have a ring that turns. All 43 come back with their edges, vertices and
volume; the ones I looked at refuse on main. Re-timing one of the walls (the
same surface on another parameter) still imports, all 12 walls, at three
speeds.

**5. The committed files and the set are as on main: holds.** The 147
committed files give the same printed result on both trees, at their own
precision and at 1e-6, at all three ε. `step-import` on the head:

| ε | unit | integration |
|---|---|---|
| 1e-9 | 222 pass | 444 pass, 1 ignored |
| 1e-6 | 222 pass | 442 pass, 2 fail, both on main too |
| 1.37e-12 | 222 pass | 443 pass, 1 fail on time under load; passes alone |

**6.** Settled by its author; I spent nothing on it.

## NOTE

1. **It also reads files main refuses for another reason, and faster.** Two
   twisted prisms cut across have walls that meet at an angle, not a turn. As
   written they import on both trees. Read at 1,000 times the run's ε, main
   refuses even the unmoved file ("the section touches or runs along a side")
   and the head imports it. The same 218 imports took 57 s here and 358 s on
   main, on a busy machine. DEMONSTRATED, sure. The body does not say so.
2. **Such an edge changes its description**, from the section of two walls to
   one wall's own curve. The body says so in general terms. DEMONSTRATED,
   sure. I found no reader that minds.
3. **A curved round trip is not in the tests**, only the unit test. The ring
   in claim 4 (`bulge 0.06`, radius 1.1, two squares) builds and turns.
4. **A side that doubles back over the edge** answers, then refuses at its
   parameters with a typed message. It is an odd net; I did not try it on
   main.
5. **Main is red at ε 1e-6, not from this PR.** `bulb_shallow_cut.step` now
   refuses (`LoopSelfMeetingUndecided`), which fails
   `tier_gate::every_corpus_import_passes_the_shared_gate` and
   `a_printed_rim_is_read_on_its_own_stretch::a_bulb_a_rim_cuts_across_is_reported_at_its_depth`.
   I found no row for it on main.
6. **The hosted run covers nothing.** The PR is a draft, so its tests were
   skipped, and `gate ok` is green on three jobs. Still to run: the kernel and
   slow-set jobs, `pncad` and `pncad-py`.

## Style

The class is Q4 and Q5: a promise that leaves its reader a question. **1
matters most.**

1. **Q5, sure.** `side_piece`'s doc: "The edge's distance from the second
   wall's side is within the file's band and no less than that". The second
   half reads as a lower bound on the distance. The sentence also stops at
   "claims nothing exact of the second", and does not say that the second
   wall's certificate states the gap later. That was the first thing I had to
   go and find out.
2. **Q4, sure.** `:33-37`, the module doc's step 3: the new clause leaves one
   line far past the rest, and "the move from the printed point" now follows
   three alternatives instead of two.
3. **Q1, likely.** `side_piece` builds the straight carrier with its own
   chord and `Running::Chord`, as the whole-side loop above it does. Two
   places now know that a straight side is carried on its line.
4. **Q2, likely.** `straight_iso_end` takes "a line carrier with a chord
   image" to mean "a wall's side". That is true today of the two places that
   write one, and nothing where they write it says so.

## Deviations

None from the row. NOTE 1 is a gain that the body leaves out.

## What I executed

A unit probe of `iso_of_wall` (62 pairs of walls, 1e-9); 64 lofts with curved
middle rings (1e-9); the moved and re-timed files (three ε); the cut prisms on
both trees (1e-9); the 147 committed files on both trees; the suites in the
table. Not run: mutants, clippy, the other crates. Straight sides moved were
the author's check. Probes: `probes.patch`, on the head.
