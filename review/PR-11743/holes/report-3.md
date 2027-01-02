# PR 11743, holes in spline walls: the fixes of the second review

Read at `aed3a16917`, the delta from `4ec7b4305e`. Compared with my last run, at
`be0d6d272a`. Line numbers are the head's `crates/step-import/src/build.rs` unless
said otherwise. **u** is the file's stated uncertainty, ε the run's.

**Verdict: APPROVE.** M2 is mended and nothing is lost. What follows are notes, none
of which need hold the merge.

## The four points

### 1. A bump at the middle, and at a loop's vertex

Right. I drew 205 prints on uncut files at u = ε = 1e-9: 17 edges of 10 bodies, 7 of
them whole loops. Each has a bump of 0.6 to 12 u in the direction that the two
surfaces cross most flatly, at the edge's middle, beside it, and at a loop's vertex
(`round-3/mb2.py`, `bumps.txt`).

| print | read | imported before | import now |
|---|---|---|---|
| within u of both surfaces | 86 | 45 | 73 |
| 1.26 u or more off one | 119 | 0 | **0** |

- All that import come back as the true body: same counts, vertices within
  3e-16 m of the uncut file's.
- The 13 sound ones left: 11 on seeds 7 and 28, whose walls are flat (the P1 row on
  the closed form), and 2 on seed 16 #1698 at 0.9 u, as n6 (the certificate's
  slack; likely, by their like).
- Each of the two feet has a mutant of its own. Both are red, by
  `a_curve_off_its_section_at_its_middle_is_their_edge_too`.

**n10 (sure). The two cut files that I laid at M2's door do not come back.** Seed 18
cut to 7 digits, #882 at ε 1e-9 and #256 at 1e-6, now get past the middle and
refuse as n7: the certificate stops short of an end. So that row has five files, not
three. It also has a wrong number: seed 9's #559 is 0.63 u off its worse surface (the
wall; 0.54 is the sphere), and its "not read" is 1.09 u.

### 2. A wall past degree 4 with a second bound

Nothing that the gate measures today is refused.

- **By reading:** the gate reads a face with one loop as a rectangle where it is
  one. Every other face goes to the trimmed lane
  (`crates/topo/src/props/quad_lane.rs`, `nurbs_face`). That lane refuses a wall
  exactly where `trimmed_lane_reads` says no: both ask `constant_weight` and
  `exact_inner` of the second parameter's degree, and the transposed reading is for
  rational walls alone. A bound that touches the seam is still a second loop, so it
  has no other way.
- **By trial:** I raised the degree of the walls of 13 of my bodies exactly, to 4
  or 5 in either parameter, of walls with one bound and with two
  (`round-3/elev.py`). Of the 30 files, those that came back before come back now,
  with the same volume where my driver could read one (it could not for three, on
  either head).
  Flat walls of degree 5 with a hole still import, since they are read as planes
  first.
- **Creases:** import splits a creased wall after this check, and its parts could
  be plain rectangles. They never are: a hole whose side runs along the crease is
  refused by the split itself, before and after, at degree 2 as well
  (`round-3/crease.py`).
- The pockets in the spring's flanks now refuse in under 4 s. Those in the walls on
  a cylinder refuse as before, and the spring and the two drilled bodies come back.

**n11 (sure, by reading and one file). The check comes before the bounds are
read**, so a better answer can be lost. My flank pocket with its loop reversed was
"the file contradicts itself", and is now "not yet supported". A closed wall of
degree 5 with its two rims as bounds would lose "state the wall in parts", which is
advice that works: parts with one bound are measured at any degree. Asking after
`curved_bounds` (`crates/step-import/src/entities.rs`, 1928) would keep both, and it
is still before the build.

### 3. Mutant 30, and the rows

Red: `a_crossing_not_read_is_the_vertexs_refusal`. So is its opposite, the refusal
taken over a root that the file agrees with. The seam row is right. The row on the
certificate wants n10.

### 4. My 808 files

| set | read | import, last run | import now |
|---|---|---|---|
| 62 bodies, ε 1e-9 | 62 | 62 | 62 |
| the same at 1e-6, at 1.37e-12 | 33, 12 | 33, 12 | 33, 12 |
| cut to 7, 8, 9 digits, ε 1e-9 | 186 | 100 | 100 |
| cut, ε 1e-6, 1.37e-12 | 99, 36 | 97, 28 | 97, 28 |
| vertices moved, ε 1e-9, 1e-6 | 248, 132 | 192, 130 | 192, 130 |

Nothing is lost and nothing is gained. I exported each of the 654 bodies that come
back and compared the text with my last run's: **all 654 are the same byte for
byte**. Three files refuse in other words, all at an edge whose middle was past the
band: the two of n10, and seed 39 (below).

## The join with 11562

The merge `b15bd4f24` itself changes four things: cones in `Surface::Cone(_)`'s new
spelling (`cones.rs`, `ssi.rs`), the two lists of names in `topo`'s `lib.rs`, test
filters in `.config/nextest.toml`, and `march_refused`, which loses its arm for an
open end. 11562 retired that case (`BranchOpenEnd`, `SectionExit`), and nothing in the
tree names either any more. I found nothing wrong. 11562's own changes I did not
review.

## A correction to my second report

It counts seed 39 cut to 7 digits, #1104, as an honest miss, 1.05 u off its cone.
That is its distance from the cone **as stated**. Import moves that cone by 0.49 u
to share the drill's axis, and the print is 0.93 u off the cone so held. The edge
now gets through, and the file refuses at a vertex. Seed 36 to 7 digits has no such
move and stays an honest miss. So 11 honest misses, not 12.

## Style

Q1, Q2 and Q7, on the delta.

- S12 is half answered: `running_placed` takes the band it reads a foot at. Its plain
  twin `running_with` still has the old reading for its five other callers, and the
  P1 row's rule will want the wide one in `analytic_pair` too (likely).
- **S16 (likely, Q1).** `trimmed_lane_reads` and the match in `trimmed_rounds`
  (`crates/geom-brep/src/props/quad/trimmed.rs`) say one rule twice. They agree
  today. A composite arm for polynomial walls would change the second, and only the
  unit test's pair of cases would notice the first.
- **S17 (unsure, Q7).** A polynomial wall of degree 5 by 2 with a hole imports, and
  the same wall with its parameters swapped refuses. Rational walls are read
  transposed for this; polynomial ones are not. It would not help a screw, which is
  5 by 5.

## What I ran, and what I did not

- A release driver of the head over everything above, against my last head's.
- step-import's `build`, `geometry` and `entities` unit tests at 1e-9, clean and
  under four mutants (`round-3/mutants.patch`, `RVM=30` to `33`).
- Not run: the integration suites (the author has them), topo's and geom-brep's
  tests, clippy, the gates, and the merge with today's main.
