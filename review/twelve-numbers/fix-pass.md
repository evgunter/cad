# Review of the fix pass: no door takes twelve numbers as a rigid motion

Frozen head `2cc805c817fb7039677e47fb26163641c2121831`, read against
`d1e106ee62` (the head of `report.md`) and main at `4e3bb727fd0`.

## VERDICT: APPROVE-WITH-FIXES

Both MAJORs are cured, and the case that showed each one was run again on
this head. The new refusal does what it says and takes nothing that it
should not. No new MAJOR. What has to land before the merge is the mesh
digest (N1, red on this head and known to the implementer) and one
sentence of the body (N2).

## The first findings

| # | Rank | Became | How I know |
|---|---|---|---|
| 1 | MAJOR | cured | ran it: `inf`, `-inf` and `nan` in each of `origin`, `axis`, `reference` of a saved frame is said once and not placed (`a_saved_frame_that_is_not_finite_is_said`, my row A, with the 10 rows beside it) |
| 2 | MAJOR | cured for numbers printed in full; decided otherwise below that, see N2 | ran it: 40 drawn axes × `k` in 1, 2, 3, −1, 0.1, a cylinder placed by an `ITEM_DEFINED_TRANSFORMATION`. At 17 and at 16 digits, 400 of 400 refuse as `MalformedRecord` on `#9003` |
| 3 | MINOR | cured | the body gives the numbers |
| 4 | MINOR | argued down, filed | `work/msolve/seated-picks-an-orientation-by-its-last-place-where-a-half-turn-ties.md` says what I found |
| 5 | MINOR | cured in part | the parked row is closed and the four rows I named are re-worded or closed. One more open row of that class still says that a snap is recorded "as `NormalizationKind::PlacementReMinted`" by `report_placement`, and names a test file that is renamed: `work/onehome/a-step-placement-within-its-files-input-tolerance-of-the-identity-is-dropped.md:36`. And `work/onehome/the-python-frame-constructors-feed-no-api-that-admits-a-frame.md:13` says that each constructor builds an `editor_core::Frame` |
| 6 | MINOR | cured | `StructureNormalization`'s docs state the exception and `normalizations` points at it |
| 7 | MINOR | cured | "Rows restated" lists them |
| 8 | NOTE | cured in part | cured at `f64`: over 34,500 admitted matrices a band the worst is 1.8 u at ε 1e-6 and 2.6 u at 0.05, where one step left 11,229 u at 1e-6. Not at an enclosure, see N5 |
| 9 | NOTE | cured | "so it moves nothing" is true of an old entry beside a new one |
| 10 | NOTE | cured in part | `drawn_alike`, which groups what is drawn, folds the zeros' signs. `BodiesView`, `PreviewedCopy` and `take_space_frame` still compare bits, which can cost one more redraw and misplaces nothing (read) |
| 11 | NOTE | not addressed | `pickindex.rs:4445`. Finding 1's cure takes away the only way to it that I had inside the box, so I let it go |

Style items: 1, 2 (filed in VSEAM), 3, 4, 5, 6, 12 and 13 are cured. 7
(`ComputingTwist::at`), 8 (two suite doors from twelve numbers), 9
(`motion_err`), 10 and 11 are as they were. 7 is test builds only; the
rest are taste.

## New findings

### N1. MINOR (DEMONSTRATED for the pose, reported for the digest): the washer's digest was put back wrongly, and the settled door is not a reason for it

`crates/mesh/tests/route_rows.rs`,
`an_obliquely_placed_washer_meshes_to_its_pinned_bytes`, and the body's
"Checked". The coordinator reports the row red on this head
(`0xa6d9_ed5d_854d_1e51`). My own numbers on the pose agree: the settled
door stores exactly what one step stored, and both differ from the columns
that main keeps in six entries of nine.

```
washer: ulps settled - given    [-1, -2, -1, 1, 0, -1, 0, 1, 0]
washer: ulps settled - one step [ 0,  0,  0, 0, 0,  0, 0, 0, 0]
```

So the re-pin at `d1e106ee62` was right for this pose, and the pose is why
it moved. Any other row whose constant was touched on the settled door's
account wants the same check; this is the only one I found. Confidence:
sure.

### N2. MINOR (DEMONSTRATED): "a file that prints few digits" is a file that prints 15 or fewer

The PR body, "A new refusal", and the same words in the closed row. The
decision that such a pair states two directions is taken, and I do not
argue it. The account of it is too narrow: its example is six digits, and
the change happens between 16 digits and 15, which is what a writer that
prints `%.15g` gives. Placed, of 40 drawn axes a cell, none with a report:

| digits | ×1 | ×−1 | ×2 | ×3 | ×0.1 |
|---|---|---|---|---|---|
| 17, 16 | 0 | 0 | 0 | 0 | 0 |
| 15 | 0 | 0 | 39 | 37 | 7 |
| 14 | 0 | 0 | 39 | 40 | 1 |
| 10 | 0 | 0 | 38 | 40 | 0 |
| 5 | 0 | 0 | 36 | 40 | 0 |

At 15 digits the pair stands about 1e-15 rad apart, and the roll is the
print's last place. The body should give the number of digits, since it is
what whoever approves the choice would weigh. Confidence: sure.

### N3. NOTE (DEMONSTRATED): an enclosure can admit a pair that `f64` refuses

`crates/geom-core/src/linalg/rigid_motion.rs`, `along_as_stored`. It
answers `false` at a box, whose own residual decides. That residual reads
the pair as exact numbers, where `f64` now opens each to its neighbours,
so the two lanes can part with a definite answer each way. Of 1,000,000
pairs drawn about 3e-17 to 3e-15 rad off parallel, `f64` refuses 578,841 at the least
band, and `Interval` admits 320 of those (the rest escalate or refuse).
Of 500,000 pairs parallel in intent `Interval` admits none. `Dual<Interval>`
and `Sym<Interval>` answered exactly as `Interval` did in 12,000 draws a
class, and `Dual` and `Sym<f64>` as `f64` did. Before
this change I would expect no such parting, since `f64` admitted nearly all
of them. I know of no caller that makes such a pair at a box. The function's
doc could say it. Confidence: sure of the numbers.

### N4. NOTE (DEMONSTRATED): parallel pairs with a component under the format are still admitted

The same function's doc, "a multiple of `a` rounded once a component is
always found, and so is one of the vector that `a` was normalized from".
Of 12,000,000 drawn parallel pairs (both sizes from 1e-320 to 1e307, with
components down to 1e-300 of the largest, zeros, and one-digit axes)
14,283 are admitted, and in every one some component of the pair
is subnormal or underflowed to zero, as
`(1.4e-100, -7.2e-100, 0)` against `(1.5e111, -8.0e111, -1.8e-188)`. The
kept axis is the normalized one, so the neighbour of its zero is 5e-324 of
a unit vector, where the raw axis lost up to 5e-324 of 1e-100. No file
prints such a pair in earnest. "Always" wants "where nothing underflows".
Confidence: sure.

### N5. NOTE (DEMONSTRATED): at a box scalar the suites' door still keeps the numbers it was given

`crates/geom-core/src/test_support.rs`, `try_rigid_at`. At `Interval` the
step stores what was computed, and `settled` measures nothing wider than a
point and returns. So a point-box matrix with a column 0.45 ε off unit is
stored 3.2e-10 off at ε 1e-9 and 3.2e-7 off at 1e-6, its boxes one point
wide, and it encloses no rotation. The doc's "what is stored is the
rotation nearest the columns" and "rigid however far inside the band"
hold at `f64` alone, and the new row asks `f64` alone. So a suite can still
build a pose that production cannot hold, at a box, where it hands in a
matrix off rigid. Main's door does the same. Confidence: sure.

### N6. NOTE (by reading): an origin refuses as a direction with no length

`crates/editor-core/src/eval/wire.rs`, `frame_axes`. An origin that is not
finite carries `UnitVec3Error::NonFiniteLength`, so a node reads "the frame
origin has no finite length (a component overflows the norm or is not a
number)". A point has no length. Only a carried frame whose origin
overflows reaches it. `OrthonormalizeError`'s own words are right.
Confidence: likely.

## The questions

- **2, the origin.** I found no path to a stored motion whose origin is no
  finite number. *Layout*: refused, run. *STEP*: every number is asked
  finite as parsed and again once its unit scaled it (`in_kernel_units`,
  read); `1.0E400` refuses at its token, and origins of 1e308 and 1.7e308
  refuse at the session box (run). *Python*: `translation` and the two
  written poses go through motion doors that ask, and `point_at` refuses
  first at the aim's length (read). *Document*: literals are asked finite
  when made and when a file is loaded, and what overflows in a pose meets
  `translation`, `standing_at`, `compose` or `gram_schmidt` (read). The
  mints that ask nothing (`with_origin`, `squared…`, `axes_xy`) serve
  `sweep`'s carriers, `step-import`'s snapped spheres and test code; a
  carrier past the format there meets the body's gate (read).
- **3a stands.** 48,000,000 pairs over six kinds of axis, five sizes, four
  doors and four bands (the least, 1.37e-12, 1e-9 and 1e-6), old against new. The farthest from parallel that is
  newly refused is **6.6e-16 rad**, under the body's 2⁻⁵⁰ (8.9e-16).
  Nothing past 1e-15 changed. No pair that main refused is now admitted, by
  any door. At unit size nothing at all changes at the three ε.
- **3b stands** but for N4. Old against new, the old door admitted up to 79%
  of a class, the new none.
- **3c.** `on_surface::circle` taken as the implementer's claim. *A
  conic*: the largest computed sine of any newly refused pair is 8.0e-16,
  and `conic_frame` refuses below `Band::rounding`, 1.8e-15, with the same
  error, so nothing changes for it (arithmetic run, code read). *A
  spiric*: its axis and reference are decided square just before; only a
  reference shorter than about ε/(R + r) and along the axis passes that,
  and it is better refused (read). *STEP's callers* (`decided_frame`, the
  recognized plane and circle, `snapped_frame`, `line_frame`,
  `unit_line_direction`): each reference is square to its axis or a
  coordinate axis well off it by construction (read), and `step-import`'s
  fast set passes. *At the run's band* no caller loses a pair: a part of
  6.6e-16 across the box's diagonal is 2.3e-12 m, under every escalation
  threshold, so it was never admitted.
- **3d** see N3.
- **4.** It ends: it goes on only while the float `1 + d` falls, and those
  are finitely many. Slowest seen 0.12 ms, at any band up to 0.05. For what
  it can still build, N5.
- **5.** The merge is right, by reading. `report_identity_snap` is main's
  `report_placement` over the variant that is left: once a pair, the
  greatest of its readings. Main's row for that is carried over; I did
  not run it. `placement_motion` is read in each representation's own unit, as
  main's was. The tool's pose in `emit_crossing_sense_at_a_tie.rs` is spin,
  then tilt, then bearing, then up 0.5 m, the order and the place main
  writes out by hand, stepped at each product. The rename from
  `unasked_ends` to `structure_ends` in `along_as_stored` only adds a
  question (is the box certified), and boxes of finite products are.
- **6.** N1.

## Style

1. `rigid_motion.rs`, `along_as_stored` (likely): two nested closures are
   both named `open`, one for a vector and one for a number.
2. `rigid_motion.rs`, `a_reference_just_off_its_axis_states_a_frame`
   (sure): "off a world axis by any part the format holds beside it". A
   part of 1e-163 and below refuses `UnderflowedLength`, on both trees.
   "Down to 1e-160" is what holds.
3. `rigid_motion.rs`, `from_aim_and_reference` and `gram_schmidt` (likely):
   their "Evaluation order (fixed, D9)" still says that the computed
   residual is what is decided. Only the private `residual` says that a
   reference along the axis is decided as zero.
4. `editor-core/src/eval/wire.rs`, `DirectionRefusal::role` (sure): "Which
   vector refused, … 'frame x axis', 'frame y axis'"; there is a third
   role now, and it is no vector.
5. `step-import/src/lib.rs:709` (sure): a line left at two words by the
   edit above it.
6. `step-import/src/lib.rs`, `PlacementSnappedToIdentity::moved_by`
   (unsure): it does not say that a pair read in two units reports the
   farther, which only the private function says.

## Run

- The layout rows (11) and `step-import`'s fast set (445 passed; one slow
  row not run) on this head, and `work.py lint`.
- My own: the 1,200 parallel placements and 3 far origins through
  `import_step`; the 12,000,000 parallel and 48,000,000 off-parallel pairs
  through both trees' `geom-core`; 1,500,000 pairs at `f64` against
  `Interval`, 72,000 cells over all six scalars; 240,000 matrices through the suites' door; the
  washer's pose.

Only read: the merge's resolutions, the Python binding, the document's
doors, the kernel's callers, the words. Not run: the digest row itself,
anything of `editor-core`, any slow set, and the cost figure.
