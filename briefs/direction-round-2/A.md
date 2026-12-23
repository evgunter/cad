# What a moved direction holds, and what a moved line's parameter is

Read at `df09918427`. `u` is one unit of roundoff, `2⁻⁵³`. "Point scalar" is `f64` and duals over it; "enclosure scalar" is `Interval` and duals and symbolic forms over it.

## Recommendation

**A stored direction means the unit vector along it, `v/|v|`. A motion moves it to the unit vector along its image. A line's parameter is arc length along that unit vector, so no motion changes it.** (likely)

- **At a point scalar** an operation whose arithmetic can add length (a motion's or a mirror's image, a swing in a frame's plane, a half turn) divides its result by its length, always. Nothing compares that length with anything, and no door returns it.
- **An operation that rounds nothing stores what it computed**: a negation, a permutation, and an image under a turn whose nine entries are each exactly 0 or ±1. A translation therefore keeps every direction's bits.
- **At an enclosure scalar** the image is kept as computed: it encloses the image of every unit vector the box stands for.
- **A bare vector becomes a direction only by being normalized** (`new`, `levered`, `squared`, `chord`). No door asks whether three numbers are already unit. Code that holds a direction passes the direction.
- **The factor goes, with everything that reads it.** Every curve kind keeps its parameter, its span, its chart images and its pcurve rows under a motion.

**Why.** This is the approved frame rule for one vector. `Interval` already reads a stored `f64` direction as `v/|v|` (`Real::enclose_unit`), so only `f64` lacks the statement. A rigid motion preserves arc length over the reals. A factor of `1 − 17u` is therefore no fact about the line, and today a rounding threshold decides whether a move restates rows, drops them or refuses.

**It should land with or after the parked unit that steps a motion toward its nearest rotation** (below, "The one real cost").

## Corrections to the brief

1. **PR 9031 does not build the frame rule that PR 9007 approved.** At this commit `held::Axes::kept` keeps a frame whose Gram entries are within `9u`, and `measured_frame` still poisons past `SQUARING_REACH`. The README sentence "takes one step… nothing measures" describes the parked unit `a-rigid-motion-is-made-by-a-construction-and-a-product-steps-to-its-nearest-rotation`. (sure)
2. **The factor mostly records the motion's error, not the direction's.** A stored rotation is off rigid by a few `u`. It scales the body's vertices and the raw image `M·v` alike, so today's line follows its vertices. Circles, radii and offsets never had this. (sure, measured)
3. **The list of readers is off.**
   - `carrier_at` has no caller in `crates`, `demos` or `tools`.
   - `curve_face/stretch.rs` and `boolean/stretch_reading.rs` are about a run along a span, another sense of the word.
   - `UnitVec3::half_turned` has no production caller.
   - `RigidMotion::swing` is a further door on the same measurement, and `measured_frame` reads `SQUARING_REACH`.
4. **None of this is text Ev ruled on, as far as I found.** The arc-length parameter and the factor came with PR 7349. The DESIGN clause "but for a stretched line's net rows" came with PR 9225, whose body calls it a rewording. Neither PR has a comment or review. The clone is shallow, so I read the PRs and did not trace every line with `git log -S`. (likely)

## What each promise is for

- **Unit length** makes `(p − o)·d` a distance, and a line's parameter a length in metres. Both need `|v| = 1` to rounding, which normalizing at every mint gives by construction: at most `2.4u` off over 2,000,000 images.
- **The keep** was there to preserve bits and to avoid restating the parameter. Two production readers compare directions bit for bit: `injective`'s `stated_parallel` and the path sweep's still step. The image is a function of the motion and the direction alone, and the image of `−v` was exactly minus the image of `v` in all 2,000,000 draws. So lines that share a direction still share it after a move.
- **The poison past `√ε`** catches a caller whose matrix or vector was not what it claimed. Types do that better: images take a `RigidMotion` or a `Reflection`, never a `Mat3`.

## What becomes of each door

| Door | Production uses | Becomes |
|---|---|---|
| `through_isometry` | 5 | `RigidMotion::turn` and the same act on `Reflection`; returns a direction only; no `Mat3` in the signature |
| `half_turned` | 0 | deleted |
| `swing` | 1 (`pole_form`) | kept, taking the angle as a `UnitVec2`, so an off-circle pair has no spelling |
| `checked` | 14 | deleted (next table) |
| `held` | 10 | deleted (next table) |
| `stated` | 12 | deleted: import normalizes |
| `measured`, `kept_or_squared`, `bracket_within_reach`, `SQUARING_REACH` | internal | deleted; the frame's read of `SQUARING_REACH` goes with the parked unit |

What breaks without `checked`, `held` and `stated`, by kind of caller:

| What the caller holds | Where | Without the door |
|---|---|---|
| A direction it unwrapped to a bare vector | `intersect` (cone axes, `section_circle`), `conic_arc`, `on_surface`, `cones`, `cylinders`, `battery::plane_normal`, `ring_path`, `containment`, `factored_crossing`, `snap` | nothing: pass the `UnitVec3` |
| A combination of one frame's axes | `ApexFan::ruling`, `pose` (spiric against plane), `trace::heading_in_body` | a direction of a frame's plane, from a `UnitVec2`; or normalized |
| The cross of two square units | `sphere_meridian`, `build`'s tube circle | an axis of the frame the pair makes |
| A computed vector or midpoints | `certify`, `singularity`, `injective::pose_frame` | normalized |
| A rigid map's image | `viewer::display::rigid_of` | goes with the matrix door (PR 9007, decision 2) |
| File data | `step-import` (`stated`) | normalized: a STEP `DIRECTION` is a ratio triple, so its length means nothing; the refusal "a line direction unit to rounding" goes |

At an enclosure scalar this is also sounder: `checked` keeps a point box around a rounded unit vector, which usually encloses no unit vector, and normalizing it encloses one.

**What goes with the factor:** `carrier_at`; the second value of `map_carrier_stretched`; `Pcurve::stretched`, `PcurveCache::stretched`, `RowStretch`, `Unstretched`; `NurbsCurve::knots_scaled` (no other production caller); `Mapped::dropped` and `Owed::Faces`; the factor argument of `EdgeCurve::carried`; and `TransformError::Unrestated` with its Python tag. Under a motion a move can then refuse only on a corrupt or scaffold body or the session box.

## Worked example

A body has an edge along `(0.6, 0.8, 0)`. It is turned 7° about `(1, 2, 3)`, again and again.

- **Today.** For 28 moves the image keeps its bits and shortens to `14.9u` under 1. At move 29 it passes the charge and is divided by `1 − 17u`. The edge's span and chart images are multiplied or divided by that number. A row held as a spline net is dropped and derived again, which can refuse. If the edge's description states a fitted image, the move refuses outright. Moves 1 to 28 do none of this.
- **Proposed.** All 29 moves do the same thing: the direction is unit to about `2u`, and the span, images and rows are untouched.

## The one real cost

The probe (`probe/`, output in `probe-output.txt`) follows 400 lines, each 1,000 m long, through chains of turns. It measures how far the line's stored end lands from its moved vertex, along the line. Entries are median / worst, in units of `1.1e-13 m`. The last column is a 500 m circle's radius against a moved point of it, so double it to compare per metre.

| Chain | Today | Proposed | Circle, either way |
|---|---|---|---|
| 1 turn, motion as stored now | 0.5 / 2.0 | 0.9 / 5.0 | 0.5 / 2.6 |
| 100 different turns, motion as stored now | 4.2 / 18 | 6.9 / 32 | 3.6 / 16 |
| 100 different turns, motion stepped | 4.2 / 22 | 3.7 / 16 | 2.1 / 8.7 |
| one turn 100 times, motion as stored now | 4.6 / 22 | 38 / 509 | 18 / 185 |
| one turn 100 times, motion stepped | 4.6 / 23 | 13 / 69 | 6.7 / 27 |

- Repeating one turn repeats its stretch, so the vertices walk away from every carrier that keeps its size. Today the line hides this and the circle does not. Proposed, both show it equally.
- The remedy is where the error is made, in the motion. The step cuts the repeated-turn miss about threefold. What is left (worst `7.6e-12 m` after 100 repeats at 1 km) is the filed row `a-long-chain-of-baked-moves-decides-true-parallels-apart`.
- Certificates are carried under a move and not asked again, so no move newly refuses from this. A later operation at an ε near the least one could. I ran no body through that. (unsure)

## The alternatives

- **B. Leave it as it is.** It tracks the vertices best on a repeated turn. It loses because it is what PR 8299 rules out: a written rounding bound decides what is stored, and a rounding-size number is combined into spans, knots and rates. One body's lines then follow its vertices while its arcs do not.
- **C. Always divide, and always hand the factor on.** No threshold. It loses because every general move then restates every line's rows, by a number that is 1 over the reals.
- **D. Store the image as computed, with no normalizing.** Simplest, and the meaning `v/|v|` survives. It loses because the length drifts without bound: `522u` worst after 100 repeats and `4877u` after 1,000. Distances read off it, and the arc-length parameter, are then wrong by that much.
- **E. A line holds any nonzero vector, and its parameter is not arc length.** The strongest rival: a moved line follows its vertices exactly, and nothing is normalized. It loses for three reasons. One line gets as many parameters as it has constructions. Every reader must carry the speed `|d|`, which PR 7349 removed. And plane normals and axes still need this answer. It would gain only what circles cannot have.
- **F. Keep the bits where an exactly computed defect is within a few `u`** (what frames do at this commit). It loses to "Float rounding": a count of roundoffs standing for a computation's error is an estimate, which no site holds.
- **G. Use the frame's step, `v − ½v(v·v − 1)`, in place of the division.** Equally right, and slightly tighter (`1.7u` against `2.4u`). I prefer the division: for one vector it is the exact projection, and the kernel already has it as its one normalizer. A frame steps because its exact projection has no such short form.

The recommendation is easy to reverse: it stores no new kind of data.

## Text to change

- `crates/geom-core/README.md`, "Float rounding", a bullet after "A stored frame": *"**A stored direction.** A direction means the unit vector along the numbers it stores: at `f64` a reader reads them as that vector, and at `Interval` the direction is the enclosure of it. An operation whose arithmetic can add length normalizes its result, one that rounds nothing stores what it computed, and at an enclosure scalar an image is kept as computed. Nothing measures how far a stored direction is from unit, and no door asks it of three numbers. A line's parameter is arc length along its direction, so a rigid motion changes no curve's parameter."* This binds later work, so it is Ev's.
- `docs/DESIGN.md`, the row "A body's at-rest validity": back to "a move carries every row under a motion, and re-derives every row under a reflection".

## Confidence

- The meaning, and that a motion leaves the parameter alone: sure.
- Normalizing every image over the alternatives: likely. E is the one I would hear argued.
- That each `checked`, `held` and `stated` caller can do without: likely; I read most of the call sites and compiled none of the changes.
- That it should follow the motion step: sure on the numbers, likely on the ordering.

## For the orchestrator

- **Assumed:** the parked motion unit lands as its row describes.
- **A gap in that unit.** Its list of mints that step leaves out the rotations themselves (`rotation`, `rotation_by`, `rotation_about_axis`). Their arithmetic can add stretch, so the approved sentence covers them, and they are what the repeated-turn rows measure. `Reflection` stores a bare `Affine3` with the same exposure; I did not measure it.
- **Same rule, one type over:** `UnitVec2::turned_by` and `reflected_across` form products and never normalize, so a chain of them drifts. It belongs in this unit or a row beside it. I filed nothing.
- **Round trips.** Normalizing an already normalized direction kept its bits in 94% of draws, so a STEP round trip will move the last place of some line directions, as it already does for frames (`a-step-round-trip-re-squares-every-placement-…`).
- **Tests that lose their subject:** `a_jogged_stated_general_image_is_restated`, `a_jogged_shared_row_line_is_restated`, `a_scaled_knot_vector_keeps_its_curve`, `a_rotation_squares_a_line_direction_how_often`.
- **Not run:** any suite, any body-level probe, and the existing `a_rotation_squares…` measurement (PR 9225 quotes its result: no single rotation squares a direction, and the median chain first does at step 78).
