# PR 11743, holes in spline walls: the fixed head

Read at `be0d6d272a`; `4ec7b4305e` differs from it by the text of two tracker
rows. Main is `13a85d357f`, the main merged into the
head. Line numbers are the head's `crates/step-import/src/build.rs` unless said
otherwise. **u** is the file's stated uncertainty, ε the run's.

**Verdict: APPROVE-WITH-FIXES.** One finding holds the merge back, M2. It is what
is left of round 1's M1, and the fix looks small. The rest of round 1 is mended.

> **Corrected in `report-3.md`:** seed 39 cut to 7 digits is no honest miss (11, not
> 12), since import moves its cone. And M2 is not all that refuses the two cut files of
> seed 18: past it, they refuse as n7.

## A correction to my first report

It says that the bumped mouths of seeds 1 and 3 refuse because each is a whole
loop. **Seed 3 has no whole loop.** Its edge #2011 is an open arc, on a flat
spline wall, and it refuses for the closed form (the P1 row). So "on open arcs
the unit does what it says" was wrong too.

## Findings

### M2 (MAJOR, sure): a sound print still refuses where its *middle* is the part that stands off

`round_against_wall` calls `running_with` (1364) before `on_wall_section`.
`running_with` (2713) reads the foot of the printed middle at the file's own band
(2721), and a middle proved more than u off the built section is refused there as
the file's miss. `beside_a_wall`, which exists for exactly this print, is never
asked. A print within u of both surfaces can stand further than u from their
section, by more the flatter they cross.

The same bump, 0.6 u off both surfaces, on uncut files at u = ε = 1e-9
(`round-2/midbump.py`, `midbump.txt`):

| edge | sine | bump at the middle | bump at 0.2 or 0.8 of the edge |
|---|---|---|---|
| seed 18 #882 | 0.44 | refuses, "at least 2.004e-9 m" | imports, both |
| seed 16 #2201 | 0.89 | refuses, "at least 1.005e-9 m" | imports, both |
| seed 18 #1767 | 0.91 | refuses, "at least 1.116e-9 m" | not read: my time ran out |
| seed 1 #1025, a loop | 0.98 | imports | not read |

It also explains two of the cut files. In both, the print is at most 0.93 u off
either surface, and its middle is off the section by what the refusal says:

- seed 18 to 7 digits at ε 1e-9, #882: middle 1.27 u off, refusal 1.265 u;
- the same at ε 1e-6, #256: middle 1.67 u off, refusal 1.660 u.

A driver that prints each call shows that neither edge reaches `beside_a_wall`,
while the other edge on the same two surfaces does and passes. `running_with` is
main's own and unchanged; it is this PR's promise that it breaks. It fails loud,
no body is wrong, and none of the 62 uncut bodies hits it.

What I would look at: the middle's foot needs only to say which way the curve
runs, so it can be read as widely as `span_on` and `rooted` read theirs, leaving
the miss to `on_wall_section`.

### Notes

- **n5 (sure). A step back in a loop's print still imports**, contrary to the PR
  body ("stepped back … refuses" on seed 1). Seed 1's mouth stepped back by 0.5,
  1.5, 3 and 10 u, away from the middle, comes back OK. So does a print that runs
  past the vertex, or stops short of it, by as much. A loop run twice refuses on
  seed 1, but imports on seed 7. Every body I got back is the true one. It is
  `cover_each_other`'s rule, the same text as main's, and near the filed row on a
  rim run there and back. The sentence in the body should say where the step was.
- **n6 (sure). A print near u can be refused by the certificate's slack.** Seed 16
  to 9 digits, #1698, is 0.885 u off its worse surface; the certificate's bound is
  1.009 u, so it is taken for a miss (`refused_off_the_walls`, 1289).
- **n7 (sure). Three sound cut files refuse because the certificate stops short of
  an end of the carrier**: seed 23 to 9 digits, seed 39 to 8, and one rounded file
  of seed 9. The refusal says so in its own words, which it did not in round 1. I
  found no row for it.
- **n8 (sure, main's own). A drill's seam vertex still follows the file's order.**
  Seed 18 cut to 8 digits, in 12 orders: 6 refuse (`VertexBuilt`, 1.035 u) and 6
  import. The seam has two free ends and the first one met is footed. The old head
  refuses all seven orders I gave it. On main, too, that vertex moves by 0.067 u
  with the order, in seed 7 cut to 7 digits.
- **n9 (sure). The closed-form row is wider than flat walls.** Seed 24 to 9
  digits, #55, lies between a *stated* plane and a cylinder. Its print is 0.50 u
  off the cylinder and on the plane, and refuses at 1.34 u. The row's title covers
  it; its text speaks only of the spline wall read as a plane.

## The five things asked

### 1. My bodies, and the cut files

Nothing is lost against my last run or against main, no count of faces, edges or
vertices differs, and every volume is right (cut files: worst relative difference
3.4e-7). My last run did not cut to all of these lengths, so "gained" is given
only where I had the same files.

| set | read | import | main |
|---|---|---|---|
| 62 bodies, ε 1e-9 | 62 | 62 | 25 |
| the same at 1e-6 | 33 | 33 | 11 |
| the same at 1.37e-12 | 12 | 12 | 4 |
| cut to 7, 8, 9 digits, ε 1e-9 | 186 | 25, 31, 44 of 62 each | 51 in all |
| cut, ε 1e-6 | 99 | 97 | 32 |
| cut, ε 1.37e-12 | 36 | 28 | 12 |
| vertices moved, ε 1e-9 | 248 | 192 (was 178) | 95 |
| vertices moved, ε 1e-6 | 132 | 130 (was 125) | 43 |

The author's 13, 17 and 24 are of 30 bodies of their choosing, so I cannot
reproduce those numbers; mine show the same rise with the digits. Seed 24 is
mended: 26 of 26 orders import, at both ε.

**The sorting of the eight is right as the PR body now has it**, and not quite as
the dispatch has it: 61-n7 belongs with the honest misses.

| file | off its worse surface | cause |
|---|---|---|
| 54-n9 | | the loop; imports now |
| 1-n7 | | the loop; now refuses at rest, over curvature |
| 36-n7, 57-n7, 61-n7 | 1.107, 1.215, 1.092 u | the file misses; the refusal is right |
| 66-n7, n8, n9 | 0.968, 0.929, 0.942 u | flat wall, closed form; sound |

57's and 61's walls are flat as well, but their files miss anyway. 57-n8 is a
flat wall and sound (0.953 u). Over all my cut and moved files, 28 edges refuse
for their distance or as "not read as the edge": 9 sound ones on flat walls, 12
honest misses, and 7 sound ones that are M2 (2), n6 (1), n7 (3) and n9 (1). All 28
are in `round-2/coarse-refusals.txt`.

### 2. `span_on` on a whole loop

Seeds 1 (one loop), 7 and 38 (two), and 28. Prints that leave a surface by more
than u refuse, waved or bumped, on one loop or on both. So do a print that turns
back half way, one that goes there, back and there again, and one reversed.
Skipping a stretch refuses once the chord is more than u off a surface; seed 1's
"1.5 u" skip imports, and rightly, being 0.70 u off. What still imports is n5.
Seed 5's loops are on a flat wall and refuse even when sound, so they show nothing.

### 3. The mutants

| mutant | now |
|---|---|
| 7, 8 | red: `a_crossing_is_chosen_by_its_carrier_and_by_the_file` |
| 11 | red: `a_section_the_file_does_not_tell_apart_refuses` |
| 22 | red: that one and `a_whole_loop_near_both_walls_is_their_edge` |
| 18, 24 | red: `a_crossing_not_read_is_the_vertexs_refusal` |
| 23 | red: `a_curve_past_the_files_band_from_its_section_is_a_miss_beside_both_walls` |
| 16 | red in topo: `a_stretch_unread_beside_a_crossing_refuses` (18 too) |
| 19 | red in topo: `a_crossing_of_a_whole_turn_is_read_once` |

All nine survivors are caught. Five new ones, on the new code:

- `span_on`'s whole loop off (26), `rooted` takes the first root (28), and
  distance from the carriers not asked (29): red.
- The whole-spline fallback of `printed_normal` off (27): green in what I ran at
  1e-9, red at 1e-6
  (`a_wall_cut_on_a_slant_comes_in_however_it_is_stated`).
- **A crossing's refusal not returned where the root is not agreed (30):
  survives** in step-import's unit tests at 1e-9 and 1e-6, and in the drilled,
  banded, marched and folded integration tests at 1e-9.

### 4. `normal_over`

Holds. On a cylinder cut on a slant, I printed the short piece of the rim (0.5 to
20 thousandths long) on a closed spline that is the ellipse near the edge and
something else beyond: leaned, a helix, bulged, or an ellipse in another plane.
Where it imports, the short edge's plane may differ from the long one's by up to
1.5 radians, but **the print is never more than 0.77 u off the built edge**. It is
the plane of the whole spline that the file states, and main reads the same. All
prints more than u off refuse. Nothing main reads of these is lost, and eight
that main refuses now import.

### 5. The merge with the screw sweeps

The refusal is kept, in the same place with a reworded end
(`crates/step-import/src/entities.rs:1925`). The kernel cannot cut a pocket in a
wall that winds more than once, so I forged one by text in each wall of a two-turn
spring (`round-2/pocket.py`):

- in the two walls that lie on a cylinder: head and main give the same refusal;
- in the two flanks: main refuses at recognition, and the head reads the bounds
  and then refuses at the gate, since the volume cannot be measured. It takes
  158 s to say so. The same pocket with its loop reversed is refused as a
  contradiction.

A spring of two turns, a drilled one of 0.6 and a drilled rod of one come back on
both. Nothing that main reads of my 808 files is lost.

## Style

Questions exercised: Q1, Q2, Q7, on the delta alone. S1, S2, S5 and S7 of round 1
are answered; `root_along` now asks `solves_root` itself, which is the right end.

- **S12 (sure, Q1). How near a printed point must be to have a foot is answered in
  four places**: the file's band in `running_with` (2721) and `footed`,
  `widely(own)` in `beside_a_wall`, `widely(file)` in `rooted`. M2 is the one that
  was not widened. The class: each caller that asks a foot only to *place* a point
  and is given a refusal for its distance.
- **S13 (likely, Q1). "Agreed, then proved, then nearest, then by place" is written
  twice**, in `rooted` over a tuple with its comparisons turned round, and in
  `crossed`'s `min_by`. The tuple `((bool, bool, f64), Point3)` wants a name.
- **S14 (likely, Q2). `refused_off_the_walls` (1289) names the limbs that are *not*
  a distance.** A limb added later counts as a miss by default, and the edge is
  then blamed on the file.
- **S15 (unsure, Q4). `rooted`'s doc says "in edge then face order"** for the first
  root it takes, while the PR says that the order does not decide. Both hold, to
  within ε (seed 24's vertices move by up to 7e-12 m). One of them could say so.

## What I ran, and what I did not

- Release drivers of the head and of main over all the sets above; the readings
  were judged by code of mine that shares nothing with the kernel.
- The mutants as step-import's `build` and `geometry` unit tests at 1e-9, topo's
  `offset` and `carrier_crossing` tests, and for 27 and 30 the integration tests
  named above.
- step-import's whole integration suite at 1e-9, with the mutants switched off and
  the five screw sweeps in it: 597 pass, none fails, one is ignored. One of the
  597 is a test of mine that only writes files.
- Not run: the integration suite at the other two ε, the unit suites at 1.37e-12, clippy, the gates, the false loops at
  ε 1e-6, the merge with today's main. My last run's head was not swept over the
  cut files again, so against it I compared only the sets it had read.

Beside this page, in `round-2/`: the tools, the refusals, the shuffles, and the
mutants with their switch (`RVM=n`).
