# Review of PR 11774, frozen head `68ea8f08d981ae4a1096374ec980068fd9fd9e9f`

## Verdict

**NOT-MERGEABLE-AS-IS.** Three MAJORs, all demonstrated. Two are enclosures
that miss the truth silently, and one is a silently wrong derivative.

The core is sound. The formula, the quadrature, the volume, and every
enclosure of a face whose edges lie on the spheroid held against my own
oracle, on 570 faces, with no miss. What fails is the scalars' and the
band's edge: the derivative at the equator, a loop's gap at a vertex, and
the bound for an edge off its surface by part of ε. The three are local to
`off_the_chord`, `over_the_poles` with the lane's edge sum, and
`Stretch::slack`.

Counts: **3 MAJOR, 6 MINOR, 10 NOTE**, and 16 style findings.

Paths: `spheroid.rs` is `crates/geom-brep/src/props/curved/spheroid.rs`,
`aslant.rs` is `crates/geom-brep/src/props/curved/spheroid/aslant.rs`,
`spheroid_rim.rs` is `crates/geom-brep/src/props/quad/spheroid_rim.rs`.
`κ = c/a` throughout, and ε is 1e-9. The probes named `P…` are in
`crates/geom-brep/tests/review/probes.rs` on this branch.

## MAJOR

### M1. A dual's area derivative is wrong where a parallel is at the equator. DEMONSTRATED (P1)

`spheroid.rs:556-561` (`off_the_chord`). The odd function is written as
`up·(…|s|…)`, with `up` by `select_le_zero`, which takes `s = 0` as `−1`,
and `|s|` by `abs()`, whose dual slope at 0 is `+1`. So at `s = 0` exactly
the value is right and the derivative of `W(s) − M·s` has the wrong sign.
The function is smooth there: it is no kink of the measure.

Input: `Dual64`, `a = 1`, the zone of sines `[−0.5, 0.6]` with a notch
over azimuths `(0.5, 1.0)` down to the sine `h`, seeded in `h`, at `h = 0`.

| κ | d area/dh read | true | at h = ±1e-9 |
|---|---|---|---|
| 0.1 | 0.4650 | 0.05 | right |
| 1.5 | 0.5963 | 0.75 | right |
| 3 | 0.9584 | 1.5 | right |
| 10 | 2.8902 | 5 | right |

The flux's derivative is right, and at `κ = 1` the area's is, the term being
nothing. No error is raised. The equator is the likeliest height for a
parallel in a hand-made part. The PR body says a dual "reads faces of
parallels and meridians, with derivatives", and no row reads a derivative of
one of the new faces.

### M2. A loop's gap at a vertex, admitted up to ε, is left out of the area. DEMONSTRATED (P3)

`spheroid.rs:383-410` (`over_the_poles`) and `aslant.rs:368-379` (the lane's
sum). `closed` admits a loop whose consecutive ends stand up to ε apart. The
sphere's reader bridges each gap (`SphereLoop::gaps`,
`crates/geom-brep/src/props/curved.rs:5300`, `:5476`), and README
`[geom-brep.face-anchored.closed]` says that a straight segment joins each
end to its vertex. The sum of `∫ω` runs over the edges alone, so the gap's
share of it is neither read nor bounded.

Input: `a = 1`, a loop with one junction open by 5e-10. How far the area's
enclosure misses the closed loop's area:

| κ | L-shaped face, closed form | L-shaped face, quadrature | rectangle, quadrature | width of the enclosure |
|---|---|---|---|---|
| 0.01 | 5.2e-11 | 5.2e-11 | 4.0e-11 | about 1e-13 |
| 0.1 | 4.9e-11 | 4.9e-11 | 3.7e-11 | about 1e-13 |
| 1.5 | 2.1e-11 | 2.1e-11 | 1.5e-11 | about 1e-13 |
| 10 | 2.9e-10 | 2.9e-10 | 2.0e-10 | about 2e-12 |
| 100 | 2.9e-9 | 2.9e-9 | 2.0e-9 | about 2e-10 |

Hundreds of widths at `κ = 0.1`, and nothing at `κ = 1`. On the rectangle the
closed form takes its own form and holds, while the quadrature misses, so
the two methods' enclosures of one face are disjoint. That also breaks "a
choice of method, never of meaning".

### M3. `Stretch::slack` is no bound near equal radii. DEMONSTRATED (P10, and `review/off.py`)

`aslant.rs:181-206` (`slack`), with the strips from `aslant.rs:171` and
`:256`. The derivation says "the sphere face's area moves by the strip
between, at `M`". The sphere's area is not read so: for a region past
`FAN_REGION_SR` it is Gauss–Bonnet's, which reads a circle's plane as
`d/R` over the stored radius. For a parallel moved by `δ` along the axis
that is off by about `2πdδ` more than the strip accounts for, and it
passes the stated `stray·length` where the circle is high on the sphere.
The term `4·|κ − 1|` hides it once `κ` is far from 1.

Input: `a = 1`, a cap whose rim is at the sine `d`, moved 3e-10 along the
axis (inside ε). How far the truth stands from the middle of the area's
enclosure, in half widths, so that more than 1 is a miss. The first figure is
the closed form's and the second the quadrature's:

| κ | d = 0.80 | 0.85 | 0.88 | 0.90 | 0.93 |
|---|---|---|---|---|---|
| 0.8 | 0.63, 0.59 | 0.80, 0.73 | 0.94, 0.85 | **1.07**, 0.96 | **1.34**, **1.19** |
| 0.9 | 0.82, 0.86 | **1.04**, **1.05** | **1.22**, **1.21** | **1.38**, **1.35** | **1.73**, **1.66** |
| 1 | **1.17**, **1.33** | **1.47**, **1.61** | **1.73**, **1.85** | **1.95**, **2.06** | **2.43**, **2.53** |
| 1.1 | 0.79, 0.98 | 0.99, **1.18** | **1.16**, **1.35** | **1.31**, **1.50** | **1.63**, **1.82** |
| 1.25 | 0.54, 0.75 | 0.68, 0.89 | 0.79, **1.01** | 0.89, **1.12** | **1.10**, **1.36** |
| 1.5 | 0.36, 0.58 | 0.45, 0.69 | 0.52, 0.78 | 0.59, 0.86 | 0.72, **1.03** |

At `κ = 1` the quadrature misses from `d = 0.72`. I found no miss at
`κ = 0.5` or at 3 and above. At `d = 0.95` and up the region is under a
steradian, the fan reads it and the bound holds.

The sphere's two readings are filed
(`work/nearpoint/a-sphere-face-whose-boundary-stands-off-its-sphere-has-two-readings.md`),
and README `[geom-brep.face-anchored.strip]` lists the sphere, "and so a
spheroid", as *Not yet*. But this PR states a bound over that reading, and
neither the derivation nor the body names it. The PR's row
(`a_spheroid_face_with_an_edge_aslant.rs:466`) tries only `d = 0.3`, and only
growth about the section's own centre, so it cannot see this.

## MINOR

**m1. A sound edge refuses on a slender oblate spheroid.** DEMONSTRATED (P8).
`aslant.rs:266-298` (`on_the_spheroid`). The upper bound divides the
greatest `|x|² − 1` by the least rate over all of the edge's heights, so it
overstates the distance by up to `a/c`. An aslant section moved bodily along
the axis refuses, as undecided, from 5e-11 at `κ = 0.01` (a twentieth of ε)
and from 5e-10 at `κ = 0.1`. A parallel is taken to 9e-10. The same
looseness refuses exact sections near a pole at `κ ≥ 1e4` (P6), which is past
the 100:1 that the spec asks for. `docs/predicate-dimension-audit.md:502`
calls the margin "to first order the distance", which its upper side is not.

**m2. A test's doc promises an area check that it does not make.**
BY-INSPECTION. `crates/sweep/tests/a_cut_spheroids_body_is_measured.rs:129-161`.
`a_bite_and_what_it_takes_are_the_whole_spheroid` says that the skins add "to
the whole spheroid's", and names the mutant "an edge's part of the area read
without its direction". The body discards every area (`..`, `_`) and asserts
volumes only, so that mutant cannot turn it red. The PR body does say
volumes only. No body's row then checks the area of a face with several
aslant edges.

**m3. The constants of the slack are not pinned.** DEMONSTRATED (mutants
below). With the `4·|κ − 1|` term deleted every row passes, and so with the
part of `stray` that is the distance from the circle deleted
(`aslant.rs:256`). The body says that 20 mutants each fail a row. The row's
own check, "at least one strip wide", is met by `max(1, κ)` alone.

**m4. The slack is a pad where the README's rule asks for a reading.**
BY-INSPECTION. `aslant.rs:12-19`, `:181-206`, against
`crates/geom-brep/README.md:1247-1273`. The rule: a boundary off its surface
is read by its strip, and an enclosure bounds the `h²` remainder "as a
truncation and not as a pad". This states a first-order pad, `h` times the
length. The kind is listed there as *Not yet*, so the reading may wait, but
the PR neither cites the rule nor says that the pad is a stand-in for it,
and leaves the *Not yet* as it was.

**m5. The remainder is not proved on a panel whose middle and whole are read
by different branches.** BY-INSPECTION, and its size measured.
`spheroid_rim.rs:146-170`, `:195-199`. The node takes the branch that divides
by `1 − s²` where its own `s ≤ 0.875`, while the panel around it takes
`beside_pole` where its reach passes 0.875. The 16th coefficient over the
panel is then that of the *truncated* series, and not of `G`. `left` bounds
the values' difference, and not their 16th derivatives'. I put what is
unstated at no more than 1e-16 (`h = 0.2`, `κ = 100`) and about 1e-27 at the
panels that settle, so no digit is at risk. The body's "certified" is not
earned there.

**m6. The loosened row did not need loosening.** DEMONSTRATED.
`crates/geom-brep/tests/a_spheroid_face_measures_its_closed_form.rs:602` went
from `4.0 * width(want)` to `6.0`. With `4.0` put back it passes at the frozen
head. The largest factor that any of its faces needs is 3.33. The reason that
the test's doc and the body give (the spheroid states its edges' distance and
the sphere does not) is true, but it does not carry the enclosure past the old
limit. So the row was weakened for nothing.

## NOTE

- **n1. The flux of a far face does not hold the true section's flux.**
  DEMONSTRATED (P4). A section grown by 3e-10, 30 m off, `κ = 0.1`: the flux
  misses by 5e-8 with a width of 6.5e-10, the position's term having no share
  of the slack. Under the README's definition the vector area is the stored
  boundary's, so this is not an error, and a closed body's positions cancel.
  The body's "both methods' enclosures hold the true section's" is true only
  at the origin, the one place that its row tries.
- **n2. More panels than stated.** DEMONSTRATED (P6). A whole circle at tilt
  1.5, `d = 0.05`, `κ = 100` reads 251 panels, and 255 at `κ = 1000`. The body
  says "at most 219" to 100:1, `aslant.rs:35` "some 220", and the unit "27 to
  219". The cap of 1024 is far off either way, and time stayed under 0.11 s a
  face.
- **n3. The refusal's sentence is out of date with the change.**
  `crates/geom-brep/src/props/mod.rs:1038-1043`: "A face whose edges all run
  round the axis or through the poles is." An aslant section is measured now
  too, and a reader who meets this for a chord is told otherwise.
- **n4. Stale header.** `crates/geom-brep/src/props/mod.rs:10-11` still says
  "a spheroid face over an iso rectangle of its chart".
- **n5. Work before a refusal is not charged.** BY-INSPECTION.
  `aslant.rs:368-387`: `charge_entry` comes after every edge is read, so a
  face that refuses at its last edge has spent up to 1024 panels an edge
  uncounted.
- **n6. An error is swallowed.** BY-INSPECTION.
  `crates/topo/src/props/quad_lane.rs:1007-1013`: `face_tips(…).ok()` turns any
  refusal of the tips into a `Defect` that says the loops name no face of
  their body, which is not what failed.
- **n7. Interval rectangles are wider.** DEMONSTRATED. Median 1.2 to 3.8 times
  the base by radii, and at most 258 times (a cap of 0.07 rad at `κ = 10`,
  from 4e-16 to 1.1e-13). That is still at rounding, and the body says that an
  enclosure widens.
- **n8. `left_out` in `spheroid_rim.rs` has no row.** DEMONSTRATED. With the
  truncation's share dropped every row passes. It is under 1e-16, so a row
  might not be able to see it.
- **n9. The fit's lower bound has no row.** DEMONSTRATED. With `seen`
  (`aslant.rs:285-293`) replaced by the upper bound every row passes. The lower
  bound is what keeps an edge that is only perhaps off its surface from being
  called definitely off.
- **n10. Three choices in `OnSphere::measure` have no row.** DEMONSTRATED. All
  rows pass with (a) a rectangle always read by `over_the_poles`, though the
  body gives the narrow band's digits as the reason to keep its own form;
  (b) latitudes in the band refusing, and not falling to the sum
  (`spheroid.rs:498`); (c) the mean sine of a face that is no rectangle taken
  as zero (`spheroid.rs:511`). In (c) the `sense.signed` is also without
  effect, since the mean is only ever squared.

## The claims

| # | Claim | Result | What I ran |
|---|---|---|---|
| 1 | The formula | **Held** | Derived by hand; and `review/oracle.py`, which integrates over the sine and reads no edge |
| 2 | Every enclosure holds the truth | **Held on the surface, broken off it** (M2, M3) | 570 random faces: caps, polygons, holes, all but a small cap, small caps to 1e-5, through and beside a pole; `κ` 0.01 to 100; near and 20 to 100 m off; both senses. No miss and no wrong refusal. 34 digits |
| 3 | The remainder is proved, nothing pads or estimates | **Held but for m5** | By hand: order 16 is even, so the mean value theorem holds; the tail's bound; the end boxes' bound |
| 4 | The slack is a bound | **Broken** (M3, and M2 for a gap) | P8, P10, `off.py`. The rate of the form, `4·\|κ − 1\|`, is right by hand; what fails is the sphere's share. At 100:1, at a pole and on short edges no miss: none on 158 faces under the radial reading; under the README's feet 4 of 116 miss, three of them at `κ = 1`. "An `f64` closed form states no bound" is true, and is what the sphere's does |
| 5 | A method, not a meaning | **Broken by M2, held otherwise** | Faces read by both methods, in, under and past the band; a chord and an edge a micron off refuse typed |
| 6 | Volume: aslant edges, holes, a far origin | **Held** | The same random faces, flux about the origin |
| 7 | Boxed inputs | **Held** | P7: boxed radii at 1e-12, and 1e-10 for `κ ≤ 0.1`, hold every member; wider boxes refuse as undecided |
| 8 | Refusal and cost | **Held**, with n2, n5, m1 | P6 to `κ = 1e±6`: at most 455 panels an edge and never the cap. What refuses there is the fit, typed. The user would read "a spheroid's edge whose area integral the panels do not settle", which I could not reach |
| 9 | The loosened 6× | **Broken: not needed** (m6) | `4.0` put back passes; the most needed is 3.33. The enclosures did widen, 1.3 times the base's in the median at equal radii |
| 10 | No other measure moved | **Held** | 512 rectangles, base against head: every `f64` area and flux bit for bit; no two enclosures disjoint; n7. The other kinds by the diff alone: their code is untouched |
| 11 | The tests can go red | **Held in the main**, with m2, m3, m6, n8 to n10 | Mutants below. The PR's oracle script agrees with mine on all 36 cap areas, to every printed digit |

### Mutants

Run against `a_spheroid_face_with_an_edge_aslant` and
`a_spheroid_face_measures_its_closed_form`, not against the unit tests in
`src` nor `sweep`.

Twenty mutants, 12 killed and 8 survived, one of those equivalent.

| Mutant | Result |
|---|---|
| slack: `max(1, κ)` dropped from the area | killed |
| slack: the flux's arm `2a` to `a/2` | killed |
| closed form's strip: the circle's part dropped | killed |
| closed form's strip: the sphere's part dropped | killed |
| the remainder dropped | killed |
| the remainder's jet taken at the node | killed |
| `TERMS` 13 to 6 | killed |
| the far branch used up to the poles | killed |
| `PANELS` 1024 to 128 | killed |
| the fit's least rate taken as 1 | killed |
| an edge in the band sent to the closed form | killed |
| `1 + s` in `off_the_chord` taken as 2 | killed |
| slack: `4·\|κ − 1\|` dropped from the area | **survived** (m3) |
| section's stray: the circle's part dropped | **survived** (m3) |
| the truncation's share `left` dropped | **survived** (n8) |
| the fit's lower bound made its upper | **survived** (n9) |
| a rectangle never taken as one | **survived** (n10) |
| latitudes in the band refuse | **survived** (n10) |
| the mean sine off a rectangle zero | **survived** (n10) |
| that mean without the face's bit | survived, and equivalent: it is squared |

One more edit was a check and no mutant: `off_the_chord` with its magnitude
taken as `s·up`. Every row passes with it and without it, so no row sees M1.

## Spec deviations

Against `work/ovoid/a-spheroid-face-measures-with-any-loops.md`.

Reported by the PR:
- "Whole bodies … at rest": they are measured at the measure's own door, and
  unvalidated. The final check waits.
- A dual refuses an edge aslant. Filed.
- The loop-side reader still refuses an edge aslant. Filed.

Not reported:
- "At equal radii both are the sphere's": the values are; the enclosures are
  wider, and with an edge off by part of ε they miss (M3).
- "The remainder is enclosed, or the face refuses typed": m5.
- The panel counts in the unit's own text (n2).

## Rubric

- **Idiom and structure: 4.** The form is chosen well, one rule reads every
  edge, and the sphere's reader is reused; marks off for the second copy of
  the mean's form and of the halving loop.
- **Test quality: 3.** Real references with no allowance, at 100:1; but no
  derivative row, no gap row, slack tried at one height, and a row that
  promises an area it does not read.
- **Honesty of docs and comments: 3.** The derivations are stated so that they
  can be checked, and most are right; but "at most" of the slack is false, the
  filed two-readings row is not named, and m2's doc is not true.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. Those that matter most are marked
**(!)**.

1. **(!) Two spellings of the mean to the pole.** `spheroid_rim.rs:100-131`
   (`beside_pole`) against `spheroid.rs` (`mean_stretch`). Both write the same
   closed form with the same `x·B(x)` term, one in jets with 13 terms and one
   in scalars with halvings. The doc says that it is "`mean_stretch`'s form at
   the pole", which is a copy that names itself. A change to one would not
   reach the other. *Q1, Q2, sure.*
2. **(!) A third halving loop.** `spheroid_rim.rs:173-209` (`integral`) and
   `quad/series.rs` (`integral`) are one loop: a stack of open panels, a count,
   `on_a_piece`, a remainder against a settle, two halves. The module says "the
   rule is `super::series`'s" and then writes it again, with a cap passed as an
   argument here and a constant there. The class is every user of
   `taylor::on_a_piece`. *Q1, sure.*
3. **(!) The closed form's slack lives in the quadrature's file.**
   `aslant.rs:141-207`: `Image`, `strip` and `slack` are generic over the
   scalar and are what `spheroid.rs` uses for parallels. The file is named and
   introduced as the certified lane's. A reader of the closed form has to look
   for its bound under "aslant". *Q7, Q8, sure.*
4. **(!) Two tests of one incidence.** `on_the_spheroid` (`aslant.rs:266`) and
   `Stretch::stand_off` (`spheroid.rs`) both turn `|x|² − 1` into a distance
   by the rate along the normal, with different bounds, and answer to the same
   predicate `props_rim_fit`. m1 shows them disagreeing: at `κ = 0.01` a shift
   that one takes the other refuses. *Q1, sure.*
5. **(!) A sign taken two ways in one function.** `off_the_chord`
   (`spheroid.rs:556`) splits an odd function into a sign and a magnitude by
   two rules that disagree at zero. It is M1's cause. `spheroid.rs:132` uses
   the same `select_le_zero(-1, 1)`, and I did not check what it multiplies at
   a dual. Look at every such pair with `abs()` in `props`. *Q1, likely.*
6. **Prose carries the proof of the slack.** `aslant.rs:178-194`: fourteen
   lines of inequalities over a body of eight. Nothing checks the constants (m3),
   and the one step that is wrong is stated in half a sentence. *Q2, sure.*
7. **Timings with no register.** `aslant.rs:33-42` ("some 220 at 100:1",
   "215 µs in release"), `spheroid_rim.rs:64-66` ("some three times the cost").
   `W_PANEL` is computed with, and nothing takes the figure again. The first is
   already untrue (n2). I read 0.1 to 0.5 ms a panel under load. The class is
   every `W_*` in `props/quad`. *Q6, sure.*
8. **`KindUnbuilt`'s doc needs three clauses to say when it fires.**
   `props/mod.rs:553-560`. It now stands for an edge that is no plane section
   and for a scalar without a lane, two causes with two remedies, under one
   sentence that names neither. *Q5, likely.*
9. **`NotIsoRectangle` now means "not a parallel or a meridian".**
   `aslant.rs:60-66` matches it as a dispatch signal, and `iso_or_unbuilt`
   maps it on. Faces that are no iso rectangle are measured now, so the name
   and the uses have parted. *Q4, likely.*
10. **Routing by a refusal.** `reads_by_quadrature` (`aslant.rs:52-67`) runs
    `by.edge` for its error and drops the result, and the measure then runs it
    again. Any other error answers `false` and sends the face to the closed
    form to fail there. It is right, but one has to work out that it is. *Q7,
    likely.*
11. **The tips are read twice.** `quad_lane.rs:1003-1013` finds the face again
    from its first half-edge and recomputes `face_tips`, which its caller
    `face_flux_about` holds already as `held`. The reach back through
    `face_of_half_edge` is what makes the odd `Defect` (n6) needed. *Q7, sure.*
12. **Two wrappers to pass two numbers.** `mean_between` (`spheroid.rs:581`),
    re-exported as `spheroid_mean_stretch`, only builds `UnitLevel`s from
    pairs. One thing has three names within one crate. *Q1, sure.*
13. **Constants with no reason.** `CLEAR_OF_THE_POLES = 0.875`, `TERMS = 13`
    (`spheroid_rim.rs:66-71`), `SETTLED = 1e-14` (`aslant.rs:45`) where
    `series.rs` has `2^-46` for the same thing. There are now two "settled"s at
    slightly different values, and nothing says why. *Q1, likely.*
14. **Assertions that a looser enclosure meets more easily.**
    `a_spheroid_face_with_an_edge_aslant.rs:433-448`
    (`the_two_methods_meet_at_the_band`) asks only that two enclosures overlap
    within `room`. The width is bounded in the first row (8192 ulps) and by "40
    strips", both far above what is read. A tenfold loss of width passes. *Q3,
    likely.*
15. **A `rate`, a `most` and a `size` each mean two things.** `aslant.rs`:
    `most` is a function (`:130`), a fold's accumulator (`:289`) and a rate
    (`:281`); `spheroid_rim.rs:180` has `most` as the panel cap. `size` is a
    magnitude, and `Size` a length. *Q7, unsure.*
16. **`aslant.rs:9` says "nothing here decides which an edge is"**, thirty lines
    above the function that asks just that. The first is of the lane and the
    second the door. The header would read as true if the door lived elsewhere.
    *Q5, unsure.*

## What I executed, and what I did not

Executed, in release unless said:
- `review/oracle.py` on 570 faces, through the lane in both senses, the
  closed form at `Interval` and at `f64`. "On the surface" above is these.
- `review/off.py`: 180 faces of edges off by part of ε under the radial
  reading (158 read, 22 refused, no miss), and 134 under the README's
  feet (116 read, 18 refused). Of those, three at `κ = 1` missed in area (M3)
  and one at `κ = 0.01` in flux, by 2.6e-11 of its value on a width of 1.7e-9, which
  I did not trace. A run of that second set stopped early on an error of my own
  script, so it is smaller than planned.
- Probes P1 to P4, P6 to P8 and P10 (5 and 9 are numbers not used).
- Twenty mutants, and the loosened row at its old factor.
- 512 rectangles, base `08faec62` against the head, bit for bit.
- The PR's oracle script, 25 s, against mine.
- `ci` profile, `--ignore-default-filter`: `geom-brep` rows named for a
  spheroid, `taylor` or `quad::series`, 60 pass (my own probes among them);
  `sweep` spheroid and ellipse arc rows, 38 pass; `topo` spheroid rows, 12 pass.
- `scripts/work.py lint` and `scripts/gates/certification-doors.sh`: pass.

Not executed:
- The full suites, clippy, the doc gate, `mesh`, and every other gate. The
  body's totals are taken from the body.
- The mutants against `sweep` and against the unit tests in `src`.
- `Sym` faces of the new shapes, beyond what the PR's rows do.
- The panel cap: no input I tried reaches it.
- A base comparison of the sphere, cone, cylinder and torus, by run.
