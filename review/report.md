# Review of the fix pass of PR 11910 (reviewer n9)

Read at the frozen head `849dd999e8451947a60e5db97932d52c8da44d08`, from
`b4be91e449` on, with the two merges. Main's side is `7be8f2974d`.

## Verdict

**APPROVE-WITH-FIXES.** 1 MAJOR, 4 MINOR, 6 NOTE.

No wrong body was found in 6,300 answers on spheroids, at 1:100 to
100:1. What the fix pass says it cured is cured. One pose that a ball builds
still refuses on every spheroid, under every operation, and the PR says that it
builds: main's cure for it was merged and left on the sphere alone.

## MAJOR

**M1. A flat across the mouth of a hole refuses on a spheroid, where a ball's
builds. DEMONSTRATED.** `crates/topo/src/boolean/ops/interior_cuts.rs:387`:
`turned_meridian` matches `geom::Surface::Sphere` only, and answers `None` on a
spheroid, so the cut-in tries the first meridian and no other. Where that one
runs into a hole, the boolean refuses `Join(BooleanJoin(SectionLoopMixed))`.
Main's 15 turned meridians are what cured this on the ball
(`a_flat_across_the_mouth_of_a_balls_hole_builds`,
`crates/sweep/tests/a_wall_drilled_through_its_seam.rs`).

- **The plainest case** (`n9_flat`): a spheroid, a square pocket cut in at the
  equator opposite the seam, then a flat milled across its mouth. ∖, ∩ and ∪
  all refuse at (1, 1.001), (1, 1.5), (1.5, 1), (1, 10) and (10, 1). The ball
  (1, 1) builds all three. With the pocket on the seam's side all of them build.
- **At random** (`n9_fuzz mouth 0 60`): 72 of 472 answers refuse so, in 18
  poses, at every ratio (seeds 19, 21, 24, 27, 28, 30, 32, 33 and on). The same
  poses on a ball: 480 of 480 right.
- **Not only at a mouth**: 2 of 60 bodies with two tunnels through them and
  then two planes refuse the same way (`n9_fuzz holes 52`, `59`). Their images
  on a ball build.
- **The cause is that one arm.** With `| geom::Surface::Spheroid { frame, .. }`
  added to it (`review/n9-turned-meridian.patch`) all 72 build and measure
  right (464 of 472; the other 8 are the corner's bend in band), and so do
  seeds 52 and 59.

It is no regression, since main refuses the plane altogether. It is a MAJOR
because the PR says the opposite, in three places, and no row or tracker file
holds the gap:

- `docs/KERNEL-VERBS.md:61`: "a plane-faced body combines with it under every
  operation", with the missing poses listed after it;
- `work/ovoid/a-spheroid-meets-a-plane-wherever-a-sphere-does.md`: "An interior
  loop, which is any plane whose section meets no seam, builds already". That
  page also quotes the ruling that it breaks (parity with the sphere);
- the body's "What is still refused", which leaves it out.

## MINOR

**m1. The fourth uncaught mutant is not harmless for the reason given, and the
row that says it catches it does not. DEMONSTRATED.** The body: "The turn's
period taken as `2a`: it only charges more." `per` is the length the form is
divided by (`crates/geom-brep/src/implicit.rs:954`), and no turn's period. With
`2a` for `2a²/m` the form of a flat body grows by `a/m`, so a conic within the
band reads **off**. That is the unsafe way. At ε 1e-6,
`a_circle_touches_a_spheroid_only_within_the_band` does go red for it: on
(1, 0.01) at (2.9, -1.1), a circle 8e-7 off the wall answers `At([])`. At 1e-9
and 1.37e-12 nothing in the two geom-brep files goes red. Meanwhile
`a_conic_off_the_wall_is_not_read_on_it_by_its_image`
(`crates/geom-brep/tests/a_conic_crosses_a_spheroid.rs:276`) names this mutant
("the form over twice the equator's radius") and stays green at all three.
I changed `per` and left `floor` as it is.

**m2. The second uncaught mutant's reason is false too. BY-INSPECTION, the
survival DEMONSTRATED.** The body: the noise over the floor in
`conic_quadric_noise` is read by "only a refusal's text".
`crates/topo/src/boolean/slit.rs:3025` (`off_by_a_point`) decides with it:
`|residual| − noise`, and a positive sign places the conic off the wall. Noise
not divided by the floor is up to 100 times too small there. It is asked only
after the pose refused on `Noise`, which on a spheroid is the far ratios at a
fine ε. I built no pose that reaches it.

**m3. What is refused at 1.37e-12 is understated. DEMONSTRATED.** The body
names 100:1. Of 40 random half-spaces 3 refuse there under all four operations,
each of them on a moved body with a radius past 50: (91.7, 1.16) and
(100, 6.13) on `RimRead::Fit`, and (1.49, 54.9) on the image's certificate. The
last two are 16:1 and 37:1. The same planes' images on a ball of the lesser
radius build. No random half-space refused at 1e-6 or 1e-9.

**m4. The refusals speak of a sphere. BY-INSPECTION.** `cut_in_along`
(`crates/topo/src/boolean/ops.rs:10140`) and what it calls answer a spheroid's
face with "the cut's meridian joins two loops of the sphere face", "the sphere
face carries a loop with no extent", "the sphere's meridian is a point", and a
dozen more (`:10238` to `:10864`). The user of a spheroid is told of a face that
the body does not have.

## NOTE

- **n1. A pole beside the cut is as it is on a ball.** Planes aimed near a pole
  refuse in 62 of 240 answers, and their images on a ball in 58, for the same
  reasons. One pose alone is the spheroid's own, seed 21. The tangent and the
  seam families: 4 of 240 each, and 4 on the ball.
- **n2. A brick refuses more often than on a ball, as the body says**: 1 of 120
  on the spheroid at 1e-9, 0 of 120 on the ball. I did not count bricks at 1e-6.
- **n3. Three volumes past my own bound** (`holes 27`, `40`, moved) are off by
  6e-13 to 1e-12, on bodies 13 and 15 long against tunnels 80 long. I read that as
  the rounding of the moved brick's corners: it is a thousand times under ε.
- **n4. Two spaces in one list.** `closing_meridians` reads planes of the body's
  own space beside circles of its image. At a meridian plane their zeros agree,
  and only the margins differ. BY-INSPECTION, no pose found.
- **n5. Findings of the two reports that the body's table leaves out**, with
  what I found at the head. From y5: n1 (a pole of (1, 0.01)), n2 (two cut
  bodies, the filed curved partner), n3 (`RayExhausted` for an image that is not
  round: still returned at `crates/topo/src/spheroid_region.rs:314`, now said in
  its doc), n4 (`chart_normal`: now mapped), n5 (`ConicForm`'s docs: mended), n6
  (judged sound there), n7 (the deleted row), n8 (ratios dropped by the run's ε:
  the plane's rows now keep the far ones at 1e-6, by `planed`), n9 and all of its style section. From v8: n1 to n5 and
  its style section. None is a MAJOR or a MINOR of theirs.
- **n6. "m3–m6 (y5): mutants that no row caught" is two findings in one.** m3, m5 and
  m6 are rows that asked too little. They are answered, in the rows: the second
  cut now goes through the centre at every ratio, the touch row tells on from
  off, and the oblique row asks every operation.

## The claims

1. **A section that meets no seam is cut in: held on a face without a hole,
   broken on one with a hole** (M1). No wrong body. Counts below.
2. **A leaning section is always the ellipse: held.** 600,000 planes at 1e-9,
   1e-6 and 1.37e-12: no error, no reading between the two, the worst stored
   section 0.9996 ε off. All 150,000 that are square to the axis to a rounding
   give a circle.
3. **The merge lost nothing of main's: held for the other kinds, and M1 for the
   spheroid.** Head against base, each answer to the bit of its volume, its
   counts or its refusal: 160 each for a ball, a rod, a cone and an elliptic
   cylinder, and 12 for a torus. Every one is the same. The elliptic cylinder is
   not among the kinds that the body compared. I read each file where the head
   equals neither side in geom-brep and topo, and found no other loss.
   `certified_arc` answers `None` on a spheroid, as the branch did.
4. **The findings are answered as the table says: held for the rows I could
   ask** (M1, m1, m3 and m7 of the reports, and the leans). No
   `NegativeVolume` in any run. The markers of a hand-charged rounding are 89 in
   geom-brep and topo on both sides, so "nothing that this PR adds" is true.
   Left out: n5.
5. **The new rows can go red: held. The four reasons: two held, two broken**
   (m1, m2). Mutants below.
6. **What is still refused: broken** (M1, m3). The rest of the list is true
   where I asked.

### Random poses

`n9_fuzz`, each pose asked ∪, both ∖ and ∩, each result through
`validate_geometric` and measured against an oracle that slices the unit ball.
`f64`, ratios 1:100 to 100:1, ε 1e-9 unless given.

| family | answers | right | refused | the same on a ball |
|---|---|---|---|---|
| half-space, any lean | 264 | 264 | 0 | 0 refused |
| half-space, ε 1e-6 | 160 | 160 | 0 | 0 |
| half-space, ε 1.37e-12 | 160 | 148 | 12 | 0 |
| from the ball, at any ratio | 240 | 240 | 0 | 0 |
| the same at 100:1, and at 1:100 | 480 | 480 | 0 | 0 |
| a slight lean | 240 | 240 | 0 | 0 |
| a slight lean at 100:1, and at 1:100 | 480 | 480 | 0 | 8 |
| along the axis | 240 | 240 | 0 | 0 |
| near a pole | 240 | 178 | 62 | 58 |
| near the seam | 240 | 236 | 4 | 4 |
| near tangent | 240 | 236 | 4 | 4 |
| slab | 240 | 240 | 0 | not run |
| brick | 480 | 476 | 4 | 0 |
| two bricks | 480 | 480 | 0 | not run |
| three planes in turn | 708 | 708 | 0 | not run |
| two tunnels, then two planes | 936 | 917 + 3 (n3) | 16 (8 are M1) | M1's two seeds build |
| a flat across a hole's mouth | 472 | 392 | 80 (72 are M1) | 0 |

### Mutants

Switched by an environment variable, kept as `review/n9-mutants.patch`, with
`review/n9rows.rs` as geom-brep's `tests/n9rows.rs`.
Geom-brep's two files ran at three ε for `P`, and the rest at 1e-9.

| | mutant | red |
|---|---|---|
| A | the cut's plane not mapped onto the sphere | the random half-space, the leaning slab |
| B | the crossings not taken back to the body | the leaning slab |
| W | the least radius anywhere for a side's lever | both bricks across the wall |
| K | a spheroid's face not read at a vertex | the rim's vertex |
| Q | the pole beyond a section read too far down the axis | the leaning slab |
| J | a conic's first derivative not mapped | the touch, the span that ends on the wall |
| P | `per` as `2a` | the touch, at 1e-6 only (m1) |
| N | the noise not over the floor | none (m2) |
| L | no section given for a divider on a spheroid | none in sweep's file. It falls back to the charged side, and topo's unit row, which I did not build, asks it |

The body's other two reasons I read and did not run: the envelope's radial term
is under the term beside it, and `Latitude` without its `max` only adds slack.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q6 by the body alone. Q8 not.

**s1 (★). A `match` that names one kind and lets the rest fall to `None`. Q1,
Q4. `sure`.** `crates/topo/src/boolean/ops/interior_cuts.rs:375-391`. The
`let .. else` takes the sphere and answers "no meridian left" for a spheroid, as
it does for a cut that has run out of turns. The new kind compiled and refused
somewhere else, under another name. The class: a reader of the cut-in that lists
its kinds by hand beside `closing_meridians`, which has both.

**s2 (★). A mutant list that was not run. Q3, Q5. `sure`.**
`crates/geom-brep/tests/a_conic_crosses_a_spheroid.rs:276-277`. The doc names a
mutant that leaves the row green (m1), and the body lists the same one as
uncaught. The class: a "Mutants:" line written from what the row is meant to do.

**s3. Words that were true of the sphere. Q4. `sure`.**
`crates/topo/src/boolean/ops.rs:10131-10864`: a field `sphere` that may hold a
spheroid, and the messages of m4. A reader has to know which "sphere" is the
face and which is its image, and here both are in play.

**s4. A sentence that does not end. Q5. `sure`.**
`crates/geom-brep/src/pcurve_cache/projected.rs:3396-3398`: "`m` there is only a
bound its reader already holds as metres, and on an elliptic cylinder, whose
reader takes distances." Two sides of the merge were joined, and the second half
says nothing.

**s5. A refusal reused for what it does not say. Q5, Q7. `likely`.**
`crates/topo/src/spheroid_region.rs:314`. y5's s7, answered by a doc line. The
name still says that rays ran out.

**s6. A filter that gives a green row less to ask. Q3. `likely`.**
`crates/sweep/tests/a_spheroid_is_cut_aslant_by_a_plane_face.rs`, `radii()` and
`few_charged`: at 1e-6 the turned brick asks fewer ratios and lets half of what
it asks refuse. The row says so. It would stay green if the refusals there
doubled.

**s7. An invariant held by a comment. Q2. `unsure`.**
`crates/geom-brep/src/pcurve_cache/speed.rs:369`: "No line is imaged on a chart
that scales its heights". y5's s4, unchanged.

## What I ran, and what I did not

**Ran**: the probes above (`crates/sweep/examples/n9_*.rs`, in the dev
profile); `a_spheroid_is_cut_aslant_by_a_plane_face`, all 12 green at 1e-9, the interval
row with them (the mutants were not asked of that one); `a_conic_crosses_a_spheroid` and `a_plane_cuts_a_spheroid`,
10 green at each of the three ε; the nine mutants; the base's build for claim 3.

**Did not run**: topo's library tests, whose build is past what I was given, so
the unit rows in `sectors`, `chord_join`, `ring_path` and `slit` are read only;
geom-brep's library rows; my own poses at `Interval`; sweep's rows at 1e-6 and
1.37e-12;
bricks at 1e-6; the fast or the slow set of any crate; clippy, the gates and the
doc gate; the torus past three poses; the author's own mutants as they wrote
them. I read no other review's branch.
