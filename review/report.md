# Review of PR 12425, at `1364ca2c734f`

**Verdict: APPROVE-WITH-FIXES.** No MAJOR, 4 MINOR, 9 NOTE.

The rates are right. Some 24,000 of them, on 677 faces of mine to 100:1, agree with a
40-digit oracle that reads no kernel code and takes no difference. On main
the same faces give rates wrong by up to 58 times the face's own size at
100:1, which is the defect that the row states. What is left to fix is what
the tests do not hold, what the text says, and what the body leaves out.

## MAJOR

None.

## MINOR

**m1. The tests hold no rate of the spheroid's own place or axis, of a face
on the `AGAINST` side, or of an edge run backwards where an edge is aslant.**
DEMONSTRATED.
`crates/geom-brep/tests/a_spheroid_face_carries_its_rates.rs:150,165` builds
every edge forward and every face `FaceSense::ALONG`, and its numbers
(`Face::lifted`) are the two radii and the planes: no centre, no axis, no
second loop. Claim 1 of the dispatch and the title "in every parameter"
name them. Mutants in `rule.rs` and `spheroid.rs`, over all 44
`spheroid_face` rows of geom-brep's suite, slow ones included:

| Mutant | what kills it in geom-brep | in sweep |
|---|---|---|
| the axis held still in `along` (`rule.rs:181`) | **survives** | survives `a_cut_spheroids_body_is_measured` |
| `sense.signed(sum)` read as `sum` (`rule.rs:244`) | **survives** | survives the same |
| the centre held still in `Stretch::of` | survives | `a_dual_measures_a_spheroid_cut_aslant` |
| `e.forward` not read (`rule.rs:242`) | two older rows, by a parallel's rate | survives |
| the second loop on not read | one older row (`..._in_the_polar_radius`) | survives |

The first two are live in my probe: with the sense dropped, 425 rates of
120 random faces stand outside their `DualInterval` (a rate wrong by 7 times the
face's size), with the axis still 200 of another 100 faces'. A cavity's wall is an
`AGAINST` face. With the sense dropped, sweep's other 44 `spheroid` rows pass too. The head is
right on all of these (my draws hold the frame, the centre, `AGAINST`,
backward edges, up to three loops), so this is a gap and no defect.

**m2. The text leans on "a dual certifies nothing" for more than DL1 says.**
BY-INSPECTION.
`rule.rs:18-20` and the body excuse the rule's error from an enclosure's
rate by DL1. DL1 (`docs/DUAL-DESIGN.md:12-22`) says too that `Dual<Interval>`
is there for "enclosures of derivatives", for E5's bounds and E7's pruning,
and `crates/geom-core/src/dual.rs:10` calls them "*certified* derivative
enclosures". So a rate at `DualInterval` is meant to hold the truth. The
quadrature's part is harmless, since it is under the rounding (claim 2), and
that is the reason that suffices. But see m3, where the truth does stand
outside. `Real::left_out` says the same of a dual already on main, so the
conflict between the three texts is older than this PR, and the PR adds a
reader that rests on it. No production code takes such a rate as certain: E7's
pruning is not built, and no document measure reads a volume or an area.

**m3. The truth stands outside a `DualInterval` rate where an edge is off its
place by part of the band, and the module says only that the quadrature's
error is left out.** DEMONSTRATED.
Six of some 4,000 enclosures on the 112 faces of that set, all of one kind: the
rectangle of sines −0.3 to 0.6 over 1.1, its side a plane a part of ε off the
centre, at ε = 1e-9 (`special.py band`, faces 10, 34, 38, 62, 66, 94). At ratio 1.5
with the side `3e-10` off, the flux's rate in that side's distance is read as `[−0.8332164934796,
−0.8332164934737]` and is `−0.8332164933099`: 28 times the enclosure's width
outside, `3e-11` of the face's size. The value's enclosure holds the truth at
the same face, by the strip that `Stretch::slack` adds. The strip goes
through `left_out`, whose tangent is zero, so the rate does not know of it.
It should grow with the band; I ran ε = 1e-9 alone. `left_out`'s zero tangent is
older than this PR, and I did not run main on these faces at this door. What is owed is the sentence: `rule.rs:18` names
the one error that does not matter and not the one that does.

**m4. The body does not say that main's values moved.** DEMONSTRATED.
"The value stays the closed form's, bit for bit" is true of this head's
closed form. But that form now reads a meridian about its image's axis and
met it before about its edge's own, so `f64`'s and `Interval`'s measures of
faces with a meridian are other numbers than main's. Of my 229 faces to 100:1 that
both read at `f64`, 95 moved: by roundings as a rule (under 7e-14 of the number),
by up to `5e-11` where an edge stands in the band and `6e-10` on a sliver. At
`Interval`, 184 of 225 moved, from a hundredth of main's width (in the band) to
1.03 of it. Against
the oracle the head is the better one in the band (worst area error `9e-12`, main
`4e-11`), and the same elsewhere. None is newly refused, and the truth is
inside every enclosure of both. So it is an improvement, and it is owed a
line under "What moved".

## NOTE

**n1. Past 1000:1 oblate the area's rate in the ratio loses its digits, and
nothing says so.** DEMONSTRATED. The error grows about as `u/κ²`: up to
`3e-10` at 1e-3, `3e-8` at 1e-4. At 1e-6 a cap above `s = 0.3` of a unit
spheroid reads `−7.6e-5` where the truth is `+4.7e-6`. Main reads the same
number for a cap or a zone, and a like error on most others, so it is no
regression. On a lune main was the nearer (truth and main `2.801732e-5`, head
`2.801719e-5`). Where `DualInterval` reads the face it holds the truth. The rows
stop at 100:1, as the body says.

**n2. `HALVINGS`' comment is wrong on a prolate spheroid.** DEMONSTRATED by a
port of the walk (`panels.py`), not in Rust. `rule.rs:107-112` says that the
halvings fall short only past `1e14` to one. The place of the branch is
formed as `κ/√((κ−1)(κ+1))`, which is `1 + 1/(2κ²)` and rounds to 1 from
about `4e7` to `7e7`. There the walk runs to its 48 levels on a circle through the
pole. It ends, at some 1,000 panels.

**n3. The refusals at tier 3 are not asked what they are.** BY-INSPECTION.
`a_spheroid_face_whose_hole_leaves_it_is_refused.rs:131` holds `is_err()`
alone. A refusal of a stale image or of the fixture's own would pass as the
notch's. The sound twins bound this, and the mutant shows that the question
is what refuses where the body says it is. The name of the refusal would
hold it.

**n4. `Sym<Dual<_>>` is shut out of every curved face, cylinders included.**
DEMONSTRATED by a compile probe (`rev_m2_bound.rs`).
`EdgeRule` has an impl for `Sym<B>` only where it certifies, which
`Sym<Dual64>` does not (`geom-core/src/certify_half.rs`). On main
`curved_face` took any `Decide`. Nobody in the workspace calls it so, and on a
spheroid a refusal is better than a wrong rate. But the trait's docs say that
"a scalar that carries a tangent" reads by the rule, and this one carries one
and has no impl.

**n5. For an aslant face a dual's value is the rule's, and the base's is the
certified quadrature's**, so they are two numbers that agree and not one bit
for bit. DUAL-DESIGN opens with "its value channel **is** the plain `T` run,
bit for bit", and a sensitivity refuses as `MeasuredValueDrift` where the two
differ in a bit (`crates/editor-core/src/stackup.rs:1055`). BY-INSPECTION, and
latent: no document measures a volume or an area. The body says that the rule
gives both, and not that this parts from the contract.

**n6. The wide rates at `DualInterval` reach further than the row says.**
DEMONSTRATED, and no finding against the PR (it is left open there). Areas are
wide as well as fluxes, by up to 14 times the face's size on a random face
with no parallel (`gen.py 7 60 far`, face 47). The row's table gives 0.2 for
an area, and the test excepts faces with a parallel alone.

**n7. An edit to `rule.rs` alone does not run the five rows that hold the
rates until the night.** BY-INSPECTION. They are in the slow set
(`.config/nextest.toml:6986`), which a PR runs only where its diff edits the row's
own file or spells its name, as this PR does. In the fast set,
`a_meridians_tilt_has_its_own_rate` and the gap's row stay, and each killed some
of my mutants. Panels of 3.2 (`LONGEST`) were found by a slow row alone.

**n8. `CLEAR` is held by no row between 3 and 8.** DEMONSTRATED: at 3 all 44
pass. The rule's own error there is at most `4e-14`, so nothing is at stake
but the sentence that the number is needed.

**n9. A real face is refused as `SenseContradicted`.** DEMONSTRATED, the cause not
traced. The larger part that a circle leaning 0.7 cuts off, its circle through the
south pole (`special.py`, faces 11, 27, 43 and five more, at every ratio), and one
random face of `gen.py 7 60 far` (25). Both duals refuse it so, and the certified
quadrature refuses these faces too; I did not compare which refusal it gives. It is
loud, and likely the sphere's own question of the side, so not this PR's.

## The claims

1. **Every rate is right: held.** DEMONSTRATED. Oracle
   `review/probes/oracle.py`: a plane's number moves the area by `a²∫w(s)(y·n′
   − d′)dt` along its edge, the others by surface integrals through Stokes; it
   agrees with an eighth-order difference quotient of itself to 2e-31. Seeds:
   each number alone and a random direction over all of them. Faces: 1 to 5
   edges and up to three loops of parallels, meridians, planes nearly either,
   planes through and beside a pole, and any; whole turns, lunes and halves
   through both poles, slivers to 1e-5, edges in the band, split and backward,
   `AGAINST`, a tilted frame, centres to 5,000 off; ratios 0.01 to 100. Worst,
   over the face's size: `1.3e-12` near the origin, `3e-11` by a pole at sine
   0.9999, `4e-10` on a sliver of 1e-5, `2e-8` at 5,000 from the origin. Each
   is the input's rounding times the corner's conditioning, and where
   `DualInterval` answers it holds the truth, but for m3. 66 of the faces were
   `AGAINST`, 46 of those with an edge aslant.
2. **`DualInterval`: held but for m3.** Boxes of no width: no miss outside the
   band. Boxes of width 1e-11 (48 special and 25 random faces, of which 27 and 21
   refuse), the truth sampled at four places in each: no miss. At 1e-10 and wider every one of these faces refuses, its loop not
   shown closed, so wide boxes do not arise. **The rule's error**, with no rounding
   (`rule_error.py`, 550 circles, 1e-6 to 1e6): at most `9e-20` of the integral
   of the integrand's size for the value, `2.2e-19` for the rate in the ratio,
   `2.5e-18` for a rate of the height. The comment's `64/15·ρ⁻¹⁶`
   is `2.5e-19`, as it says. Whether the design says it: m2.
3. **The walk: held**, but for n2's comment. A round spheroid and a parallel
   have no finite branch and are read at `LONGEST`. Most panels: 136 to 100:1,
   348 to 1e6, some 1,015 at any ratio.
4. **The value: held.** On every face that the closed form reads, `Dual64` is
   `f64` and `DualInterval` is `Interval` to the bit. The dual answers
   where the certified quadrature does and refuses where it does, on 565 faces of
   565 outside the band, and its value lies in that one's enclosure to 1e-13.
5. **`EdgeRule`: held** for the scalars that exist, but for n4. A dual of a dual
   and `Dual<Sym<_>>` have no `Decide`. Other surface kinds take the bound and
   reach no call of it.
6. **The reason for the tangent by hand: true, and there is a way with no
   exception.** A door beside `Real::meet_readings`, in `dual.rs`, which is
   already "one's value, the other's tangent", would be in the gate's home and
   ask no new bound of thirty signatures. See Style.
7. **What moved: m4.** I did not take a K row or compare a decision record.
8. **The bodies at tier 3: held, as the body says it.** With the question off,
   the notch at ratio 0.01 passes at ε = 1e-6, 12 ε past, and not at 1e-9 or
   1.37e-12; the one-loop face passes at all three. With it on all pass.
   `certified_again` returns each failure or panics; it skips a curve that is
   not certified, and leaves it to tier 3. See n3.
9. **The older rows: held.** Read whole: each is the bound alone.
10. **The tests can go red: held for what they vary.** Killed: the closed form's
    own rate, a meridian about its edge's axis, panels not halved, `CLEAR` 1,
    `LONGEST` at 3.2, `M` still, the ends still, the height still, the joins
    out. Survivors: m1 and n8.
11. **The closed rows: held**, with one clause open and disclosed: a notched zone
    "at rest at every lane scalar" is at `f64` alone. KERNEL-VERBS' "Spheroids"
    agrees with the open rows that it links.

## Spec deviations

- Reported: the rate by a quadrature and not by `∫G dt`'s elementary form; holes
  at rest at `f64` alone.
- Not reported: m4 and n5.

## Rubric

- **Idiom and structure: 4.** One rule for every edge, and the shared
  `measured` takes out a copy; the bound spreads one kind's detail over every door.
- **Test quality: 3.** The rates that are varied are held well, against
  differences held to a certified measure; the frame, the sense and the loops
  are not varied (m1).
- **Honesty of docs and comments: 4.** The `c/a` on main is stated plainly and is
  so; m2, m3 and m4 are left out.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. The first two matter most.

- **A spheroid's detail is a bound on every curved face** (`rule.rs:40`,
  `curved.rs:309` and five more, `topo/src/props.rs`, `quad_lane.rs`,
  `validate.rs`, some thirty rows). A cylinder's caller now states `EdgeRule`, a
  name that means nothing there, and most tests write `Decide +
  geom_brep::props::EdgeRule`, though the one implies the other. The choice is of
  the scalar, as `left_out` and `meet_readings` are, and those are methods of
  `Real`. Sure (Q7).
- **`by_plane` is described as what it is not for a meridian**
  (`spheroid.rs:349`, `:569`). Both say that the edge is read about its image's
  own plane's normal. For a parallel it is `image.n`. For a meridian it is the
  conic's own frame (`own`, in `Stretch::edge`), whose normal leans by another
  amount, and that difference is the very defect that this PR cures in the
  other reading. Sure (Q2, Q5).
- **A third fixture of planes cutting a stretched unit sphere**:
  `a_spheroid_face_carries_its_rates.rs` (`Face::edges`) beside `Spheroid` in
  `a_spheroid_face_with_an_edge_aslant.rs` and in
  `a_spheroid_face_measures_its_closed_form.rs`. Each picks the longer axis first
  and seams the ellipse by hand, each at other scalars. Likely one fixture generic
  over the scalar. Likely (Q1).
- **`T::with_no_lane(ruled).flatten()`** (`curved.rs:2786`): an `Option` of an
  `Option` of a `Result`, where the outer `None` means "certifies" and the inner
  "the closed form reads it". I read it three times. Likely (Q7).
- **`reads_by_quadrature` is asked twice of one face at a dual**, by topo
  (`props.rs`, `quad_out`) and again in `rule::face`, and `edge` a third time in
  `carried`. Each decides, so a dual's walk asks more questions than its base's.
  Unsure whether anyone counts them (Q1).
- **Two `HALVINGS`**, 10 in `spheroid.rs:833` and 48 in `rule.rs:112`, parent and
  child modules, of two different halvings. Sure, small (Q1).
- **`with_the_rate_of` does not carry a poisoned value into the tangent**, where
  `meet_readings` takes care to (`dual.rs`). I found no face where it shows.
  Unsure (Q1).
- **`a_dual_measures_a_spheroid_cut_aslant` holds the area's rate against the same
  rule's values**, and the area itself against nothing. The volume has a closed
  form there. Sure (Q3).

## What I ran, and what I did not

- Built geom-brep's suite and sweep's. The 58 integration rows of geom-brep with
  `spheroid` in their name, slow ones included, at ε = 1e-9: pass. The two tier 3
  rows at 1e-6, 1e-9 and 1.37e-12: pass. The gate script and `work.py lint`: pass.
- My probes: `crates/geom-brep/tests/rev_m2.rs`, `review/probes/*.py`. Main's side
  was read by the same probe with the base's sources of `geom-brep/src` swapped in.
  The mutants are `review/probes/mutants.diff`, picked by `M2_MUT`.
- The probe of scalars (`rev_m2_bound.rs`): `Sym<Dual64>: EdgeRule` does not compile
  (n4). The file is left as it was tried and does not build; that is its finding.
- I tried the cut body's value at `f64` against `Dual64` in sweep (n5). My probe
  refused by a wrong door at `f64` and shows nothing.
- Not run: whole suites of any crate, clippy, the geom-brep and topo unit tests, the
  `Probe` build and K rows, mesh. `Sym` was not measured, only read. The decision records
  and the K row were not compared. `curved/spheroid/apart.rs` was skimmed.
