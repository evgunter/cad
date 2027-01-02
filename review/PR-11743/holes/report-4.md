# PR 11743, holes in spline walls: the head joined with main

Read at `6151589a99`, against my last head `aed3a16917` and against main at
`ad8d9d574a`, which it holds. **u** is the file's stated uncertainty, ε the run's.

**Verdict: APPROVE-WITH-FIXES.** The 808 files and the bumps are right. But the join
costs main some sound cone files (M3), and that wants mending before the merge.

## Findings

### M3 (MAJOR, sure). Narrow cones that main reads are refused

Half a cone cut through its apex, with a pocket whose side edges are hyperbolas
printed as splines, and no bound labelled outer. Of 312 such files main reads 232 and
the head 215. The 17 lost are all on cones of 1.5 to 6 degrees of slope. With the
bound labelled, each imports. No body is wrong: the refusal is "a face with several
bounds, one of which passes through a pole or an apex".

- **Input:** `round-4/lost-on-the-join.step`: 3 degrees, 0.1 m high, a pocket from 10
  to 95 % of the height. The rest: `round-4/hypgen.py`, `hyperbolas.txt`.
- **Cause:** `outer_along_the_axis` (`crates/step-import/src/chart.rs`, 824) takes
  the shadow's length as sqrt(arc² − rise²). **As a bound that is right for any
  curve**, a climb that is not even included: the arc is no shorter than the vector
  (shadow, rise). But for a spline, `arc` is `length_upper_bound`, some per cent
  over the length where its speed varies. On a narrow cone the shadow is a small
  part of the length, so the excess is many times the shadow. The side then reads
  as loose, and the holding as "between samples".
- **Finer sides do not help:** `sampled` halves a side by how it follows in space.
- **Tried:** the 3-D side's own excess, arc over chord, put on the shadow's chord.
  All 17 come back and the head reads the 232 that main does. That was a trial and
  is no bound. A sound form (not run) is `length_upper_bound` of the spline with its
  control points moved along the axis onto the plane.

A conic's `arc` is its chord, so its shadow comes out exact. 84 more half cones, of 1
to 75 degrees, whose edges import reads as lines and circles all import at the right
volume, labelled or not. No file of either set was given the wrong bound.

### n12 (MINOR, sure of the answer, by reading what follows). A graze hides the crossing at the vertex

`topo::crossing_along` refuses at a stretch inside the span before it looks at the
roots, and a proved touch is now such a stretch whose word is `Graze`. So a spline
that crosses the surface at the vertex and touches it elsewhere is answered `Graze`
(`round-4/graze.rs`), and so by `root_along` against a plane. Import takes a graze as
"fixes nothing here" (`RootRead::Decided`), where it was "not read".

- **No wrong vertex:** the change only takes answers away. What it leaves is held to
  the file and to every surface as before.
- **A sound file can refuse** (likely, rare; I built none). In `rooted` a graze
  against a plane sets `decided`, so a second pair that is not solved no longer leads
  to `crossed`. The vertex is then footed on one carrier from its print, which for a
  print coarser than ε can stand off the others.
- **The wrong words** (by reading): in `root_or_crossing` a graze is now no error, so
  a root that the file contradicts is given back, and the file is blamed for what was
  not read. That is mutant 30's case again, by another way in.
- **What would mend it:** a proved touch holds no other root, so where a crossing was
  read in the span a touch elsewhere can be passed over, and `Graze` kept for a span
  without one.

## The 808 files and the bumps

| set | files | main | last head | head |
|---|---|---|---|---|
| 62 bodies, ε 1e-9 | 62 | 25 | 62 | 62 |
| at 1e-6, at 1.37e-12 | 33, 12 | 11, 4 | 33, 12 | 33, 12 |
| cut to 7, 8, 9 digits, 1e-9 | 186 | 52 | 100 | 119 |
| cut, 1e-6, 1.37e-12 | 99, 36 | 32, 12 | 97, 28 | 97, 28 |
| vertices moved, 1e-9, 1e-6 | 248, 132 | 96, 43 | 192, 130 | 215, 130 |

- **Against main:** nothing that main reads is lost. Of the 275 files that both read,
  240 bodies are the same byte for byte. The other 35 are cuts of four bodies (3, 64,
  69, 70), which differed from main before the join too, in some points' last digits.
- **43 gained.** 42 were refused by the at-rest gate and one (44 with a vertex moved)
  at a section. All have the uncut body's counts. Their volumes are within 2e-7 of
  its, and their vertices within 1.01 u of its.
- **One lost, rightly:** 42 cut to 9 digits. Its print (#616) stands 1.07 u off its
  wall. Main refuses it too.
- **395 of the 653 bodies read by both heads changed in bytes.** The cause is main's:
  its sections are fitted with fewer control points, and import builds its edges by
  them, which the match with main above bears out. The counts are the same, no vertex
  moved by more than 1e-11 m at ε 1e-9 or 1e-8 m at 1e-6, and no edge that I compared
  by more than 1.8 ε (the 62 and the 33 bodies). Volumes moved by up to 2e-3 of
  themselves at 1e-6, each within the two runs' stated bounds.
- **Bumps:** the same as in my third report, file for file: 73 of the 86 sound prints
  import, and none of the 119 past u.

## `spline_trim(..).once` in the place of `taken`

Right, by reading. Both take the shortest run between the passes of the two vertices.
The new one takes it only where the curve runs over itself outside that run, and
elsewhere the stretch between the vertices' own places. That is better for a curve
that only passes a vertex and comes back. A read that fails falls back to the edge's
own interval, as before. Main's own file of trimmed splines imports.

## The rest of the join

- The degree check now stands after the bounds are read, as n11 asked.
- `outer_along_the_axis` answers `ThroughPole` and `UnsupportedChart` where it
  answered `NotOnChart`. None of them counts as decided, so a label stands as before.

## Style

- The length's comment in `outer_along_the_axis` is right and short. It should also
  say that the bound is loose where the arc's is, if the form stays.
- `crossed`'s doc says `None` is "where every crossing asked for is read, and there
  is none". With a graze that is no longer so (n12).

## What I ran, and what I did not

- Release drivers of the head, of main and of the head with M3's trial change, over
  the above. Main was run over all 808.
- Not run: PR 12431's own sets of 892 and 289 files, which I do not have; the cone
  files above stand in for them. No integration suites (the author has them), no unit
  tests, clippy or gates. 11562's own changes are not reviewed.
