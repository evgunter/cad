# Second reading, H, of PR 11650 at 504dc2b71ed

**Verdict: APPROVE-WITH-FIXES.** M1 is closed, and I found no wrong `Proven` and no wrong `Refuted`. What is left is a
convex outline that is still undecided though two pages say that it is parted, and three wrong reasons in the PR's body.

## The findings of the first report

| | now | shown by |
|---|---|---|
| M1 a wrong `Proven` | **closed** | the box over a ball: 18,000 turns, 6,000 at each ε, all `Refuted` |
| M2 proofs lost by a turn | **closed** | the shaft, mushroom, rounded box, arch and nine others: `Proven` in every turn |
| M3 convex steps with arcs | **closed for the shapes named, open for others** (N1) | rounded rectangle, D, stadium, both ways |
| M4 time | **closed** | the table below |
| m1 `PAIRS` | **closed** | 54 of 54 thin overlaps are refuted; 42 were |
| m2 a false reason | **closed** | one to four holes askew all say `Together` |
| m3 "four round holes" | **closed** | the row says one hole at 0.3 ε |
| m4 the pair that `Several` names | **closed** by reading | a sum past ε now says `Together` |
| m5 mutants that lived | not run again | the body says that seven of them die |
| claim 4, setting aside by surface | **closed** by reading | it is by face now |

## What was asked

1. **`Square` is square, at f64 too.** The author's reason ("square whatever the first product rounds to") is not
   enough: the second product is rounded as well, and would be noise if the first were along the axis. It cannot be.
   Rounding keeps order, so a component `w_x > 0` of `way × axis` means that `v_y·a_z > v_z·a_y` truly. If `w` went
   along the axis, all three together would say `v_y/a_y > v_z/a_z > v_x/a_x > v_y/a_y`, or the reverse. Where a
   component of the axis is near zero, that part of the error is shrunk by the same component. In some 700 million
   ways within 0 to 64 roundings of the axis (axes drawn, of small whole numbers, and nearly along a plane) the worst
   part along the axis was 8e-16. A way along it exactly gives a zero, so `None`, or such a direction. At Interval it
   is `None` where the length may be zero. Each use then bears it: strips and rims hold for any square direction, the
   ways out of an arc start from a radius, and the rest only propose a line that is read for itself.
2. **The single products left are harmless.** My list is the same as the author's: `lean.rs` 502 (a plane's normal and
   a line in it) and 897 (a normal and a direction already square to it), `least_draft.rs` 399 (`toward` is off the
   axis already, and the point is only a guess), `release.rs` crossings (never made a unit, and each line is read).
3. **Arcs.** The argument of `arcs_depth` holds on paper, and so does the sum with `past_edges`. 2,399 drawn pairs of
   thin plates, a hole and a post of its outline changed by up to 3 ε: arcs under and over a half turn, reflex, unlike
   ones in a corner, crescents, and pulls up to 49° off, where the shadow is an ellipse. 722 were `Proven`, none wrongly,
   and each was asked turned as well. The rest were undecided.
   **The steepness in `past_edges` cannot decide alone.** To matter, the part that leans back must hold both the fold
   and a point whose normal is along the pull. The steepest line between them is `∫ sin θ` of a curve of radius `r` or
   more, so its shadow is at least `r` long, and the run would be within ε only for a face whose radius is within ε.
4. **Turns.** As the table says, and 9,600 turned asks of parts poled along the pull at each of 1e-9 and 1e-6: no answer changed.
5. **Time**, same machine and binaries built alike, round pins along the pull and 0.64° off:

| faces | 78095d878b7 | 504dc2b71ed |
|---|---|---|
| 390 | 0.55 s, 13.5 s | 0.08 s, 0.67 s |
| 1,542 | 7.0 s, 67 s | 0.94 s, 3.4 s |

6. **The seven mutants:** the steepness (above) and the shared edge are right by reading. Three are wrong (N2) and the
   offset's is not shown (N3). I did not try the torus's normal.

## New findings

- **N1. MINOR, DEMONSTRATED. A convex outline of sides and arcs can still be undecided.** A trapezoid, 1.0 and 0.4 wide
  and 0.4 high, its corners rounded by 0.05, as a boss on both sides of a plate: `Several`, f64 and Interval. So are
  some drawn convex outlines, such as a triangle with one side an arc. Regular polygons with three to eight sides,
  rounded at one corner or all, are `Proven`, and so are a disc with a flat and a wedge.
  Cause, checked by hand on the trapezoid: `arcs_depth` takes `inside` as the least of two maxima over a whole side.
  A long side behind the centre goes far into the wedge from one end at its one end and from the other at its other,
  and no point of it is in the wedge. There it reads 0.04 m for a true 0. The module doc (`release.rs:61`) and the work
  row say that such an outline is parted.
- **N2. MINOR, DEMONSTRATED. Three reasons in the body are wrong**, so three rows are missing. All pass the PR's 25 rows.
  - *A wall's factor in the first pass, "the second pass proves the same parts":* with one for two, a plate with one
    round hole askew by 0.3 ε is `Proven`, and undecided as it stands. So are two holes at 0.15 ε. The factor is the bound.
  - *The two arms that say `Together`, "the other says it too":* without the first, 7 of 29 drawn answers changed from
    `Together` to `Several`. Without the second, holes askew say `Unsettled` again in 4 of 13 answers, which was m2.
- **N3. NOTE, read. The offset between two middles:** "that strip reads as wider" holds only where the middles are well
  inside both ranges. No answer changed in some 5,000 asks without it, and I found no part where it reads narrower.
- **N4. NOTE.** At f64 a line's meeting with a torus was up to 0.14 ε off under a wide band. `Undercut::to` says so now.
- **N5. NOTE.** CI at this head ran no tests either: 19 jobs skipped, 3 green.

## What ran, and what did not

Release build, on this head: the PR's 25 rows at 1e-9, 1e-6 and 1.37e-12, all green; the probes of the first report;
drawn solids (f64 250 parts, Interval 60), joined solids (25), poled parts (f64 at two ε, Interval 60), nested and wide
bands (80 and 60 parts); arcs at three ε and 120 pairs at Interval; mutants 201 to 208. At Interval some turned
refutations become undecided, never the other answer. Five "wrong ends" that my oracle printed are all N4's.
Did not run: topo's unit tests, clippy, the gates, the full suite, the older mutants.
Probes: `crates/sweep/tests/review_outline_probes.rs`, `review-mutants/second-201-208.patch`, and
`review-mutants/square_way_near_the_axis.py`. The target directory is deleted.
