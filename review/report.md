# Review of PR 11566: a spheroid face measures its closed form

Frozen head `c887cc660ef7b11e1593cd6121c4ca56069e1337`, change read as
`git diff dd477bda3..c887cc660`.

## Verdict: APPROVE-WITH-FIXES

0 MAJOR, 5 MINOR, 7 NOTE.

The numbers are right. The derivation holds on paper, and no strict enclosure
over 2 500 random faces missed a 50-digit oracle. No face that is not an iso
rectangle was measured, and no other kind's bit moved. What needs fixing is
round the numbers: refusals that come early on *slender* spheroids too and call
a sound face a stored-data fault, one decision that stalls at `Sym`, and tests
that do not pin what they say they pin.

## MINOR

**M1. A prolate face refuses sooner too, and a sound face is refused as a
stored-data fault. DEMONSTRATED.**
`crates/geom-brep/src/props/curved/spheroid.rs:183-189`, and the claims at `:23-28`,
`:117-120`, `docs/predicate-dimension-audit.md:496`, and the PR's "Known limits".
The text says that incidence "is decided in the spheroid's own metres" and that
an *oblate* face refuses sooner, for an edge "off by nearly ε". Neither is so for a
rim. (The audit row does add "from above", which is the truth of it.)
- *Prolate*: `fit` is multiplied by `growth() = c/a`, but a radial stand-off is
  not stretched by the carry, so it reads up to `c/a` times too long. On `(1, 3)`,
  a rim `0.9e-9` m too wide (inside ε = 1e-9) escalates at a margin of `2.58e-9`,
  and one `9e-9` m too wide (in band) is *decided* `OffSurface { RimRead::Fit }`.
  At `(1, 1)` the first is measured and the second escalates. On `(1, 100)` the rim
  `0.9e-9` m too wide, *inside* ε, is already `OffSurface`.
- *Oblate*: `fit` is read on the sphere and not carried back, so an axial
  stand-off reads up to `a/c` times too long at this first decision, not only at
  the sphere's own later premises. On `(100, 1)` a rim `0.9e-9` m too high is
  `OffSurface`.
- *Worst case*: at ratio `r`, a rim off by about `ε/r` escalates and one off by
  about `10ε/r` is refused as `OffSurface`, whose standing is row 4, "a kernel or
  stored-data fault: aborts" (`props/mod.rs:615`). Zones of unit size with each
  rim moved by less than half of `share·ε` (400 per cell), refused:

  | ratio | share | oblate | prolate |
  |---|---|---|---|
  | 5 | 0.9 | 335 | 211 |
  | 10 | 0.3 | 226 | 90 |
  | 30 | 0.1 | 223 | 86 |
  | 100 | 0.05 | 347 | 245 |

  At 30:1 and share 0.9, 28 oblate and 33 prolate faces were called `OffSurface`
  with every rim within ε.
- Records that carry only their `f64` rounding are not hurt: 0 of 144 bodies of
  0.01 to 450 m to 100:1 refused in three places each, and 1 of 3 600 stored faces read at `Interval`
  did (prolate, 1 000 m, 100:1).
- Nothing off its surface was accepted. The defect is the refusals and the text.

**M2. The width decision stalls at `Sym` where it is open. DEMONSTRATED.**
`spheroid.rs:406`. A zone of `(1, 2)` over latitudes −0.35 to 0.8 and `1e-4` rad
of turn, with each radius a parameter of relative half-width `1e-6`:

| | sphere | spheroid |
|---|---|---|
| dev, 512 terms, degree 24 | 0.16 s, measured | **85 s**, then `Escalated` on `FaceArea` |
| opt 2, 512 terms, degree 24 | 0.02 s | **17 s**, then `Escalated` |
| opt 2, 4 096 terms, degree 128 (the shipped dials) | not printed | killed at 170 s, unfinished |

Three faces of my random box population did the same in dev (143, 154 and 197 s;
their spheres 0.2 to 0.4 s). It is this decision and not the series: with
`HALVINGS` at 1 or 4 it still took 77 s, and deciding the width on `region.area`
in its place took 0.25 s and measured the face. It needs a strip whose width the
box leaves open, so it is rare. I did not find what in the symbolic lane is slow.

**M3. The body row's "certified enclosure" is one number, and the reason given
for its slack is not the reason. DEMONSTRATED.**
`crates/sweep/tests/a_spheroids_body_measures_its_closed_form.rs:62-66, 91-102`.
The row measures an `f64` body whose faces all take closed forms. `volume_pad` is
then `0.0`, and `MassProperties::enclosure` says that no bound of the value's
rounding is in those ends (`crates/topo/src/props.rs:126-130`). `hi − lo` was `0`
on every one of my 432 readings, so `hi − lo <= 1e-9` cannot fail, and the row
compares an `f64` with a constant to within `miss`.
- The slack is therefore the `f64` reading's own rounding with the record's, not
  "an ulp of their place off the ideal body's". Read at `Interval`, the stored
  records of 600 lunes (five ratios to 100:1; home, tilted, 600 m off) held the
  ideal area with **no** slack (area only; I did not read a volume so).
- A sphere's bodies miss by at most `3.2e-16` relative wherever they stand. A
  *prolate* one's miss by up to `8.9e-15` at 10:1 and `2.9e-13` at 100:1, turned or
  850 m off, and an oblate one's by `4e-16`. So the row's `1e-11·8·ratio` is some
  two to three orders looser than what is there, and would not see a loss of digits.
- The unit's bar, "inside its certified bound", is thus held by `geom-brep`'s face
  rows only (and there with 4 ulps of slack), and by no row on a body.

**M4. Half of the test that keeps a wrong number out has no row. DEMONSTRATED.**
`spheroid.rs:374`. With `above(lo, level)? == Sign::Negative ||` deleted, every
spheroid row in `geom-brep` and `sweep` is green, and what a wedge of a *south*
cap leaves of its spheroid is measured: `(1, 3)`, rim at 0.2, one radian, answers
area `26.470` where the truth is `27.843`. As written the code refuses it. The
committed row has the north cap's complement alone, and the PR body's "a level
held to one extreme only" is one of two mutants.

**M5. `seam_loops` on a spheroid, and the held points in its side, have no row.
DEMONSTRATED.** `crates/geom-brep/src/props/curved.rs:6170` and `:478`.
`seam_loops` made to refuse every spheroid, or `boundary_material_sign_holding`
dropping `held`, leaves the `geom-brep` and `sweep` spheroid rows green. The
caller drops the error (`topo/src/props.rs:7575`, `.ok()`), so a break would be
silent: no census of a region covered twice. The code is right today: over 20
region cases on `(1, 10)`, `(10, 1)` and `(3, 0.5)` it reads as on `(1, 1)`.

## NOTE

- **N1. More mutants that survive** (DEMONSTRATED, `geom-brep` rows): the rim fit
  without `growth()`; the meridian's `lean` not asked; its height `|high − c|` not
  asked; closure not decided in the spheroid's metres; `above()` not in metres;
  the width test dropped; the length not grown. No row states a *meridian* off its
  spheroid, a loop open by a decided gap, or a spheroid face of no width. Some
  are caught by the sphere's premises behind them, which the rows do not show.
- **N2. The area is wide over a box** (DEMONSTRATED). At `Sym`, relative half-width
  `1e-6`, the area's width over (relative box × largest radius²) reached 3 200, on
  a 70:1 oblate face. A strip of 1.4e-3 rad on `(7.6, 13.9)` read
  `[0.0958, 0.2382]`, 85 % of its middle, where the sphere's was 6.4 % wide.
- **N3. Cost beside a sphere's** (DEMONSTRATED). At `Interval`, the same to within
  a half. At `Sym`, 1.2 to 1.9 times at home and 1.5 to 7 times tilted and 600 m
  off (dev). Optimised, at the shipped dials, one far wedge took 1.36 s against
  0.06 s (its log was not kept).
- **N4. Early refusals at `Interval` with a wide frame** (DEMONSTRATED). With the
  frame's own trigonometry enclosed, 35 of 2 500 faces escalated, all with a
  largest radius over 190 m and a ratio over 15.
- **N5. Stale text on `unbuilt_kind`** (BY-INSPECTION). `edge_nurbs.rs:2594` says
  that "no edge certificate, chart image, wedge or **measure** is written" on such
  a kind, and a spheroid is the one it answers for.
- **N6. Stale text on `sphere_boundary`** (BY-INSPECTION). Its doc
  (`curved.rs:7177`) says that the flux lane does "not parse". A spheroid's does.
- **N7. The branch door calls a spheroid's edge "a sphere meridian arc"**
  (BY-INSPECTION). `curved.rs:1310`, and its "Per kind" list and that of
  `require_iso_rectangle` have no spheroid.

## The claims

1. **The derivation: held.** Re-derived from nothing: the shape term as a cone's
   volume under a stretch of determinant `κ`, the position term, the mean as
   `∫w ds/Δs`, the `2 atanh` form of the difference of logarithms, the reduction to
   the printed numerator, `(1 − x)M²`, and the halving. Run against the arcsine and
   logarithm forms, themselves met by quadrature on 40 faces.
2. **The bound: held.** 2 500 random faces (radii 1e-3 to 1e3, ratios to 100:1,
   centres to ±1 000 m, all tilted, both senses), everything built at `Interval`
   so that no slack is owed: 2 465 answered, 0 missed, flux or area. Largest `f64`
   miss 78 ulps of `reach·size` in area, 13 in flux. The remainder is included;
   over boxes no reading missed the oracle or a corner of its box. Looseness: N2.
   The body row's slack is **not** what the author says: M3.
3. **Near-equal radii: held.** 400 pairs, from equal through one ulp to 1e-4 apart.
   Nothing divides by `a − c`. Both derivatives match a 50-digit central difference
   through equality. One group of mine was dropped: at `a == c` my wedge's meridian
   is a circle of radius `a`, which does not move with `c`.
4. **Only iso rectangles: held.** Notches, steps, an L, slots to a pole, a bowtie,
   floors and ceilings on one latitude, windows, lunes, complements, 2π − 1e-6 of
   turn, nearly square planes, rims off by 0.9 to 11 ε: no wrong answer. The code
   is right and half untested (M4).
5. **The side: held** for both senses, reversed loops, one- and two-loop faces and
   held tips. Cavities and bowls were read only through faces with the bit turned;
   I built no body of either.
6. **Refusals: broken in part** (M1). By kind and shape they are true. Near ε they
   are early on both oblate and prolate faces, and past about `10ε/ratio` misnamed.
7. **No other kind moved: held.** 6 000 faces (sphere, cylinder, cone, torus) at
   `f64`, `Interval`, boxed `Interval` and `Dual64`, with sides, both doors and seam
   reads: the two dumps are byte for byte one file. `Sym` was not in this dump.
8. **The callers: held.** Swept by every `matches!`/`let` on `Surface::Sphere` and
   by `unbuilt_kind`, in `props`, `chart_image`, `chart_singularity` and `topo`. The
   one sphere-only read in the measure path, `topo/src/props.rs:6561`, is the
   anchor's offset of the filed P3. The others are lanes that still refuse.
9. **The tests: partly.** 17 single mutants against the `geom-brep` rows, 6 red, 11
   green (`review/out/mutants.txt`; one, the dropped remainder, the PR reports). The oracle script is independent: it integrates the
   chart's element, and rerun it prints the committed 64 pairs.
10. **The cost: broken** at `Sym` (M2). At `Interval` it is no surprise.

## Spec deviations

- Reported: the area by one rational form in place of `asin`/`atanh` (an
  improvement, and owes nothing); the quadrature lane unused; the revolve's own
  bodies and the lily meridian left to a later lane.
- Not reported: "every body measures inside its certified bound" is not what the
  body row tests (M3).
- The revolve's bodies are left "to the lane that lands last", which names no row.

## Rubric

- **Idiom and structure: 4.** Reading the face on its sphere reuses the closed forms
  whole, and one form for every ratio is better than the spec asked. The lengths
  are the weak part.
- **Test quality: 3.** The face rows are strong and the oracle is independent; half
  of `latitudes`, `seam_loops` and the edge premises are unpinned.
- **Honesty of docs and comments: 3.** Limits are volunteered, but "in the
  spheroid's own metres", "certified enclosure" and "an oblate face" are not so.

## Style

Questions exercised: Q1 to Q8. The ones that matter most are marked **(!)**.

- **(!) Two decisions of one premise, in two metres** (Q1, Q7).
  `spheroid.rs:202-209` against `sphere_loop_uncusped`'s `LoopClosed`, and `:183`
  against `CircleFit`. Each is decided here, then again on the sphere in lengths
  that may be `a/c` longer. The second cannot be turned off, so the first cannot do
  what its doc says. Confidence: sure.
- **(!) A paragraph stands where a unit would do** (Q2). The "Lengths" paragraph,
  `edge`'s doc and four audit rows all explain which metres a margin is in, and one
  is wrong. A length on the sphere and one on the spheroid are both `T`. Sure.
- **(!) An assertion that cannot fail** (Q3), `hi - lo <= 1e-9 * largest` in the body
  row (M3). Any row that calls `measure_to` on closed-form faces and asserts a width
  has the same hole; I did not sweep for them. Sure.
- **A second level comparison** (Q1). `above` (`:349`) and `RimLevel::gap`/`meter` both
  measure a chord between two `UnitLevel`s under `RimRead::Level`, at different
  arms, so one predicate name carries two margins. Likely.
- **Boundaries parsed three times** (Q7). `edge`, `sphere_region` and `boundary` each
  classify every edge, and `iso_sides` and `latitudes` each concatenate the loops
  again. Likely.
- **Comments left on the wrong arm** (Q4). The notes for a spline ("no closed form
  for a spline", "no rim inventory", "`Approx` refuses here") now stand over
  `Surface::Spheroid` at `curved.rs:476`, `:687` and before `:2746`. Sure.
- **`growth` and `moves`** (Q7). `growth` is the largest factor forward, and nothing
  names the largest factor back (`a/c`), which is the one the text worries about.
  Unsure.
- **`stretched_sphere_arm`** (Q7) is one line with one caller, in another module from
  the stretch. Unsure.
- **The refusal sentence** (Q5). "the area and volume of a spheroid face of this shape
  are not measured yet" does not say which shapes are, so a reader has no next step.
  Likely.
- **`iso_or_unbuilt` drops the `what`** (Q7), so a notch, an oblique cut and a second
  rim are one refusal to whoever debugs it. Likely.
- **`HALVINGS = 10`, `TERMS = 5`** (Q6) have no stated reason beside them; the PR body
  says that the remainder is 1e-26 of the area, and the code does not. Sure.
- **Measured times in `.config/nextest.toml`** (Q6) that nothing retakes; the file's
  own habit. Unsure.

## What I executed

- `geom-brep` in dev: the population, box, near-equal, shape, jitter, stored-record,
  cost and seam probes, and the committed spheroid rows under each mutant.
- `sweep` in dev: 144 bodies at three places each, and the committed spheroid rows, once
  with the three mutants of M4 and M5 in together.
- The base in its own worktree, for claim 7. The author's oracle script.
- `geom-brep` at opt level 2, for the times in M2 and N3. Those times, and the runs
  that localised M2, were read off the terminal and have no log in `review/out/`.

Probes are `crates/geom-brep/tests/zz_review_*.rs` and
`crates/sweep/tests/zz_review_bodies.rs`, all `#[ignore]`d; the oracle, checker and
mutant runner are in `review/probes/`, and outputs in `review/out/`.

Cargo was run without `local-scripts/with-build-slot.sh`, on a box of my own.

**Not executed**: the full gate sets, the slow set, clippy, `topo`'s own rows under
any mutant, tier 3 on a spheroid body, and anything above `sweep` and `mesh`. The
release build was stopped as too slow. The cavity and the bowl held from inside
were not built. Whether a document's rebuild reaches M2's face was not tried, as no
public door makes a spheroid.
