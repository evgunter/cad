# PR 11758: a point at the apex of a cone whose face stops short of it

Head `2b414db28`, compared with its merge base `09db013bd`.

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. In every draw the PR gave no
wrong answer and changed none of main's. The fixes are two stale doc
sentences and one claim about the torus that does not hold. The finding
that matters most is under Style: the rule can be one line.

This rests on my probes and on reading. The gate has not run on this head
(the PR is a draft, so its test jobs were skipped), and the body says that
the fast suites are still "running, to be added here". Merge on a green gate.

## The six questions

1. **"Crosses nothing of the face" holds.** The door answers `Apex` only
   where both roots stand within the band's zero of the point it places
   them at, and that point stands within the zero of the apex. The region
   answers `Some(false)` only after `on_boundary` has decided every edge
   past the escalation. Near its apex a cone is connected through that apex,
   so a face with no edge there and without the apex holds no point there.
   A ray along a ruling reads as lying on the cone or parallel to a
   generator, and is set aside before this rule is reached. A ray that only
   runs beside a ruling is read by the neighbouring face alone, and is set
   aside where it passes that face's rim in band. (Read, sure; and drawn,
   with rulings laid 1e-15 to 0.1 off a schedule ray, half-angles from
   3e-4 rad to 3e-4 rad short of a right angle, and walls that start
   from 12 ε off the apex.)
2. **The region is read soundly at the apex.** It does not use the chart's
   azimuth there. It runs a generator from the apex to a point of the
   boundary, and since the apex is off the boundary any one generator
   decides. The draw covers whole turns, sectors, drilled walls, and
   ellipse, hyperbola and marched edges, with the apex held and not held.
3. **Points at and near the apex.** Table below.
4. **The other doors: one exception, the torus** (MINOR 1). Sphere,
   cylinder, plane and lofted walls answer at points of their carrier off
   the face, except within the band's gap of the carrier (NOTE 2). A
   spindle has no ray arm (read); half a lemon, asked at its missing tip,
   reads outside.
5. **Booleans build nothing new and nothing wrong** in my draws.
6. **It can be simpler**: Style 1.

## What was run

Each body's truth is its closed form, which uses no kernel code. Half the
points are within 1000 ε of the apex, and others are placed so that a ray of
the schedule runs through the apex.

| draw | size | wrong | main's answers changed | refusal on main, right answer here |
|---|---|---|---|---|
| points, ε 1e-6 | 15,266 | 0 | 0 | 2,394 |
| points, ε 1e-9 | 15,542 | 0 | 0 | 1,817 |
| points, ε 1.37e-12, no marched or drilled bodies (too slow) | 10,202 | 0 | 0 | 1,331 |
| boxes of points at `Interval`, 1e-9 and 1e-6 | 107,400 | 0 | not compared | |
| cones severed by a slab or a ball, then united or cut again, 1e-9 | 180 | 0 | 0 | 0 |
| a frustum, pit or cone against a body with a vertex or pole at that apex, 1e-9 | 510 (500 compared) | 0 | 0 | 0 |

- At the apex itself, over the three tolerances, main refused all 1,506
  questions on a face that stops short of it, and the PR answers every one.
- Boolean volumes are compared with a count over the closed form, good to
  about 5e-4 of the box. A wrong sliver smaller than that would not show.
- **The probes can fail.** With the region not asked, so that every `Apex`
  crosses nothing, the first 1e-6 draw gives about 35 wrong answers, all on
  faces that hold the apex.

Not run: the PR's own tests, its mutants, and the STEP round trips of the
three bodies. I did not repeat the author's figures for those.

## MAJOR

None.

## MINOR

**1. The torus has nearly the same fault, and no row says so.** The body
says "The other surfaces do not need it. A cone is the only one with a ray
arm and a point where every line has a double root." A ring whose tube all
but reaches its axis has a point where every line has two roots too close
to tell apart. Take the outer half of such a ring, bored out to the tube's
middle, and ask at its centre, which is 0.3 to 1 m from every face. No ray
settles while the tube stops short of the axis by less than about 1.7e-3 m
at ε 1e-6, or about 4e-5 m at 1e-9. The reading in band is
`LineQuadricRead::TorusDisc`; closer in it is `RayExhausted`. Main does the
same, so it is no regression, and it refuses rather than answering wrongly.
It wants a row under `work/inside/`, and the sentence in the body corrected.
`crates/topo/src/solid_contain.rs:4595` (the torus arm, through `torus_crossings` at
3125). Demonstrated, sure. I found no row for it by
searching `work/` for "horn" and similar words.

**2. Two doc sentences still state the old rule.** Demonstrated by reading,
sure.
- `crates/topo/src/solid_contain.rs:150`, the module's list of predicates:
  "A run at the apex, a ray parallel to a generator, a tangency or a root
  the meter cannot place grazes, retry".
- `crates/geom-brep/src/curve_face/line_quadric.rs:951`, on
  `ConeRoots::Apex`: "a ray, which needs an outward side at every crossing,
  as a graze".

## NOTE

1. **Just off the apex, most questions still refuse.** From 1 to 1000 ε off
   an apex the face stops short of, 95% refuse at 1e-9 (3,031 of 3,188);
   main refused 99.5%. The PR says so, and
   `work/inside/a-cones-tip-severed-inside-the-rays-apex-shell-refuses-its-sort.md`
   holds it at P3. That row is told as one about severed tips. It applies to
   every point near any cone's missing apex, so its priority may deserve
   another look. Demonstrated, sure.
2. **Curved faces refuse a point in band of their carrier, far from the
   face.** 3 ε off a cylinder's, cone's or sphere's carrier, well clear of
   the face, the query is `Escalated`. For a plane the module doc says such
   a point is off the face. This was there before, and part of NOTE 1 is
   this. Demonstrated, sure; whether it is meant I did not trace.
3. **"Within the band's zero of the apex's place"** (`solid_contain.rs:4454`)
   is of the point where the door puts the double root, which may itself be
   a zero off the apex. So the roots are within two zeros of the apex. The
   argument needs K > 2 and K is 10, so nothing breaks. Read, sure.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7. Not exercised: Q6 beyond the
gaps that the PR names, and Q8 beyond the ray arms and the region.

**1. The rule can be one line, by the path every other root takes. This is
the one that matters.** `solid_contain.rs:4549` asks the region itself, and
a second place already does that: each pushed root goes to `root_held`,
which drops it where the region says outside, and then to `root_outward`,
whose `RayConeNappe` arm exists for a hit at the apex (module doc, line
153: "the crossing is offered sideless, and grazes where it counts"). With
`ConeRoots::Apex(t) => push(t, T::zero(), RootSide::Cone)`
(`one-line-variant.patch`) I got every answer the PR gives and 22 more, all
right, over 7,656 points at 1e-6 and 2,352 at 1e-9. An apex that the face
holds then sets a ray aside only where the count reaches it. The cone's
edges are read again too, so the paragraph about not listing the face as
missed is not needed. The topo row asserts `Graze` from `carrier_roots`
and would have to ask the whole ray instead. I did not run the suites on
the variant, nor its Booleans. Likely.

**2. The argument is fifteen lines for a five-line arm**
(`solid_contain.rs:4449-4463`), and most of it defends choices that Style 1
removes. The paragraph above it also has "graze" alone on a line (4446).
Sure.

**3. The near-apex row could ask for more.**
`points_within_a_few_bands_of_the_apex_are_never_misplaced`
(`crates/sweep/tests/a_point_at_a_cut_cones_apex_is_placed.rs`) lets every
point off the apex refuse. At 0.1, 0.5 and 0.9 ε the PR now answers: 1,032 of
1,033 in my 1e-9 draws, where main answered none. The row would stay green if
that were lost. Requiring an answer under 1 ε would pin it. Sure.

## Files

- `probes.patch`: a `probe/` crate. `probe place|boxes|doors|bools|apexb SEED N`;
  `NOMARCH`, `FAM` and `DETAIL` narrow it. Seeds used: place 21, 22 (N 170)
  and 71; bools 41 to 43 (N 60); apexb 51; boxes 52, 53; doors 31, 61, 62
  and 81.
- `one-line-variant.patch`: Style 1.
