# Review of PR 10439 at 42ae4ebb1

**Verdict: NOT-MERGEABLE-AS-IS.** One MAJOR: some inputs that main refuses now
build a body that crosses itself and passes tier 3, at `f64` and at `Interval`.
The rest holds up well. Wherever the PR and main both build, the bodies agree.

Probes: `crates/sweep/tests/probe_10439.rs` (its own test target). Mutants:
`mutant.patch`, on `shell.rs`, chosen by the env variables `PD` (depth: zero, t,
half, min, ends) and `PC` (clearance: da, zero, 2t). "Main" is a real build of
the merge base 3310c470c, not a mutant.

## MAJOR

**M1. The crossing gates read the cavity before the lift, so two kept walls
that meet between the opened face's depth and the opened face build a
self-crossing body.** `shell_open_at`, `moved_walls_cross`, `cavity_embedded`,
`lift` in `crates/topo/src/shell.rs`. DEMONSTRATED, sure.

Where a kept wall leans in, the opened face goes in by `d = t·sin a`. Both gates
then ask about the cavity as it stands at depth `d`. `lift` extends the walls
over the last `d`, and nothing asks again whether they cross there.

- *Planar.* An 80 × 40 × 3 mm plate with a notch in each long side, 20 mm wide.
  The notch backs lean in by 30° and leave a neck 3 mm wide at the mouth.
  Opened at the top:

  | t (mm) | half-width of the hollow's neck at the mouth | main | this PR |
  |---|---|---|---|
  | 1.2 | +0.114 | right body | the same body |
  | 1.4 | −0.117 | wrong body | the same wrong body |
  | 1.55 | −0.290 | refuses `WallClearance` | **wrong body, tier 3 `Ok`** |
  | 1.6 | −0.348 | refuses `WallClearance` | **wrong body, tier 3 `Ok`** |
  | 1.7 | −0.463 | refuses `WallClearance` | **wrong body, tier 3 `Ok`** |

  At t = 1.6 the finished rim has corners (±11.6, −0.3475) and (±11.6, +0.3475)
  on the wrong sides of each other. The volume is 4.71877e-6 against 4.71392e-6
  m³. Leans of 10° and 45° do the same, and so do tolerances of 1e-6 and 1e-12.
- *Curved, and at `Interval` too.* A ring with meridian (10,0) (30,0) (23,6)
  (17,6) mm, opened at the top. The two moved cones meet at z = 4.49 mm for
  t = 3.1. Main refuses 3.1 (and 3.4 at `Interval`). This PR builds them, tier 3
  `Ok`, in both lanes. The shell weighs 9.8541e-6 m³, **more than the solid it
  was hollowed from** (40π·78 mm³ = 9.8018e-6). `Interval` is the lane whose
  cavity gate is meant to catch this.

The hole is on main too (t = 1.4 above; the ring from t = 2). It blocks because
this PR admits new inputs to it. `2t` used to refuse them by accident, and the PR
body says "Two faces that stay are held to `2t` as before" and "No other gate
changes". The new rows cannot see it: their trays have no neck.

Evidence on the cause: with the depth forced to 0 (`PD=zero`), every planar case
above refuses `OffsetsCross`, with the right overlap. The ring refuses at
`Interval` from t = 2 (`RingOutsideOuter`). So the gates are sound on the body
they are given, and are given the wrong one.

## MINOR

**m1. The void door is told "strictly inside" of a cavity that touches.**
`shell_open_at`, the evidence block ("Every face above minted ... That IS the
strict-inside claim"); module docs, "The opened arm", step 1 ("the evidence
handed to the void door is the strict one, before anything is opened").
`VoidContainment::Carried` in `boolean/voids.rs` says `Zero` (touching) refuses.
A held face's counterpart lies ON the operand's face, and `Sign::Positive` is
passed for it. No wrong result found, as the glue follows at once. But a
documented precondition of another door is now broken silently, and two texts say
it holds. BY-INSPECTION, sure.

**m2. A lean in the band refuses good trays, with a false sentence.**
`opening_depths`, the `Err(_) => Some(thickness)` arm. Its comment says "any
deeper distance serves as well". It does not once the floor passes half the
depth. A 3 mm tray whose walls lean so that `t·sin a` lies between about 1 and
10 ε refuses at t = 1.6 and 2.5: "the walls between them need 0.0032 m". One
wall stands there, and it needs 0.0016. `PD=zero` builds the same trays to their
closed form (error 1e-16). At the default ε this is a sliver of angles. At 1e-6
it is drafts of about 0.04° to 0.4° at t = 1.6 mm. Main refuses them too.
DEMONSTRATED, sure.

**m3. The reason given for the depth is false, and depth 0 does better.**
`opening_depths`' doc: "It is chosen so that the closed cavity exists wherever
the walls do." In 4800 random sections, 95 that have a closed-form body refuse
at the author's depth. Forced to 0, 59 of those build, all right, and none is
lost. Also refused by the PR and right at 0: a narrowing 3 mm disc at t = 2, 2.5
and 2.9; half a cone opened at its flat side; a box with a mouth sloped 5° at
2.4 to 2.6 mm; a slanted mouth on a widening cone at 5 mm. In the shell suites
two rows go red at 0: the tangent dome, and the tray row, which pins the
refusal. The body lists the tray that narrows as refused, so that much is
reported. Refusing where the square end will have no room may be meant, but the
doc does not give that as the reason. DEMONSTRATED, sure.

**m4. The middle reading and mixed boundaries are not tested.** `PD=ends`
passes all 327 shell rows of `sweep` and `topo`, slow ones included. No row
opens a slanted mouth on a cylinder or cone, the case the middle is read for.
DEMONSTRATED, sure.

## NOTE

- **n1.** `ShellError::WallClearance`'s variant doc still says "across material
  thinner than `2t`". Its `needed` field was updated and the sentence was not.
  Sure.
- **n2.** A ball-shaped void (radius 5 mm, 3 mm under the opened top) at t = 3.1
  and 4 mm builds at `f64`, its thickened skin standing up to 1 mm out through
  the mouth, outside `B`. A box-shaped void at the same gap refuses. Main does
  the same: this is the documented curved residue. Likely worth a tracker row.
- **n3.** A cone under a flat opened top (apex at 8 of 11 mm) builds a crossing
  body at t = 2.9 to 4 at `f64`, on main and here. `Interval` refuses it at 2.9
  and 3.0. The documented residue again.
- **n4.** At 3 mm less 1e-8 m the refusal is "undecided", and it says to
  "tighten the tolerance below 9.999e-10 m". True, but no use to someone asking
  for a zero floor. Pre-existing wording. Unsure.
- **n5.** At 3 mm less 1e-9 the sentence reads "across 0.003 m of material and
  the walls ... need 0.002999999 m, so no room is left". By its own numbers
  there is room. Sure of the text, unsure that it matters.

## The claims

1. **Depth is a free choice: held for bodies that are right, fell as stated.**
   Depths 0, the author's, halfway and t: every pair that built agreed (volume
   to 1e-8, same entity counts), about 550 inputs in the first sweep and 2465
   random ones at 0. Exception: for a lean in the band the volumes differ by up
   to 8e-9 relative, within ε. But the depth decides whether a crossing is
   *seen* (M1), so a depth that builds and one that refuses can differ by a
   wrong body.
2. **The deepest place missed: held.** Slanted mouths on cylinders and on
   narrowing and widening cones (10°, 30°, 50°, two azimuths, one closed edge),
   concave outlines and annular mouths. A depth that was too small never gave a
   wrong body. Too large a one costs a refusal.
3. **`d_a + d_b` is a true bound: held** for the pairs the gate reads, by the
   argument in the code, checked, and by 4800 sections with no wrong body.
   **"Two kept faces that would cross always refuse": fell** (M1). Stepped
   floors, tees, flanges with flat and tilted undersides, tilted mouths and box
   voids (top, ceiling and both opened) all matched their closed forms or
   refused rightly.
4. **Thickness near the depth: held.** 1e-6 below builds. 1e-8 to 2e-9 refuses
   as undecided. 1e-9 and closer, and at the depth or past it, refuses
   `WallClearance`. No wrong body. For the wording see n4 and n5.
5. **A spline opening: held as far as reached.** A box under a spline cap, flat,
   raised 0.01 and raised 0.1: opened at the cap it always stops at
   `VolumeUncomputable` (or at the clearance gate), so nothing wrong gets out.
   Opened at its foot it now builds at 0.6 and 0.9 under a flat cap, with the
   right volume (3.744, 3.996). NOT reached: a spline dome over leaning walls. By
   inspection it meets the same volume refusal.
6. **In-band by t: no wrong body** at `f64` for 1e-6, 1e-9 and 1e-12, but wrong
   refusals (m2). NOT run at `Interval`.
7. **Several openings, and main's openings: held.** 196 of my shaped inputs and
   2413 random ones build on both, with equal bodies. None builds on main and
   refuses here. Opposite faces, a void's ceiling, and the outer top with a
   void's ceiling were probed. Adjacent faces and all-but-one refuse. Different
   solids of one body: only through the existing `shell8` rows.
8. **The changed rows: held.** None guarded a wrong answer that I could find.
   The spline-cap row still tells the depth apart (red under `PD=t`).

Mutants, over 327 shell rows of `sweep` and `topo`, slow ones included (all green
unmutated):

| mutant | red rows |
|---|---|
| depth always 0 | 2: the tray row; `opening_a_tangent_dome_refuses_two_equidistant_roots` |
| depth always t | 4: tray, block at any side, tube; the spline-capped box |
| minimum for maximum | 1: the tray row |
| only the ends | **0** |
| clearance `d_a` only | 14: tray, two kept faces, and 12 older rows |
| clearance 0 | 15 |
| clearance `2t` | 3: tray, block at any side, tube |

Under the `ci` profile, which leaves the slow rows out, depth `t` and clearance
`2t` are green. Four of the five new rows are in the slow list, so a later change
to `shell.rs` alone would undo this fix with a green gate until the nightly.

## Deviations from the PR and its rows

- Silent: M1's newly admitted inputs, against "No other gate changes".
- Silent: m1.
- Reported: narrowing trays, adjacent openings, the shallow rounded tray. The
  rounded tray and the large-cup table were not re-measured.

## Rubric

- Idiom and structure: **4**. `lift` is a clean extraction, and one closure
  gives both the gate and the moves their depth.
- Test quality: **3**. Closed forms throughout and volumes that can go red, but
  no slanted mouth, no neck, and nothing that kills the `ends` mutant.
- Doc and comment honesty: **3**. The README and the audit row are kept in step.
  Three sentences are false: m1's, m2's and m3's.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q6 only for the closed row. Q8 on `shell.rs`.

The ones that matter most are marked **\***.

- **\*** Q4, `shell_open_at` and the module docs: "strict-inside" is the premise
  this PR retires, and its two statements stayed (m1). The class is "text that
  assumes every face moved". I would also look at the `shell_open_at` comment on
  why the two readings of `offset_door` answer alike. Sure.
- **\*** Q7, `opening_depths`: the function computes a depth that the walls do
  not need, and a lift then undoes it. "Stay put, unless the face runs smoothly
  into a neighbour" would say the same thing with less, and would put the gates
  on the finished walls. Likely.
- **\*** Q2, the in-band arm: the comment argues that the fallback is harmless,
  and it is the harmful branch (m2). Sure.
- Q7, `Vec<(Vec<FaceKey>, Option<T>)>`: `None` means "did not move", an unlisted
  face means "a wall", and `depth_of` folds the two back into a number. A small
  named type would carry it. The lookup is a linear scan inside the pair loop of
  `wall_clearance`. Likely.
- Q3, the tray row: `need` is a range because "a round is read at places on its
  edge, not at its deepest", so the test follows the implementation's sampling
  instead of a contract. Likely.
- Q3, `opens`: it stands down on `VertexDisagreement` below ε = 1e-9 for every
  caller, the upright and sharp ones included, where that refusal would be a
  regression. Likely.
- Q1, `Tray::within` in the new test and `frustum_wedge_cavity` in
  `common/oracles.rs` both hold closed forms of an inset frustum. Different
  shapes, so perhaps fine. Unsure.
- Q2, `described` in `shell8_common.rs` rewrites `Debug` text by replacing key
  strings. It works while no key's text is a prefix of another's. Unsure.
- Q5, layout: one line of the module docs, one in `wall_clearance` and the one
  before `loop_rekeyed` run far past the comment width. Sure, trivial.

## What ran

- The PR's five new rows, green. The probe target on this head with the
  switches, and on main. The shell rows under nine settings, twice (`ci` and
  default profiles).
- Seeds 1 to 5 of the random sections: 450 and 4 × 1200 thicknesses.
- References: closed forms (shoelace on an inset polygon, Pappus, the neck's
  integral), and a plan-grid integral for slanted mouths, good to 0.4 %.
- `verbs_cylsph_opening::a_ball_scraping_the_wall_refuses_at_the_section_pass`
  (a slow row) is red on this head, run alone, and equally red on the merge base:
  "the oval is interior", at line 429. Not this PR's. It wants a tracker row if
  it has none.
- Splines raised by 0.1 at the foot, and lofts and the elbow, hit my time limit.
- Not run: clippy, `run-gates.sh`, `editor-core`, `step-import`, the demos.
- A prism whose walls are sketch arcs, cut on a slant, refuses
  `CarrierLaneUnsupported` for any depth, so those probes say nothing.

Start 07:23 UTC, end 08:33 UTC, 2026-12-24. Tokens from the transcript, just
before this report was written, each message id once: input 44, output 52 383,
cache write 275 559, cache read 4 950 064.
