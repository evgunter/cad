# Review of the fix pass of PR 11774

Read at the frozen head `1b2117702ba1cdfae42e27c66fa9e28ab042e0d3`, against
the two earlier reviews (`g5.md` and `z2.md`, both of `68ea8f08d9`). The
last part reads the delta to `3bca2575dc` (`apart.rs`).

## Verdict

**NOT-MERGEABLE-AS-IS.** 2 MAJOR, 5 MINOR, 9 NOTE.

The enclosures are right. Over 8,000 faces no enclosure of area or flux
misses a 33-digit reading, on the surface, off it within the band, or with
gaps. The work left is small. Each MAJOR has a cause that I confirmed by
switching one expression, after which its whole population reads right.

- **M1**: z2's M1 is mended for a round cap and not for a slice of the same
  cap. All 44 slices that the old head refused are refused still.
- **M2**: g5's M1 is mended in the edge sum. A second kink of the same kind,
  in the sphere's reader, leaves the same rates wrong. It is on main already,
  and it is wrong on a `Surface::Sphere` as well.

## The earlier findings

`g5` and `z2` name the two reports. "Mended" means that I ran it, unless
marked *(read)*.

| Finding | Status | On what |
|---|---|---|
| g5 M1, a dual's area rate at the equator | **not mended by its cause** | M2 below. The author's own row passes, and its mutant goes red |
| g5 M2, a loop's gap | mended | 1000 faces with gaps to 5e-10: no miss, largest offset 0.42 of the half width. Without the joins' sum two rows go red |
| g5 M3, the slack near equal radii | mended | 3400 faces off by 3e-10, and 500 off by 3e-7 at ε = 1e-6: no miss, largest offset 0.97 of the half width, so the bound is close and holds |
| z2 M1, a cap by the pole refused in the band | **not mended by its cause** | M1 below |
| g5 m1, a slender oblate's edge refused | mended | `distance`, with a row that its three mutants fail |
| g5 m2, z2 m7, the bite's areas | mended *(read)* | asserted now |
| g5 m3, z2 m4, constants with no row | mended in part | m2 below |
| g5 m4, the slack is a pad | left, holds *(read)* | the README and `carried.rs` say that it stands in for the strip's reading, and cite the row. A meridian's strip is elliptic, so no closed form can read it |
| g5 m5, z2 m1, two branches on one panel | mended *(read)* | `Side` is chosen once a panel. No row holds it: m2 |
| g5 m6, z2 m3, the loosened row | mended | 4× again |
| z2 m2, a far face's flux | mended | defined to the stored boundary. My faces stand up to 1000 radii off, and none misses |
| z2 m5, g5 n2, the panel counts | mended *(read)* | "some 350", with a row |
| z2 m6, the cap's refusal | mended in part | the `what` names it. The recourse that follows is still "re-mint a missing stored cache" (`props/mod.rs:1163`): n5 |
| g5 n1 | mended | as z2 m2 |
| g5 n3, z2 S15, `KindUnbuilt`'s sentence | mended *(read)* | |
| g5 n4, z2 n1, the stale header | mended *(read)* | |
| g5 n5, z2 n5, work not charged before a refusal | mended *(read)* | charged edge by edge. One edge's panels are still charged after they are spent, which 1024 panels bound |
| g5 n6, z2 S9, a cause dropped | left | `quad_lane.rs:1006` still maps every refusal of `face_tips` to a `Defect`. The new sentence is true, and the cause is lost: n6 |
| g5 n7, wider rectangles | left, holds | at rounding, and said |
| g5 n8, the truncation's share has no row | left, holds | still none fails without it. It is under 1e-16 |
| g5 n9, the fit's lower bound | mended | the row for `distance` fails without it |
| g5 n10, three choices with no row | mended | each of the three mutants fails a row |
| z2 n2, `takes_quadrature`'s doc | mended *(read)* | |
| z2 n3, a large prolate refuses | left, no reason given | 4 of 150 exact sections, all at a = 1000 and κ = 100, still refuse `RimRead::Fit`. Loud, and past what is claimed. No tracker row: n7 |
| z2 n4, a box's width | left, holds | loud, and right to refuse |
| z2 n6, a weight with no register | left | the class is every `W_*`, older than this |
| z2 n7, the README | mended *(read)* | |
| z2 n8, copied literals | left, no reason given | still in both files. Harmless |

## New findings

### MAJOR

**M1. A slice of a cap by the pole is refused in the band, where the
quadrature reads it.** DEMONSTRATED, at both heads.
`crates/geom-brep/src/props/curved/spheroid.rs:229-235` (`Stretch::edge`).

A wedge has two meridians from the pole and an arc of a circle whose plane
leans within the band. Every edge lies on the spheroid to 1e-15.
`review/polar.py` draws 216 of them, with the whole cap and the cap in two
arcs beside each:

| `f64` face sent to the closed form | old head | this head |
|---|---|---|
| whole cap | 72 read, 44 refused | 116 read |
| cap in two arcs | 72 read, 44 refused | 116 read |
| wedge | 72 read, 44 refused | **72 read, 44 refused** |

Of the 44, 33 are `Escalated` and 11 are the hard `SphereLoop { LoopClosed }`.
The certified quadrature reads all 44. An input: a = 1, κ = 3, the plane
`x·m = 0.99` with `m` leaning 1e-9 on the sphere, azimuths 0.3 to 2.5. It is
refused with a margin near 1.4e-9.

Cause, confirmed: the parallel is read in the plane of the *world* circle's
normal (`Round::of(&image, frame.with_origin(self.center), ..)`), under the
comment "The stretch keeps the plane of either". It keeps it only where the
normal is the axis. A leaning normal's image leans κ times as much. So the
circle read stands off the edge's true image, and the sphere's own closure
read finds a gap that is not there. With the image's own normal, `p × q`,
which `Stretch::<Interval>::section` takes already, all 216 wedges read
(`MUT=31`).

This also makes three sentences untrue: the module doc's "so it refuses none
decided here", the row's "nothing is decided twice in two metres", and the PR
body's "none refuses for being in the band". No row has a leaning parallel
that meets a meridian. The same expression costs an `f64` reading digits
where it does answer: a cap at κ = 6.06 that is exact to 9e-17 has its flux
off by 1.5e-10 in the closed form and by 1.6e-12 in the quadrature.

**M2. A dual's rate is still wrong at a parallel on the equator, in area and
in flux.** DEMONSTRATED, at both heads.
`crates/geom-brep/src/props/curved.rs:5292-5298` (`sphere_curvature`).

`segment_curvature(fit / (1 + d.abs()), third)` is multiplied by a sign from
`d.select_le_zero(-segment, segment)`. At `d = 0` the slope of `abs` and the
sign chosen disagree. That is g5 M1's cause word for word, one file over.

`review`'s `k6dual` reads 15,287 rates of rectangles, notches, windows,
wedges and steps against an eighth-order difference quotient. 178 are wrong,
by up to 3.7e-4 of the area, and none is refused. Every wrong one that is
listed is the rate in the height of a parallel at `v = 0` or `1e-300`.
An input: κ = 1.6551, a = 1, latitudes [−0.279, 0, 0.665]. The area's rate is
read as 1.281161 and the flux's as 1.281161, and both are 1.281018. The rate
over a box is up to 0.46 wide there.

Cause, confirmed: with the form written as two smooth ones by
`select_le_zero`, as this PR does in `over_the_axis`, all 15,287 are right
(worst 7.6e-9, the quotient's own error) and the boxed width falls to
3e-10 (`MUT=30`).

It came with `03a9dfd53f5`, which is on main, and a `Surface::Sphere` has it
too: 190 of 12,753 rates. So this PR does not make it. It is a MAJOR here
because this pass says that a dual's rate is right at the equator (the unit's
log, item 3), because it is silent, and because each new face that this PR
measures at a dual inherits it. The author's row passes on its one notch, over
[−0.5, 0.7], and I did not settle why that one is right.

### MINOR

**m1. An edge of small radius that leans about its own centre is refused by
both methods, though no point of it moves 3e-10.** DEMONSTRATED
(`review/lever.py`). `carried.rs` (`Round::of` about the sphere's centre).
A rectangle by the pole, and half of a round piece at the equator, with one
edge leaning. At a radius of 0.1 and 0.03 it is `Escalated`, and at 0.01 and
under it is the hard `LoopClosed`, at every κ tried. In random faces off by
3e-10 it is 15 and 23 of 1500. The old head and `Surface::Sphere` refuse the
same faces, so nothing got worse. But "none refuses for being in the band" is
not true, and nothing files it.

**m2. Bounds that no row holds.** DEMONSTRATED (mutants, all rows green):
`Round::great`'s `stray` dropped; the `x·y` term of `off_the_circle` dropped;
`strip`'s second order (8·steep) dropped; the flux's slack halved; the joins'
`rate·long` dropped; `aside` without its turn; a panel's node choosing its own
`Side`; the series' `left`. The flux at half its bound holds on all of my
faces too (0.40 of the half width at most), so its arm of 2a is loose by about
two. The other new bounds each fail a row.

**m3. Edges that cross by any depth are reported as an escalation.**
DEMONSTRATED, at `3bca2575dc`, `apart.rs:203-226`. All 800 faces driven past
their contact, by 11 ε to 100,000 ε, answer `Escalated` with a margin in the
band, and none `SphereLoop`. While the arcs are halved some plane always comes
into the band, and `banded` keeps the last such. The function's doc says that
the first is for "two within the band of each other" and the second "for two
that are not" apart. A reader is told of a sliver where a hole crosses its
face. The author's row accepts either, so it cannot see it.

**m4. Consecutive edges that cross again are not asked.** DEMONSTRATED, at
`3bca2575dc`, `apart.rs:11-13`, `:236-243` (`review/curls.py`). The doc says
that two that share a vertex "part or not as `sphere_loops` reads their turn".
The turn is read at the vertex, and two circles have a second meeting. One
such crossing is caught by the loop's area (`LoopArea`, ten inputs). Two, at a
convex and a reflex corner, cancel in the turning: a loop of four arcs that
crosses itself twice is measured by the quadrature at every κ from 0.01 to
100. That is the "measure of nothing" that the module is for.

**m5. The dual's rate of a meridian leaving its plane is left out, silently.**
BY-INSPECTION. The author files it
(`work/ovoid/a-dual-leaves-out-a-spheroids-meridian-turning-off-its-axis.md`),
and it is honest. Rectangles had it before. The faces that this PR adds did
refuse at a dual and now answer with that rate missing, and "nothing says so"
is the row's own sentence. `[loud-failure]` asks for a refusal where a rate is
known to be left out. Whether it can wait is the author's to argue; the row
gives a reason for not reading the rate and none for not refusing.

### NOTE

- **n1.** `aslant.rs` and `spheroid.rs` read `joins` twice on a rectangle, for
  its length and in `over_the_poles`. BY-INSPECTION.
- **n2.** A comment, not a defect: the parallels' sum is computed at every
  scalar "since it mints a name at a symbolic one". **This is true.** With the
  sum moved into `meet_readings`' closure, `a_symbolic_scalar_encloses_both_measures`
  and `a_narrow_face_over_a_box_has_a_width_at_sym` go red (`MUT=28`). What
  mints is `joins`' `left_out`, and not the parallels. The place is right
  given `meet_readings`' contract, and an `f64` pays for a sum it drops.
- **n3.** The whole conic is asked to lie on the spheroid, and not the arc. No
  door here builds a body that fails that: a revolve decides the whole
  ellipse (`revolve/axis.rs`) and puts each run on one carrier, its rims pass
  through vertices within ε, and no boolean or import mints a spheroid.
  BY-INSPECTION.
- **n4.** The exact faces' own widths: a step or a notch with a parallel
  within 1e-8 of a pole has an enclosure up to 1e-8 wide. It holds. I think
  that it is the sphere's reader's, and did not check.
- **n5.** `props/mod.rs:1163`: the recourse printed for the panel cap is of a
  missing cache. No sound face reached the cap.
- **n6.** `quad_lane.rs:1006` drops `face_tips`' cause.
- **n7.** z2 n3 has no tracker row.
- **n8.** At `3bca2575dc` the new question is asked of every two edges and is
  charged to no work bound. A zone with 40 windows takes 1.4 s for its three
  readings, where it took 0.14 s, and it grows with the square.
- **n9.** At `3bca2575dc`, 31 of 700 tangent pairs 12 to 200 ε apart are refused
  as `Escalated`, every one on a spheroid 2 km long or more (a·κ from 2000 to
  100,000 m). The clearance's own enclosure is some 1e-8 wide there. More
  pieces do not help: a cap of 65,536 refuses the same 31. Loud, and far
  outside the parts this is for.

## The delta to `3bca2575dc`

**Does it refuse a sound face?** Not among ordinary ones: 3000 faces of my
populations (steps, notches, windows, wedges, lunes, faces through a pole, on
the surface, off it and with gaps) answer the same bits as before, by both
methods. Edges that share a vertex in one loop are left alone, so a seam, a
lune and a pole's wedge pass. Of 506 pairs of
circles that I drew 12 to 50 ε apart at sizes to 100 m it refused 40, and each
of the 40 was right: my own search had overstated the gap, and a finer one
(`review/truegap.py`) puts all of them under 10 ε. Every pair that it read of
the 40 that I checked again is past 10 ε. Only kilometres of length refuse a
sound pair: n9.

**Holes that touch at a vertex are refused**, since the exemption is for one
loop. That agrees with the validator, where any point that two loops share is
`RingMeetsOuter` (`validate.rs:13639`). The function's doc says "every two
edges that share no vertex", which is less than it does.

**Does it miss a crossing?** Of 800 faces that cross (two holes, a hole in its
face, a neck, twins) by 11 ε or more, all measured before, every one is
refused. The one kind missed is m4's. By its construction a crossing cannot be
passed: a plane shows two arcs apart only by a positive clearance on the
sphere, whose sign is exact.

**Are its metres the spheroid's?** Yes. For 895 pairs of circles a drawn number
of ε apart along the spheroid, at κ from 0.01 to 100, those at 1 and 3 ε are
all refused, and those at 11 and 13 all read but one. At 6 and 9 ε, 9 are read
at κ of 0.01 and 0.1, so the distance is overstated by up to about two thirds
there, inside the band's upper part.

**At a dual** it answers as before, rates and all. **Over a box** I ran only
the enclosures of `f64` faces, and no surface with a width.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. The ones that matter most are marked
**(!)**.

1. **(!) A sentence that explains why it is right, and is not.**
   `spheroid.rs:229`, "The stretch keeps the plane of either, and across the
   axis its directions too." It is what lets the two methods take two normals
   for one edge. The class is a comment that states a premise "in the band"
   as if it were exact. *Q2, sure.*
2. **(!) Two carry-backs of one edge.** `spheroid.rs:229-235` and
   `aslant.rs:113` each choose a frame for `Round::of`, by different rules.
   z2 S4 named the pair, and M1 is what it costs. *Q1, sure.*
3. **(!) The odd form's cure stops at the file's edge.** `over_the_axis` was
   rewritten, and `curved.rs:5292` keeps the old idiom. g5's style item 5
   asked for every such pair with `abs()` in `props`. *Q4, sure.*
4. **`_ => Round::great(..)` in `edge`.** `spheroid.rs:230-236` decides
   `meridian` above and then matches the carrier with a guard on its negation,
   so the arm for "a meridian" is "anything else". *Q7, likely.*
5. **Three edge types for one edge.** `IsoEdge`, `Carried` and `Section` all
   hold a circle, a strip and an original. A reader has to learn which of them
   a sum runs over. *Q1, likely.*
6. **`astray` and `stray`.** `carried.rs`, `read_as`: two lengths, of two
   circles from two others, a letter apart and added in one line. *Q7, sure.*
7. **A dozen lines of inequalities over a body of six.** `carried.rs`
   (`slack`). The rate is proved there and a mutant pins it. "At most five
   times … holds eight" is not pinned (m2), and nothing says where five comes
   from. *Q2, sure.*
8. **A row that takes any refusal.** At the new head,
   `a_hole_across_an_edge_aslant_has_no_measure` asserts `got.is_err()`, so it
   passes if the face is refused for another reason, and
   `a_face_whose_edges_meet_has_no_measure` maps both kinds of refusal to
   "met", which hides m3. *Q3, sure.*
9. **Doc lines run past the width that the rest is wrapped to.**
   `spheroid.rs` on `edge` and `apart.rs:17`. *Q7, unsure.*

## What I ran, and what I did not

Ran, all from `review/` and `crates/geom-brep/examples/k6.rs`, `k6dual.rs`:

- 3400 faces on the surface, 3400 off it by 3e-10, 1000 with gaps, 500
  at ε = 1e-6 off by 3e-7, 648 by a pole, 168 of the small-radius kind, against
  `review/oracle.c` (33 digits, feet by Newton, the strip and the joins by
  README's definition), itself checked on 12 caps of the author's table.
- The old head's `props` on the same machine for M1 and m1, and `f64` on a
  `Surface::Sphere` for m1 and M2.
- 30 mutants behind a switch (`review/mutants.py` 1 to 22, `review/mutants.patch` 1 to 30; 31, a one-line edit, and 30 are the two causes
  above), against the 29 spheroid rows of `geom-brep` and the unit rows of
  `spheroid`, in release.
- The new head: 1600 near misses, 900 for its metres, about 1200 tangent
  pairs, 3000 ordinary faces, and the rates.

Did not run: the suite in the `ci` profile, clippy, the gates, `sweep`'s and
`topo`'s rows (read only), a surface with a width, and faces whose edges are
splines.
