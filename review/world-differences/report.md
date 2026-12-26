# Review: nine world-difference decisions lose their rounding charge

Frozen head `ad04cf3eee690e88456b8d2479df055ac3df6961`, against
`a3de362972451a0a189efa2fe1c74ff23f196fa7`.

## Verdict: APPROVE-WITH-FIXES

No MAJOR. The nine sites fit, no in-box answer was found on the wrong
side at any of them, and no whole Boolean that the base builds is refused
by the head in what was run. The fixes are to what two rows say, to one
diagnosis, and to three decisions whose lost charge no test would miss.

## Findings

### MINOR

**1. `sphere_gap_reads_no_wrong_side_at_the_least_eps` stays green with
its gap read 1.1 floors low** (`crates/geom-brep/tests/torus_gap.rs:1092`).
Its doc says "Red against a gap read 1.1 floors off, either way". I added
a shift to `gap` in `sphere_gap` and scanned it, in floors:

| shift | row | shift | row |
|---|---|---|---|
| -0.90, -0.95, -1.00, -1.05 | red | +0.90, +1.00, +1.02 | green |
| **-1.10, -1.15** | **green** | +1.05, +1.10, +1.15 | red |
| -1.20, -1.25, -1.30 | red | | |

The doc reasons from the exact gaps (0.901ε and 10.195ε). The `f64` gaps
there are 0.665ε and 8.646ε, so 1.1 floors low lands both in the refusing
gap. DEMONSTRATED. Confidence: sure.

**2. A charge put back on three of the nine decisions turns nothing red**
(`pair_section/torus.rs` `sphere_gap`; `pair_section/cones.rs`
`against_sphere`'s `SphereTangency`; `curve_face/pose.rs`, the meridian).
Each charge was planted in turn at 1.37e-12. All the unit's rows stayed
green, and so did every other test that finished among those with a
fitting name: 571 for `sphere_gap`, 385 for `SphereTangency`, 683 for the
meridian. Four of those six wider runs were cut off at my time limit
before their slowest tests; the crate's inner tests ended for the first
two plants.
One red there, `probe_sphere_octant`, is red without the plant too.
The rows ask only for no wrong side, and a charge only narrows, so the
unit's own change could be undone unseen. `RuledCylinders` and
`segment_clear_of_circle` do have a row that reds on it. The assertion
under "Rows to lift" reds for `sphere_gap`. DEMONSTRATED. Confidence: sure
for the runs named, likely for the whole suite, which was not run on each.

**3. "No wrong side was seen" does not hold of the crossing cylinders'
pose** (`work/oneround/two-crossing-cylinders-gap-rounds-over-their-axes-sine.md:29`).
The sentence was measured on the ruled side's discriminant and slope, at
the pose's own numbers, which cannot show an error of the gap itself. Read
against the stored walls, `CcDecision::CrossingNest` answers on the wrong
side at 1e-9: 74 of 29,996 poses at an axes' sine of 1e-6, and at least
one at 1e-8, all inside the stored-extent bound (none of 29,998 at 1e-2
or at 1e-4). One pose has an exact gap less the radii's difference of
+220.17ε (80 digits) and reads Negative at -286.5ε:

```
r1 0x40ca62b9fa8a7cd8  r2 0x40ec41981b76a11a
o1 [c1001e1eaa9912fc, 40fcd58e6e219d97, c0ec9b2013b038bf]
u  [bfed805938318153, bfbdf0f63d144a12, 3fd7a2c0a5d23556]
o2 [40c90598b91af360, 40fe46f41233e47e, c0f0a9bb143976b3]
v  [bfed8058f4a00b1b, bfbdf106e1e53aa2, 3fd7a2c0a5d22859]
```

The base gives the same 74, so the unit did not cause it. No wrong final
section or body was shown. These carriers stand past the 1 km session box
(origins at 1e5 m), so they are in the box of C1 at 1e-9 and not in a
finished body's. DEMONSTRATED at the decision. Confidence: sure.

**4. The march tells the wrong story when a torus pose refuses a size**
(`crates/geom-brep/src/ssi.rs:1511-1514`). `TorusPoseRefusal::Size`
carries which length and why. The mapping drops both and always says "the
torus pair stands farther apart than the representation carries". The
length read is `‖(s + R, h)‖`, so audit #17's own pose, a sphere and a
torus with one centre, refuses because the torus is large, and would be
told that the pair is far apart. BY-INSPECTION. Confidence: sure of the
mapping, likely that a caller can reach it.

### NOTE

**5. Past the range, the lost charge had refused some poses that now
answer**, and `two-cylinders-past-1e153-metres-answer-the-wrong-section`
says "none at 1e153". Between 1e140 m and 1e155 m, on the same scaled
poses, the head answers unlike its own 1e100 m answer where the base
refused: 32 crossing cylinders and 9 sphere × torus. At 1e153 m that is 9
and 1. I did not settle which are wrong, since these poses are near
tangent to within rounding at that scale. All are far past the
stored-extent bound. Confidence: sure of the counts, unsure of the harm.

**6. The new size read does not stop every changed answer of the coaxial
tube**: 23 poses at 1e154 m and 17 at 1e155 m answer unlike 1e100 m, the
same ones on the base, so the charge did not stop them either.
Confidence: sure.

**7. Off target:** `a_cone_sections_form_stays_within_its_bound` went red
in one of my runs at a drawn seed (`CAD_FUZZ_SEED=0x211f3c164ca617fe`). It
is red on the clean head and on the base with that seed.
`work/green/main-red-a-cone-sections-form-leaves-its-bound-at-a-wide-cones-far-level-section.md`
holds the test already. Confidence: sure.

## Claims

- **C1: stands (executed for eight sites, read for one).** Hill climbs
  against an oracle of my own, worst error in u·D (floor 32), over 1e-9,
  1e-6 and 1.37e-12: `sphere_gap` 6.58, coaxial tube 5.78, apex on torus
  6.63, cone × sphere 5.28 (all five reads), meridian 0.33 near the band,
  `segment_clear_of_circle`'s miss 3.82, ruled discriminant and slope
  2.45. The first five use double-double (1.4 to 7.9 million evaluations
  each at each ε), the last two 60 digits in a separate transcription of
  the formula (0.6 to 1.2 million). Against the geometry, with the axis
  taken unit, the first five are at most 9.08. `Window::along_b`'s skew
  was only read, beside the unit's own row.
- **C2: stands (executed)** at the real doors of sphere × torus, coaxial,
  cone × torus, cone × sphere and circle × torus: 57 to 596 thousand poses
  each at each ε, about both thresholds, 0 on the wrong side. The segment,
  the ruled reads and `along_b` follow from C1 only.
- **C3: stands (read only), with one exception.** The rows call the
  functions that production calls. The ruled row builds its
  `RuledCylinders` with an invented gap, `|(q − p)·a|` (style, S1), and
  `along_b` is held by its `carried` part, with `foot.gap()` outside it.
- **C4: stands (executed).** 13,200 matched section readings (some
  skipped): every difference is a refusal on the base; none it answered is
  refused or changed. 3,327 matched whole Booleans in six families at
  1.37e-12 and 1e-9 (1,434 and 1,893): no body or empty answer of the base
  is refused or changed; at 1.37e-12 the head gives 33 answers that the
  base refused, at 1e-9 the two are identical. 18 more, aimed at the
  meridian class with rims 8.5ε to 14ε off, were refused alike by both, so
  that class was not seen to cost a body; that sample is small. The
  sampling is thin for ball × torus (32 to 38 cases), apex × torus (5 or
  6) and two rods (4), where one case takes many seconds.
- **C5: stands in the range, with NOTE 5 past it (executed).** Cone ×
  sphere shows no differing answer from 1e100 m to 1e306 m.
- **C6: the two kept charges stand (read only). The crossing gap's
  sentence is falsified (executed)**, finding 3.
- **C7: stands (executed at the extrude door).** Past the box, arcs of 1e4
  to 1e7 m and shapes at x of 1.1e3 m and beyond either refuse
  (`PastRoundingReach`, `OutsideSessionBox`, or the profile's own refusal)
  or, for arcs of 1e4 and 1e5 m at 1e-9, build a body whose vertices are
  in the box. I did not build a wrong `segment_clear_of_circle` reading
  and follow it to a body.
- **C8: stands for the code (executed and read).** `bare-rounding-allowlist.sh`,
  `from-computed-sites.sh`, `system-libm-calls.sh` and `work.py lint` pass,
  and no removed decision name is left outside `work/`. Finding 1 is a doc
  that claims more than its row holds; S2 is stale tracker text.
- **C9: falsified in part (executed)**, findings 1 and 2. The table:

| plant | went red |
|---|---|
| `sphere_gap`'s charge restored | nothing (finding 2) |
| cone × sphere `SphereTangency`'s charge restored | nothing (finding 2) |
| the meridian's charge restored | nothing (finding 2) |
| the ruled discriminant's charge restored | `each_site_reads_its_exact_pose`, `every_family_holds_its_reading_within_the_floor_at_the_diagonal` |
| the segment miss's charge restored | `a_segment_reads_clear_from_the_bands_edge_on` |
| `sphere_gap` a floor low | `sphere_gap_reads_no_wrong_side_at_the_least_eps` and 3 more in `torus_gap` |
| `sphere_gap` a floor high | 5 in `torus_gap`, not that row |
| apex on torus a floor high | `cone_torus_pose::an_apex_on_the_torus_reads_node_or_touch_as_the_torus_crosses_it` and `a_ruling_in_the_tangent_plane_at_the_apex_refuses`; no row of the unit |
| `SphereTangency` a floor high, a floor low | 3 in `cone_pair_section` each, `a_ball_touching_a_generator_is_decided_tangent` among them; no row of the unit |
| the segment miss a floor low, a floor high | `a_segment_reads_clear_from_the_bands_edge_on` |
| the segment miss two floors low | that row and `a_segment_read_clear_of_a_circle_is_clear_of_it` |
| the tube's size read removed | `the_audits_open_sites_refuse_past_the_range` |
| the dropped offset not read across | `a_coaxial_spheres_tube_row_reads_across_the_dropped_offset` |

What the restated rows guarded is still guarded, except that the old
sphere-gap row was red with the charge dropped, which is now the design.
Audit #17's row reds with the size read removed.

## Deviations

- The crossing gap printed and not held, the two kept charges, the
  overflow past 1e153 m and the sweeps held in the box only: reported, in
  the items.
- SILENT: the size read refuses under a message about distance (finding
  4). The circle's meridian deviation is held on a drawn family although
  it divides by `R − r`, outside the README's stated form; the row's
  comment says so, the unit's table does not.

## Rows to lift

In `sphere_gap_reads_no_wrong_side_at_the_least_eps`, in place of the
first assertion. Green on the head; with the charge back it reads `None`
and is red:

```rust
assert_eq!(inside, Some(true), "a gap of 0.901ε answers, uncharged");
```

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only for the files
that the diff touches. S1, S2 and S3 matter most.

- **S1** (Q3, Q5) `crates/geom-brep/src/admission_family_rows.rs:247`. The
  ruled row says that it reads "on the pose's own numbers", and it reads
  none: the gap is an exact `f64` made up from the draw, taken without
  error on both lanes. So the row holds the chain after the gap only, and
  the one input that is known to round badly is outside it. A reader of
  the table's 5.1 u·D would not learn that. Confidence: sure.
- **S2** (Q4) `work/oneround/rounding-pads-on-well-conditioned-formulas-are-deleted.md:62-70`.
  The page still says that the ten sites "keep main's charge". The same
  sentence in `site-rounding-charges-owed-a-re-posing.md` was brought up to
  date and this one was not. The class is a fact stated on two or more
  tracker pages: I would look at every page that names the unit's id.
  Confidence: sure that it is stale, unsure that a closed account owes it.
- **S3** (Q1, Q7) `crates/geom-brep/src/pair_section/cones.rs:153-163` and
  `cylinders.rs:72-82`. `floor()` now returns a decision itself where it
  has no floor row, so `read_across` on one of the twelve decisions that
  lost theirs would compile and name both rows alike. The two enums hold
  the same hand-written map with the same catch-all. Which decisions are
  read across is a convention where the variants could say it.
  Confidence: likely.
- **S4** (Q6) `crates/geom-brep/src/admission_family_rows.rs:372-405`. The
  README's form asks for a reading "dividing by nothing that can vanish".
  The meridian deviation divides by `R − r` and is held by a family that
  goes down to `R − r = 1e-7·R` near a meridian, and by an assertion away
  from one. Three helpers and two comments carry that argument, and
  nothing at the production site points to it. Confidence: likely.
- **S5** (Q3) `crates/geom-brep/src/admission_family_rows.rs:397-400`. The
  assertion away from a meridian asks only that a deviation read definite
  is not zero. It never asks about one read `Zero`, which is the answer
  that puts a circle on the torus. Confidence: likely.
- **S6** (Q5) `work/oneround/world-difference-chains-exceed-the-admission-floor-at-the-diagonal.md:150`.
  The table gives cone × sphere "four reads". The site makes five
  decisions, and `SphereBetweenNappes` has no reading of its own in the
  row; its formula is `generator_stand_off`, which the row does call. My
  climb read it, and it holds. Confidence: sure.
- **S7** (Q2) `crates/geom-brep/src/admission_family_rows.rs:223`. "Within
  a few dozen floors" and "up to twenty floors" describe one draw in one
  comment. The sum of three terms explains it, and the text does not.
  Confidence: unsure.
- **S8** (Q5) `crates/profile/src/seg.rs:5540-5595`. The second family was
  renamed "a long segment", and the variable that picks it is still
  `binding`, the word for a charge that binds. `fine_band`'s doc still
  calls it "the fuzz rows' band", and the segment sweep now runs at
  `least_band`. Confidence: sure.
- **S9** (Q3) the same sweep's doc, "Red where the miss is read two floors
  low", is true and is honest that one floor low is not seen. The
  companion row reds there, and the sweep's doc does not say so.
  Confidence: sure.
- **S10** (Q7) `crates/geom-brep/src/pair_section/torus.rs:664-672`. The
  size read is there for its refusal and its value is thrown away, then
  the tube row computes a like length again. Taking a `Size` into the tube
  and gap readings would tie the two. Confidence: likely.
- **S11** (Q1) `crates/geom-brep/src/admission_family_rows.rs:38,85,90` and
  `curve_pair/pose/window.rs:1304`. `floor`, `Radii` and `read` became
  `pub(crate)` so that one row in another module can use the harness. That
  row builds its own `Reading` by hand, a second way beside `both`.
  Confidence: unsure.

## What was executed, and what was read

Executed:

- Fast sets of geom-brep, topo and profile on the clean head, default ε:
  11,295 passed, 0 failed, 1,679 skipped.
- The unit's rows on the clean head at 1e-9, 1e-6 and 1.37e-12: geom-brep
  family rows and `along_b`'s row 3 of 3, topo 5 of 5, profile 6 of 6, at
  each. `torus_gap` and `conic_sizes_are_decided`: 31 of 31 on the clean
  head at 1e-9; at 1e-6 and 1.37e-12 that slower build was cut off at my
  time limit, and the 31 passed on a build whose plants were switched off.
- My oracles, door sweeps, scaled poses, crossing-gap search, section
  streams and whole Booleans on both trees, and the plants above.
- Three gates and the tracker's lint.

Not run: the base's fast sets; the slow set beyond the unit's rows; the
crossing-nest search below a sine of 1e-8, and at 1e-6 and 1.37e-12; the
whole suite on each plant.

Only read: C3; the two kept charges; `Window::along_b`; the README
sections and the tracker rows.
