---
id: a-lofts-refined-arc-sub-walls-crease-between-their-sections
kind: issue
title: A loft at v-degree 2 or more creases between its sections at the sub-arc seams of an arc whose sub-arcs differ in angle from section to section, refined or not, though every section's arc is smooth there
status: open
opened: 2026-12-14
priority: P1
cost: H
---


Filed by EMBEDSMOOTH (PR 9264), from Review B's M9.

## Measured

`crates/sweep/tests/degree1_loft_slabs.rs`'s
`an_arc_refined_at_non_uniform_breaks_lofts_at_degree_two_with_creased_seams`
lofts three sections at v-degree 2 whose +x side is one circular arc
(bulges `tan(π/8)`, `tan 50°`, `tan 30°`, so one, three and two
sub-arcs), cut at `⅓`, `½` and `⅔` into four walls. In every section the
joints lie inside one smooth arc, so the walls meet G1 there. A probe
(finite-difference normals of the built walls, `u = 1` of one against
`u = 0` of the next, nine rows in `v`) reads:

- the seams close: the two walls' points coincide at every row (gap 0);
- at the section rows (`v = 0`, `½`, `1`) the two normals agree (0°);
- between them they do not: up to 4.65° on the seams at `⅓` and `⅔`
  (`v = 0.125`) and 3.4° on the one at `½`, while the across-seam
  `u` tangents turn up to 15.7°.

So the walls' rows meet G1 at the sections and crease between them: the
v-interpolation of each wall's net does not keep the across-seam
derivative ratio, which differs from section to section because each
section refines its arc at different end weights. That is a defect of
the loft's construction, not of the input: the user's arc is smooth in
every section.

## Effect

Tier 3 reads those seams `MixedDihedral` at their stations, so the loft
does not finish (`LoftError::NotFinished`), and the row is pinned to
that refusal. The refusal is correct for the body the loft builds; the
body is the wrong one.

## Owed

Build the sub-walls of a refined arc so they meet G1 along their seams
between sections as well as at them (a compatible refinement across
sections, so the seam's across-derivatives stay parallel as they
interpolate), then re-pin the row to build, with its volume.


## Census (2026-12-23, cross-program sitting)

Measured on main fe9512aa03 with a scratch probe (not committed): the
walls of `sweep::test_support::loft_body_construction`, finite-difference
normals of wall `q` at its `u = 1` against wall `q + 1` at its `u = 0`,
17 rows in `v`, and `sweep::loft_body`'s verdict. The same at the
default ε, 1e-6 and 1e-12: the crease is geometry, and the verdicts
match but for one more finding at 1e-6 (below).

| Sweeps of the +x arc, by section | v-degree | Worst crease on the arc's seams | `loft_body` |
|---|---|---|---|
| 90°, 200°, 120° (the row's fixture) | 2 | 4.65° | `MixedDihedral` on the seam at ½ and on both struts at the arc's ends |
| 60°, 170°, 110° (one sub-arc, refined at ½) | 2 | 5.05° | `MixedDihedral` on the arc's seam alone |
| 100°, 160°, 130° (two sub-arcs each, no refinement) | 2 | 1.84° | `MixedDihedral` on the arc's seam alone |
| 300°, 200°, 340° | 2 | 8.41° | `MixedDihedral` on three of its five seams |
| 120°, 180° (two sections) | 1 | 0.0001° | builds |
| 90°, 200°, 120° as slabs | 1 | 0.0000° (slab 0) | `MixedDihedral` on the struts at the arc's ends |

What this adds to the row:

- **Refinement is not the cause.** Any loft at v-degree 2 or more
  through three sections or more creases at an arc's sub-arc seams
  where that arc's sub-arcs differ in angle between sections, with
  equal sub-arc counts too (100°, 160°, 130°). Two-section lofts and
  slabs (v-degree 1) are G1 there, by the argument below.
- **The row's fixture cannot be re-pinned to build.** Its 200° section
  turns concave at both ends of the arc (−10°) where the 90° and 120°
  sections turn convex (+45°, +30°), so the struts at the arc's ends
  (`seam_edges[0][1]` and `[0][2]`, edges 9v1 and 13v1) are mixed
  dihedrals in fact, at every v-degree. The `MixedDihedral` the test
  pins is partly theirs. A re-pin needs sweeps that keep both corners
  convex: 60°, 170°, 110° refuses on the arc's seam alone, the same
  defect, refined at ½. At 1e-6 the row's fixture's findings also name
  its seam at ⅓ (10v1), read as a `Turn`.

**Why.** At a C⁰ joint of a section's homogeneous net, the joint's
point is `q = α·b₋ + β·b₊`, where `b₋` and `b₊` are the control points
either side. Every section is Euclidean-C¹ at every joint in its own
parametrization: `α/β = h₊/h₋`, the knot spans beside the joint (the
standard form's equal sub-arcs give 1 = 1, and knot insertion keeps the
relation). That alone makes a two-section wall G1: there
`det(S_j, ∂S_j/∂v, S_{j−1}, S_{j+1}) = v(1 − v)(α_B β_A − α_A β_B)`,
zero exactly when the ratios agree. At v-degree 2 or more through three
sections the columns interpolate as general combinations of the
sections' rows, and the seam stays G1 only where `α` and `β` themselves
are one pair in every section. They are not: the size of the pair
follows each section's sub-arc weights (at the row's seam at ⅓,
`(α, β)` is `(0.333, 0.667)` in the 90° section and `(0.374, 0.749)` in
the 200°).

**No re-weighting of rational-quadratic sub-arcs reaches it.** The
freedom is a Möbius weight ratio `ρ` per span and a scale per section.
`ρ` multiplies `α` at a span's right joint and divides `β` at its left,
so for a span with a seam at each end the product of those two
coefficients is invariant. Across the row's sections it is 0.333,
0.374 and 0.349 for the span from ⅓ to ½. An arc whose only seam is
one joint (two end spans) could be re-weighted to agree, but `ρ ≠ 1`
moves which point of each section sits at each `u`, which is the loft's
correspondence.

**A lift that does reach it, prototyped** (a model of the skin in
numpy: standard-form sub-arcs, refinement to the union, Eq. 10.8
parameters, homogeneous interpolation; it reads 4.81° on the row's
fixture where the kernel reads 4.65°, the difference being the chord
parameters averaged over the arc's rows alone): raise each section's
arc strip to u-degree 3 and multiply each span by a positive linear
factor `e(t)`, chosen joint by joint so that the section is
homogeneously C¹ at every joint, the joints kept as triple knots.
`e(t)·Q(t)` projects to the same point as `Q(t)` at every `t`, so every
section's locus and parametrization are kept (the solve came out at
`ρ = 1` in every case tried), and `α`, `β` are then `h₊/(h₋+h₊)` and
`h₋/(h₋+h₊)` in every section. Measured crease after the lift: 2·10⁻⁴°
or less (the probe's finite-difference floor) on the row's sweeps,
120°/180°/150°, 300°/200°/340° and 20°/340°/100°, locus unchanged to
1e-14. The factors grow along the arc (to 14 over six spans with the
first span's factor fixed at 1); the first factor is free and can
balance them.

## The design question

Each answer below changes the skin's representation of an arc wall,
which pcert's arc-rim image reads, so this row is not a local fix.

- **A. Lift every arc strip** (u-degree 3, homogeneously C¹ at every
  joint, joints kept as triple knots). One representation. The wall is
  still cut at each joint, where DESIGN `[topology]` puts a cut: where
  a carrier is not C¹ by its knot structure (a lofted circle stays four
  walls, Ev on `[ev]` PR 5913). Lofts whose sections share one sub-arc
  structure keep their body, since identical weights in every section
  interpolate as the Euclidean net (concentric circles, every station
  sweep). Two-section lofts and slabs of arcs that differ change their
  body between the sections, though they are G1 today.
- **B. Lift only where the v-interpolation needs it**: v-degree 2 or
  more, three sections or more, and an arc whose joint pairs differ.
  No body that builds today moves, but one wall kind gets two
  representations, which `work/README.md` ranks P1 to avoid.
- **C. Stay rational-quadratic and re-parametrize**: a single knot
  inside each sub-arc gives each span's two halves their own `ρ`,
  which frees the invariant. It moves which point of each section
  joins which inside each sub-arc (the correspondence the README says
  the loft states), and breaks the arc-rim image's one span per
  sub-arc. Not prototyped.
- **D. State the crease as the loft's body** at v-degree 2 or more,
  and re-pin to a fixture that keeps its corners convex. That keeps a
  refusal of arcs that are smooth in every section.

Under A and B the arc rim's image has to learn the lifted row. Pcert's
`IsoArc` (`crates/geom-brep/src/pcurve_cache.rs`, the variant's `ends`
and `iso_arc_g`) states a boundary row as rational-quadratic sub-arcs at
held end weights, and the certificate compares those weights to the
chart's exactly. Every cap–wall rim and interior section rim of a
lifted wall goes through it. Hence cost H, not M.

Not proposed: removing the triple knots once the lift makes them
removable. That would merge the sub-arc walls into one face and
reverse PR 5913's ruling.

## Probed in the kernel (2026-12-24, `lathe/loft-probe`, `dc965ef8fb`)

A wall that interpolates the sections' corresponding *points*, written so
that an arc is one wall, has degree `2n + 1` around the section, `n` being
the number of sections whose arcs differ in angle.

- 60°, 170°, 110° finishes and is certified embedded at ε 1e-6, 1e-9 and
  1e-12, with a crease under 1.6e-4° (the probe's floor) and a volume that
  holds an independent quadrature. 300°, 200°, 340° finishes too.
- With the cuts kept, the first finishes and its embedding is refused.
- One wall through 200°, 340° and a full turn finishes.
- Degree 13 is refused by the volume quadrature:
  QUAD's `the-volume-of-a-spline-wall-refuses-above-degree-eleven`, which
  has to land first. Six sections of narrow arcs that differ have no seam
  today, and would otherwise stop building.
- A Boolean whose hole lies inside one wall refuses
  (QUAD's `a-ringed-spline-face-has-no-volume-lane`). Two that pass today
  only because the hole straddles a cut, on the 340° wall and on the pinned
  circle, would refuse.
- At degree 7 a Boolean across a cap rim takes 4.8 times today's time, and
  at degree 11 9.8 times.
- **Not explained:** a pinned circle's volume after a cap-rim cut reads
  1.088 ± 20.7 on the one wide wall, where today's four walls read
  1.459296.

The model's 80° crease on 300°, 200°, 340°, against 8.41° measured, is
spacing along the loft: the kernel spaces the sections by chord length, and
the same skin at even spacing creases 81.8°.

## The body builds now (2026-12-24)

An edge of a loft ends where its walls turn from convex to concave
(DESIGN `[topology.conventions]`), so the row's fixture is no longer
refused as `MixedDihedral`: its seams are parted where their crease turns,
and the loft hands back a legal body whose walls crease where the author
drew one smooth arc. So the defect is silent, and "Effect" above no longer
holds. The pin is `degree1_loft_slabs::an_arc_refined_at_non_uniform_breaks_lofts_at_degree_two_with_creased_seams`,
red the day the seams are smooth.

## The two forms timed side by side (2026-12-24, `lathe/loft-probe`)

Seconds, "a Boolean that cuts the wall's cap rim (the lily: its union) / the mass after it". eps 1e-9, medians of three unless marked, one machine; runs vary by up to a third (the lily's fit by more). "Switches on" is four savings in the readers. Three reuse a value already computed; the uniform weight changes the bounds, and that they still enclose is sampled and not proved. The mass keeps its u-slice between v nodes, the arm's cells are memoized, a uniform weight stays at degree 0 along v, and the edge certificate is memoized with its record replayed.

| body (distinct arc angles) | wall | u-degree | main as it is | switches on |
|---|---|---|---|---|
| circ2 (1) | today's | 2 | 4.9 / 1.4 | 2.2 / 0.9 |
| | exact | 3 | 9.7 / 5.1 | 4.4 / 1.9 |
| | fit | 7 | 33.2 / 5.2 | 14.4 / 2.7 |
| row (3) | today's | 2 | refused at its finish | refused |
| | exact | 7 | 14.1 / 12.4 | 6.2 / 3.4 |
| | fit | 7 | 21.5 / - | 8.3 / 1.8 |
| rows5 (5) | today's | 2 | refused at its finish | refused |
| | exact | 11 | 74 / 47 | 31 / 17 |
| | fit | 7 | 87 / 13 | 31 / 6.1 |
| lily leaf (17) | today's | 2 | 132 / 18 | 56 / 18 |
| | exact | 34 | nothing reads it | nothing reads it |
| | fit | 7 | 475 / 38 (one run) | 169 / 33 |
| | fit | 5 | not run | 188 / 27 (one run) |

(row's fit mass is with a reader's known end-row defect put right.)

Other facts. The exact wall's u-degree is 2n + 1 for n distinct angles. An exact wall of ten angles (degree 21) finishes in 27 s and its mass takes 71 s; from degree 25 an eps-wide wall does not finish. The fit's pieces at 1e-6 / 1e-9 / 1e-12: 12 / 36 / 112 at degree 5, 6 / 14 / 32 at degree 7. The fit's volumes are the tighter: rows5 19.053447 +- 1.3e-5 against 19.053445 +- 1.1e-3.

Without the uniform weight, the three other savings alone, on a machine that
read slower that hour: circ2 today 3.3 / 0.8, exact 7.3 / 2.2; row exact
10.1 / 3.5, fit 11.9 / 1.3.

The volume's width, exact against the degree-7 fit. Uncut: row 7.8e-6 (met)
against 1.9e-5 (work budget spent); rows5 9.9e-6 (met) against 2.8e-5 (spent).
After the rim cut: row exact 8.1e-6 (met); rows5 exact 9.7e-4 (spent), fit
1.0e-5 (met).

With four angles (degree 9) the uncut volume meets its target at 4.8e-6 and
the cut one misses at 3.8e-5; with six (degree 13) the uncut one meets it at
1.2e-5. So on bodies that are cut, the exact wall's limit stands at about
degree 7 today. It depends on the body: circ2 raised to degree 7 missed after
its cut.

## Decided (Ev, 2026-12-24, PR 10406)

`crates/sweep/README.md`, "What a loft's wall is", holds the rule. The four
answers under "The design question" are superseded. In order of building:

1. **This row**: the points decide the wall, an arc is one wall however wide,
   and the wall is held exactly up to the limit of degree. Until the fit
   lands, a loft past the limit keeps today's wall, so that no body that
   builds today is lost.
2. `work/lathe/the-fitted-wall-of-a-loft-past-the-readers-degree.md`: the fit
   past the limit, and the set of lofts that holds the limit to its rule.
3. `work/lathe/a-computed-arcs-angle-differs-by-rounding-between-scaled-copies-of-one-outline.md`.

An ordinary loft's Boolean takes about twice as long on the exact wall as on
today's (circ2, 9.7 s against 4.9) without the savings in the readers, so
those land first (PR of `lathe/spline-repeats`, and SECT's PR 10717).

## Built (2026-12-25)

Item 1 of the above. The rule and its *Not yet* are in
`crates/sweep/README.md`, "What a loft's wall is" and "Where a loft's walls
are cut"; the form is `skin::one_weight_of`, and the limit is
`skin::EXACT_WALL_DEGREE`. 60°, 170° and 110° builds at ε 1e-6, 1e-9 and
1e-12 with the volume of the definition, worked out from the outlines.

**The cost**, CPU milliseconds in release at ε 1e-9, main `33f0eec76` (with
PRs 10431, 10836, 10837 and 10717) and then the branch, medians of three
interleaved runs on one machine:

| Body | Finish | Mass | Cut across a rim | Mass after | Pocket | Mass after |
|---|---|---|---|---|---|---|
| circ2: a circle of two half turns, three radii | 401, 507 | 986, 1144 | 2583, 5139 | 1230, 2780 | 3907, 8478 | 2768, 3371 |
| full: circles of one arc | 413, 482 | 982, 1144 | 1974, 5900 | 1175, 3808 | 2758, 9188 | 1265, 4008 |
| row: 60°, 170°, 110° | refused, 625 | –, 1293 | –, 9074 | –, 3689 | –, 12698 | –, 7065 |
| same30: arcs of 30°, no raise | 133, 129 | 113, 112 | 1501, 1439 | 161, 153 | 1942, 1897 | 265, 261 |

So a Boolean on a wide wall takes 2.0 to 3.3 times main's, and not the twice
that was expected. Most of the growth is the trimmed volume quadrature, then
the certificates of the section's edges. The lily, past the limit, was timed
on an earlier main and cost the same on both. Where an angle is a symbol a
wide wall costs far more:
`a-wall-over-unlike-arcs-costs-minutes-to-certify-at-sym`.

**Left, each with its row:** the fit past the limit
(`the-fitted-wall-of-a-loft-past-the-readers-degree`), a loft pinned at a
joint inside an arc
(`a-loft-whose-sections-touch-inside-an-arc-is-cut-at-its-writing`), and the
spacing of the sections, which still reads control points
(`a-lofts-spacing-reads-its-sections-control-points`).
