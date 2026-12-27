# PR 11789, second round: the fix pass at 753b6c58047

**APPROVE-WITH-FIXES.** 0 MAJOR, 2 MINOR, 5 NOTE. Read: `1e791f633a9`, `7f2e2373064`, `b0a97035acd`,
`829c251b89`. The three causes of the first round are mended at the cause, and I built no wrong body.

## The old findings

| Finding | State | What I ran |
|---|---|---|
| mine 1 / other m3: "cone" for a spheroid | **mended** | messages name the spheroid; the match lists every kind |
| mine 2 / m1: thin caps refused on long spheroids | **mended by its cause** | caps 10.5, 15 and 20 ε off either pole build at ε 1e-9 and 1e-6 on all nine radii, but for what is under "Bodies" |
| mine 3: `JoinDesync` of a slight lean near a pole | **mended by its cause** | 9 heights, 9 leans, 9 radii, 2 places, 4 ops: none at 1e-9 or 1e-6, 1:100 to 100:1 |
| m2: a brick's corner on the wall | **mended by its cause** | 13 ratios, 200 bricks each, 4 ops: no `ClassificationInvariant` at 1e-9 or 1e-6 (NOTE 2 on what is left) |
| m4: a slab flush on a fresh cut and wider | **open, disclosed** | still refused; no open row asks for it (NOTE 3) |
| m5: the rim's choice from 1 to 10 ε | **mended** | the margin at 0.11 of itself is red at 1e-9 |
| my NOTES 1, 4, 5 | **mended** | the depth's doc, the stale sentences, and mutants 18, 19, 22, 23 are all red |
| my NOTES 2, 3 | stand as filed or bounded | not asked again |
| n1 | **mended** | the enum's doc says it, and the lean's lever bounds it |
| n3 | **half**: the lever's mutant is red, the ray's is not (NOTE 4) | |
| n4: `replace_face_offset` opened | disclosed in the body, still with no row | |
| n2, n5 to n9 | not asked again, but n5, the finest ε, which is filed | |

## MINOR

### MINOR 1. A chord through the middle of a spheroid is read as a run along its wall

DEMONSTRATED. `crates/geom-brep/src/curve_face/carrier_distance.rs`, `SpheroidLine::run`, with
`geom::cover::beside_spheroid` (`crates/geom/src/cover/carrier.rs`).

Input: ε 1e-9, radii (1, 1.5), a line along x that passes 1e-11 from the centre, its run from wall
to wall, `Run { root: -1, end: 1 }`. `run_reading` answers `On`: one unit deep, and "on the
spheroid". `cross` over the span (−1.5, 1), whose end stands on the wall, then returns **one meeting
and not two**. It drops the entry at −1, with no refusal. The unit sphere returns two. An edge that goes
out past the far wall also gets its two.

| radii | read `On` out to, from the centre |
|---|---|
| (1, 1.5) | 1e-11 |
| (1.5, 1), (100, 1), (1, 0.001) | 2.5e-11, one direction to 1e-9 at (1, 0.001) |
| (1, 100) | 1e-17 along x, 1e-11 in other directions |

At exactly 0 it is right, because the normal there is no number. Rounding alone reaches it: 1e-17 is
enough, which is any moved body.

The cause: under a quarter of the way out, the point read to is inside and not on the wall, so the
plane there does not stand behind the body. The doc of `beside_spheroid` says so ("deeper it is a
point inside, and only the sign and the distance stand"), and `run` uses the plane at any depth. Its
own doc, "it lies behind each of its tangent planes", is then false. Near the centre the height falls
to about 35 times the offset, within ε, and the rate to nothing, so `holds(at_nearest)` answers
before the distance, which reads `Off`, is looked at.

No body is wrong today. I sent 7 bricks with an edge through the centre at 9 radii and 3 places, and
144 more at four ratios with an edge along a diameter in any direction, 1e-17 to 1e-11 off it, their
edges ending on the wall, starting there or going through. Of the second set every one on a spheroid refuses
typed; the first refuse or build to their closed form: an edge that ends there
is stopped at `CurvedPierceUnsupported`, on a sphere too, and an aslant one at its rim. The aslant unit
opens those doors, and then this is a crossing that nobody hears of.

A mend: hold the plane beside the nearest point only where its foot is on the spheroid, or read
`least` first and let a definite `Off` answer.

### MINOR 2. A run read from its later end is not tested, and the row says that it is

DEMONSTRATED by mutant. `crates/geom-brep/src/curve_face/line_run_rows.rs`,
`a_run_on_a_spheroid_reads_the_dip_between_its_ends_and_no_other`. Its doc: "the ends' planes not read,
or each in one order alone, red at the wide root".

With `at_ends = higher(to_end.max(zero))` alone, the forward order, the row is **green** at ε 1e-6, 1e-9 and 1.37e-12. So
are the spheroid rows of geom-brep, and at 1e-9 topo's unit rows and the ten boolean rows. The
other order alone is red. What the green one breaks is every run whose end is before its root: across a
dip, all 4591 that are `Off` in my population answer `On`, at any depth, and so do the 592 in the gap.
Example: (1, 1.5), latitude 1.25, along the parallel, 1.88 ε deep, read backward.

The row's run across the dip goes forward only (`root` at −reach, `end` at +reach). `cross` reads a
root against the span's start, which is the backward one. The code is right in both. The same run
with its ends exchanged is the row that is missing.

## NOTE

1. **The nearest point's clamp to the run has no row at the usual tolerances.** With `nearest = vertex`
   every row passes at 1e-6 and 1e-9; one is red at 1.37e-12. At `f64` it changed no answer of 23,000
   runs. At `Interval` 27 runs truly on answered `Off`: a wrong answer, not a cautious one.
2. **What is left of a corner on the wall is not one door.** DEMONSTRATED. The body and the closed row say
   that what still refuses is a ring that closes on the face, and most needles at 0.01:1. In my bricks, all
   within the body but for the corner, the refusals are of the side that an edge leaves on:
   `PierceCurvature` and `CurvedSectorSideUnsupported`. Share that builds of 150 at 1e-9: all from
   1:10 to 30:1, 99 % at 1:30, 82 % at 1:100, 79 % at 100:1, 95 % at 10:1000, 13 % at 0.01:1, and
   **21 % at (1, 0.01)**, a disc that the body does not name. At ε 1e-6, 45 % over all ratios. All
   typed.
3. **m4 has no open row.** The closed unit says that the wider flush slab refuses "until the first of
   them lands". The row that it points at, `a-plane-cut-aslant-on-a-spheroid-builds-with-its-ellipse-rim`,
   does not name the pose among what is true when it is done. A line there would keep it.
4. **The ray's image in world coordinates still survives** (`curve_face/line_quadric.rs`,
   `line_spheroid_roots`), at three ε. The body names this half of the fix, and no row holds it. In the other
   review's 14,000 rays it changed no verdict.
5. **`a_plane_square_within_the_tolerance_builds_or_is_aslant` asserts little.** `built > 0`, and any
   `ResultInvalid` or `Escalated` passes. A lean of half an ε that was refused everywhere but at one
   pose would stay green. In my run each lean under 0.95 ε builds, so it can ask for that.

## The five questions

**1. By cause.** Yes, all three. *Winding*: with the old lever put back, `a_thin_cap_comes_off_either_pole`
is red. No sphere's answer moved: 300 bricks and caps on balls of 0.01 to 100 under three ops at 1e-9 and
1e-6, are the same to the bit of volume and area with either lever in one build, and the slab and lean poses
of the unit ball come out in the same table. The body's claim is thus safe on the strong side: I found not even
a thin cap of a sphere that moved. *Lean*: below. *Run*: below, but for MINOR 1.

**2. What the new forms could get wrong.**
- *A line's run*, against the true signed distance by a bisected foot: ten radii from 1:1000 to 1000:1,
  from near a pole to the equator, lines along the parallel, the meridian and between, level or
  sloping, 0.1 to 1e6 ε deep, across the dip and beside it, both ways. 49,000 runs at 1e-9, and fewer at 1e-6 and
  1.37e-12: no `On` that is off, no `Off` that is on, and every dip in the gap undecided at 1e-9.
  At 1e-6, 24 in the gap answer `Off`, which is the safe side. Boxes: the same, exact and widened to a tenth of the run; none
  contradicts the truth. Lines through or along the axis: MINOR 1.
- *The lean*: built at 0, 0.1, 0.5 and 0.95 ε of `|n × axis|·N`, refused at 1.05 to 30 ε, at every
  height, radius and place at 1e-9. None built past the band on a spheroid. So the lever is
  exact to first order at the equator and at the pole, on flat walls and long ones.
- *Bodies*: every body built measures its closed form, on both sides of the cut, under four ops.
  Refused beyond the band at 1e-9: caps of 10.5 and 15 ε at (1, 0.01), and to 20 ε at (100, 1) in one place of three,
  undecided on `EdgeOnPlane` or `SectorSide`, typed. "From twenty tolerances high" does not hold for that last one.

**3. Other kinds.** Sections and line crossings of the other kinds are byte for byte those of
7fbafe10ff at three ε. Whole bodies I did not compare with 7fbafe10ff, since the two merges changed
234 files in between; I compared the one shared change instead, as under 1.

**4. Mutants.** Of both reviews' survivors: 18, 19, 22, 23, the rim at 0.11, the lever: red now. The rim
tightened by a tenth: red at 1.37e-12. The ray's image: survives (NOTE 4). `h + c` as `2h`, the
parallel's radius at the offset and `u_ref` unprojected: equivalent by argument, since each differs at
second order in a lean that is in the band, or where the shape is read round. I did not run these three again.
New ones, on the new code:

| Mutant | |
|---|---|
| the plane at the nearest point not read; the ends' not read; the backward order alone; both orders by `max`; the nearest taken at the middle; a held root read; a rate that rises counted; the height read as zero | red |
| the lean at the section's radius; `a/c` once; `a²/c` everywhere; without the radius | red |
| the winding at the equator's radius | red |
| the forward order alone | **green** (MINOR 2) |
| the nearest point not clamped | green but at the finest ε (NOTE 1) |

**5. Names, docs, claims.** The new prose in `intersect.rs`, `spheroid.rs` and `pcurve_cache.rs` holds.
Wide of the truth: `SpheroidLine::run`'s first sentence (MINOR 1), the row's mutant line (MINOR 2), "one
door" (NOTE 2). `t3` is a name that says nothing. The torus row's reasoning reads right; I did not
measure it either.

## Style

New code only. `*` marks what matters most.

- `*` **One step written twice** (Q1, sure). `geom/src/cover/carrier.rs`: `beside_spheroid` computes the step,
  the floor and the landing of `to_spheroid`, and then calls it for the distance. The two have to stay the
  same for the point and the distance to agree, and only a comment says so. One function that gives
  the foot, read by both, would say it.
- `*` **A caveat in a doc where a type could hold it** (Q7, sure). `beside_spheroid` returns a plane that is
  a bound only from a quarter of the way out. Its one caller misses that (MINOR 1). An `Option` of the
  plane, or a foot that is always on the wall, would not let it.
- **A bare triple** (Q7, likely). The same function returns distance, point and normal by position, and
  `run` turns that into another triple of three lengths and a rate.
- **`t3`** (Q3, sure). `a_spheroid_is_cut_by_a_plane_face.rs`: the share of a ball past a height.
- **`falls`, `higher`, `holds`** (Q3, unsure). Three closures in one function, clear only with the doc above
  open. Each has one meaning, and the doc gives it.

## What I ran, and what I did not

Ran, in one build with my mutants behind an environment variable: the probes of
`curve_face/review_h7b_rows.rs` and `sweep/tests/review_h7.rs`; the first round's oracles on sections
and lines at three ε; the spheroid rows of geom-brep and of topo's unit tests, and the ten boolean rows.
Mutants 0, 23, 25, 27, 30, 34 and 45 ran against all of these at 1e-9; the others against geom-brep's
rows.

At ε 1.37e-12: slabs at six shapes and leans at all but the unit ball. No wrong body. Slabs of 10 to 20 ε
end in `JoinDesync` over one pole, which the body discloses and two rows file. A truly square cut of a
(100, 1) disc moved off the origin is mostly refused, some leans at 0.999999 of its height with
`JoinDesync`. I suspected the new lever, which multiplies the rounding of a normal by up to 1e4 there: it
is not that, since the square cuts come out the same with the old one. It is the rounding of the coordinates.

Cut short: the touch oracle, stopped by its time limit at each ε. Not run: the whole suites, clippy, the
doc gate, the slow set, the `Dual` of a run, and corners at 1.37e-12.
My first corner population let the brick's other corners out of the body and flagged wrong volumes on the
unit ball. The probe was at fault, and the figures here are from the mended one.
