# Review: no door takes twelve numbers as a rigid motion

Frozen head `d1e106ee62474ea5cf2698d47ec0c99663d607a4`, base
`9c72a6fbaf011a4cc039e7c08ac2934bdfd4cbfc`.

## VERDICT: APPROVE-WITH-FIXES

The construction is right: no shipped path takes twelve numbers, the
layout settles at its first load, and STEP's frames are main's bit for
bit. Two inputs that main refused or reported are now placed in silence
(findings 1 and 2). Both are small fixes, and both should land before the
merge.

## Findings

### 1. MAJOR (DEMONSTRATED): a saved frame whose origin is not finite is placed, and nothing is said

`crates/viewer/src/layout.rs`, `saved_frame`, and
`crates/geom-core/src/linalg/rigid_motion.rs`,
`RigidMotion::from_stated_directions`.

TOML spells `inf` and `nan` as floats and `floats()` takes them.
`from_stated_directions` decides its two directions and never asks its
origin, and nothing after it does (`DisplayState::restore` inserts the
frame). So the body is drawn at no place, the open reports nothing, and
the next save writes the `inf` back. The base refused the entry by name.
It also breaks the type's own statement ("The origin and every entry are
finite numbers: each mint asks it exactly at every scalar", module docs,
"What the witness means, at every scalar"), which every reader of a motion may lean on.
Confidence: sure.

Probe (row A below), `cargo test -p viewer --test all -- zz_review`:

```
head  origin = [inf, 0.0, 0.0]: skipped []  said []  held Some(origin x: inf)
      saved again: "origin = [inf, 0.0, 0.0]"
head  origin = [0.0, nan, 0.0]: skipped []  said []  held Some(origin y: NaN)
head  origin = [0.0, 0.0, -inf]: skipped []  said []  held Some(origin z: -inf)
base  translation = [inf, 0.0, 0.0]: said ["layout: saved frame 1 is not read (the
      frame carries a coordinate that is not a finite number, or too large to
      square), so what it moved is drawn at the identity"]  held None
base  translation = [0.0, nan, 0.0]: the same sentence, held None
```

A non-finite `axis` or `reference` is refused by name. An origin of
`1e308` is placed in silence on both trees, so that is not this diff's.

### 2. MAJOR (DEMONSTRATED): a STEP placement whose reference lies along its axis is placed at a roll drawn from rounding, and the report main gave is gone

`crates/step-import/src/entities.rs`, `placement_motion`.

The door's contract is that "a parallel pair states no frame" and
refuses. It refuses only where the axis's normalization is exact, as for
`(0, 0, 1)`, the one axis that
`a_placement_whose_reference_lies_along_its_axis_refuses` tries. For a
drawn axis the reference's part square to it is its own rounding, which
the least band reads as a length, and the body stands at whatever roll
that rounding gives. That admission is main's, and is the parked row
`a-reference-along-its-axis-is-admitted-at-the-least-band-by-its-own-rounding`.
What is new is that main reported each of them with `moved_by` about
1,732 m, and head reports nothing. The PR body discloses "a reference
that leans off square is built with no report", which is right for a
reference that leans; a parallel one has no meaning to build, and
`[import]` asks that data no description satisfies refuses, and
`[loud-failure]` that nothing is absorbed. The parked row also relies on
the report that this unit removes, and is blocked on this unit alone.
Confidence: sure of the behaviour, likely on the rank.

Probe, 60 drawn axes `a` with the reference `k·a`, `k` in 1, 2, 3, -1,
0.1, printed at 16, 14 and 5 digits, a cylinder placed by an
`ITEM_DEFINED_TRANSFORMATION`:

```
base  PARALLEL admitted 43 of 60, of them reported 43
head  PARALLEL admitted 43 of 60, of them reported 0
base  parallel1 k=2 digits=14  [remint#9002:1.7320508075688756e3]
head  parallel1 k=2 digits=14  []  placed, u = (0.6625, 0.6347, -0.3978)
```

### 3. MINOR: the editor's written poses and the solver's turns are not main's bit for bit, and the body does not say so

`editor_core::rotate_then_translate`, `mate::turn_onto`, and by reading
`mate::seat::seat_after` and the viewer's `scene::composed`,
`PickTarget::drawn` and `PreviewedCopy::carry`. Each was a plain product
or a bare Rodrigues matrix, and is a stepped motion now. Over 60,000 draws
51,056 written poses and 29,664 turns differ from the base, by at most
7.8e-16 and 6.7e-16 an entry. That is an improvement and harms nothing
that I found. The body claims bit for bit under STEP only, and is silent
on these, so a reader of a changed Python `Frame.columns` finds no word
of it. Confidence: sure for the two measured, by reading for the rest.

### 4. MINOR: `seated` answers another orientation where two are equally near

`crates/editor-core/src/mate/seat.rs`, `seated`. In 43 of 60,000 drawn
seats, 42 of them turning a direction onto its opposite, the orientation
written differs from the base's, each time by its inverse: `x: +y, z: +x` against `x: +z, z: +y`. The turn
there is a half turn, whose matrix is symmetric, so an orientation and
its inverse score the same over the reals and the last place picks.
`Orientation::nearest` promises the first of equals, which neither tree
keeps where the tie is only a tie over the reals. No wrong seat follows
that I found. Confidence: sure.

### 5. MINOR: the tracker row that waited on this unit is left as it was

`work/oneround/a-reference-along-its-axis-is-admitted-at-the-least-band-by-its-own-rounding.md`
is `parked`, blocked on this unit, and describes the danger as reported
(`PlacementReMinted`, `check_rigid`). After the merge its one mitigation
is gone and it is due. With finding 2 fixed here it closes; otherwise it
wants re-ranking. Open rows that also still name removed things:
`work/importgate/the-move-ledger-wants-its-own-row-type.md:19`,
`work/onehome/chain-turns-projects-a-matrix-that-is-no-rotation-silently.md:21`
(it proposes `check_rigid` as the repair),
`work/sym/products-of-door-admitted-frames-are-not-re-decided.md:18` and
`work/msolve/the-mate-solve-s-representatives-and-inverses-mint-the-rigid-motion.md:35`.
Confidence: sure.

### 6. MINOR: the move ledger's docs promise what it no longer keeps

`crates/step-import/src/lib.rs:685` ("or moved beyond rounding, said as
data, never silently") and `:926` ("one record per file entity
interpretation moved beyond rounding or re-minted"). A placement whose
reference leans 60° is built with no record, by this unit's decision.
The sentences want the exception. Confidence: sure.

### 7. MINOR: a plane's round trip is held to less, and the body does not list the row

`crates/profile/tests/sketch_plane.rs`. The `Interval` round trip asked
for every bit and now compares as numbers, and the `Dual64` one compares
with the suites' door's own `f64` answer instead of with the plane. The
premise (a door that keeps what it is given) went with the door;
`geom_core::test_support::stated` holds the bits at `f64`. Not in "Rows
restated", and neither are the two step-import rows
(`a_step_placement_is_built_by_its_axes`,
`the_interpretation_layer_reads_the_file_at_its_band`) or
`bool3_torus_doors`'s pose. Confidence: sure.

### 8. NOTE (by arithmetic): the suites' door stores no rotation at a coarse ε

`crates/geom-core/src/test_support.rs`, `try_rigid_at`. Its doc says that
"the motion is rigid however far inside the band the numbers stood". It
takes one step, which leaves the square of the defect. At the default ε
that is nothing; at 1e-6 a column 0.45 ε off unit is stored
2,736 u off its rotation, by the step's own formula, where the mint
invariant is 4 u. So a suite run at ε 1e-6 can build a pose that production cannot hold. The base's door was worse
there (it kept the numbers as given), so this is a claim to correct, or a
loop to add. Confidence: sure.

### 9. NOTE: an old entry beside a new one says that its space is drawn at the identity, and it is not

`crates/viewer/src/layout.rs`, `Skipped::Frame`. A file with an old
`columns` entry and a new entry for one space places the new one and says
of the old "so what it moved is drawn at the identity". Reported, and
nothing is misplaced; the sentence is false in that case. Confidence:
sure (demonstrated).

### 10. NOTE: `-0` and `0` are two display frames now

`crates/viewer/src/display.rs`, `drawn_alike`, `BodiesView`,
`take_space_frame`; `crates/viewer/src/session.rs`, the re-target check
and the grouping of drawn positions. The base compared with `==`. A frame
at `x = -0` and one at `x = 0` draw one picture and now group apart. By
reading. Confidence: likely.

### 11. NOTE: a preview with no finite inverse is dropped without a word

`crates/viewer/src/pickindex.rs:4445`, `PreviewedCopy::of(..)?`. It takes
a copy about 1e308 m out, so it is reachable only through finding 1 or a
layout far past the box. Confidence: likely.

## Claims

- **C1** stands (executed for the features, read for the doors).
  `cargo tree -e features,no-dev -i geom-core` shows no `test-support`
  for viewer, pncad, pncad-py, step-import, step-export, mesh,
  editor-core or topo; with dev edges the same query shows it, so the
  query can see it. `RigidMotion` has private fields, no `Deserialize`
  and no `From`. `squared` and `squared_about` are banned in production by
  `clippy.toml`; each still returns a rotation.
- **C2** stands for STEP (executed): 914 imports (every fixture as it is
  and under three mutations of its directions, 400 drawn placements,
  leaning and parallel pairs) answer alike on both trees, 794 placed and
  120 refused, every surface frame, vertex and recorded placement bit for
  bit. **Falsified** for the editor's written poses and the solver's
  turns (finding 3, executed). The viewer's display: differs by
  construction (read only).
- **C3** stands (executed): 322,000 frames (turns, half turns, turns of
  1e-16 and 1e-300 rad, inverses, aimed frames, least turns, products of
  2,000 turns, axes a few ulps from the coordinate axes, origins at the
  box's edge, subnormal and `-0`), each saved and loaded five times. None
  was refused, none changed after the first load, no origin moved, and
  the first load moved a column by at most 4.53 u.
- **C4** **falsified** by the non-finite origin (finding 1). The rest
  stands (executed): truncated, missing `origin`, `axis` or `reference`,
  old beside new, both forms in one entry, non-finite or vanishing
  directions and a two-number vector are each said by name, and the other
  frames keep their places. A `translation` key beside a whole new entry
  is reported and ignored.
- **C5** **falsified** for a parallel reference (finding 2). For a
  leaning one (1°, 30°, 60°, 89°, 89.999°, 89.9999999°) it stands
  against ISO 10303-42 and `[import]` 1: the built frame is main's, and
  the report was of no change to the model. `PlacementSnappedToIdentity`
  reports main's `moved_by` to the last digit on the two files that snap.
  Nothing that main refused is now placed.
- **C6** stands (executed) but for finding 4: `mate_holds` agrees on
  360,000 questions at 0, 0.5, 0.95, 1.05, 3 and 20 ε, `turn_onto`
  refuses nothing on either tree and carries its direction to 1e-14 or
  better on both, with opposite and nearly opposite pairs drawn.
  `unplaced`, and whole seats, read only.
- **C7** stands (read only): tags, `.pyi`, census and docs agree,
  and no message that I found still speaks of a pose that is not rigid.
- **C8** stands where run: the heights row goes red with its charge
  removed (at a lean of 2 u, inside the new 6 u). The seam row asks a
  better question and its premise is checked (a seam's own point differs
  from the node). The mesh digest is explained by the stepped pose, by
  reading; I did not compare the two meshes, so "right" and not "new" is
  unshown. Finding 7 for the unlisted rows.
- **C9** see finding 8. No suite was found that passes on a
  non-rotation. `stated` is used where an oracle is pinned to bits;
  `ellipse_torus.rs`'s `Pose::build` falls back to the squared frame for
  one pose of eight, as on the base, so its rows do not depend on it.
- **C10** findings 5 and 6, and the stale text under Style.

**Stored bits read through `w()`, `u()`, `v()`.** Two places in this diff
beside the layout writer. `test_support::polar_distances`
(`test_support.rs:802`) measures the stored columns through all three,
and `stated`, `within_rounding`, `MINT_UNITS`'s rows and the brick's
chain row now rest on it: with unit accessors it would measure the
normalized columns and could not see a stretched one. And
`RigidMotion::linear` (`rigid_motion.rs:992`) is itself built from the
three accessors, so `to_affine`, `bit_eq`, Python's `columns` and the
layout writer's planned `frame.linear()` all follow them unless
`linear` is moved to the held axes first. `step-import`'s
`a_step_placement_is_built_by_its_axes` compares `axis()` and `u_ref()`
bits across an export, whose writer reads the same accessors.
`coincide/edit.rs`'s `stands` compares at a tolerance and is unaffected.

## Mutants

| Mutant | Outcome |
|---|---|
| `held::Axes::stated` reads the reference unprojected | killed by `a_frame_stated_again_is_the_same_frame` and `a_stated_pair_that_names_no_frame_refuses_as_its_squaring_does` |
| the layout reads by `from_axis_and_reference` | killed by `a_layout_saved_and_loaded_three_times_is_the_first_loads` |
| a height's pair charged its rounding alone | killed by `a_heights_bound_holds_on_an_admitted_skewed_frame` |

## Deviations from the row

- The suites' door reads its margins at a metre and not at the band
  alone. Reported in the body.
- A second test-only door, `stated`. Reported.
- Poses and turns differ from main in the last place. SILENT (finding 3).
- A parallel pair loses its report. SILENT (finding 2).
- Rows of `profile`, `step-import` and `sweep` restated beyond the list.
  SILENT (finding 7).

## Style

Exercised: Q1 (copies), Q2 (comments doing work), Q3 (can the test fail),
Q4 (premises cited elsewhere), Q5 (promises), Q6 (deviations, above), Q7
(items 2 and 10) and Q8 (items 1 and 6, outside the diff's hunks). The
first three matter most.

1. `crates/geom-core/src/linalg/rigid_motion.rs:276` (Q4, sure). "What is
   NOT this type" still says that `editor-core`'s placement `Frame` stores
   a general linear part "so an improper map stays representable and
   refusable". This unit deletes that type. The class is docs outside the
   diff's hunks that name a removed type.
2. `crates/viewer/src/display.rs:1410` and `:1483`, `layout.rs:134`,
   `session.rs:958`, `session/op.rs:1637` (Q1, sure). Five hand-written
   `PartialEq` impls over `bit_eq`, and `drawn_alike` beside them, spell
   one comparison. Each has to be edited for a new field. One display-frame
   newtype with that equality would let all five derive.
3. `crates/viewer/tests/saved_layout.rs`,
   `a_layout_is_read_by_the_preferences_posture` (Q3, sure). It lists the
   entries that are not read and has no number that is not finite, which
   is the case that breaks (finding 1).
   `a_placement_whose_reference_lies_along_its_axis_refuses` has the same
   shape: it tries the one axis that cannot fail (finding 2).
4. `crates/step-import/src/entities.rs:2852` (Q4, sure).
   "`UnitVec3::stated`'s column test, the frame door's": there is no
   frame door with a column test any more.
5. `crates/topo/src/transform.rs:1597` (Q5, sure). "Stays within the mint
   invariant" is asserted as 8 u where the invariant is 4 (`MINT_UNITS`),
   and the "Red with" sentence still says "until they fail the door".
6. `crates/sweep/src/swept.rs:945` (Q4, likely). "Where the placement is
   not rigid the door's own witness refuses typed": no such placement can
   be spelled.
7. `crates/editor-core/src/eval/mod.rs`, `ComputingTwist::at` (Q5,
   likely). An axis of no direction, and a tolerance that forms no band,
   are answered as "the linear part is not a finite number". Test builds
   only.
8. `crates/editor-core/src/test_support.rs:723` (Q1, likely). `pose`
   checks a matrix at 2e-15 and builds it from two columns, and
   `geom_core::test_support::rigid` checks one at the band and steps it.
   Two suite doors from twelve numbers, with two rules.
9. `crates/pncad-py/src/py/place.rs:170` (Q1, likely). `motion_err` lists
   `FrameError`'s payload fields by hand; a field added to the class is
   missed here.
10. `crates/viewer/src/test_support.rs:80` (Q1, likely). `held_frame`
    wraps a motion in an operation's payload type (`ProbeFrame`) only to
    borrow its equality, in dozens of rows.
11. `crates/viewer/src/display.rs` (Q1, unsure).
    `pncad::geom_core::RigidMotion<f64>` is spelled in full 25 times, and
    the import would do; `layout.rs` has the import and still spells it
    once.
12. `crates/geom-core/README.md:540` and
    `crates/geom-core/tests/admission_families.rs:4` (sure). A paragraph
    left with one line of twice its width, and a file whose only change is
    a line break.
13. `crates/step-import/src/lib.rs:350` (Q5, likely). `placement`'s
    "either way nothing moved" sits beside a variant whose whole content
    is how far it moved. Older than this diff.

## Executed

- Probes of my own on head and base: the layout's 15 broken values and 8
  broken entries, 322,000 frames saved and loaded, 914 imports, 60,000
  draws of poses, turns, seats and 360,000 mate questions.
- Three mutants, above.
- **The slow sets**, at the default ε. `step-import`: 115 of 115.
  `editor-core`, the 876 slow rows whose file this diff touches or that
  read a pose, a mate, a placement or an import: 857 passed and 19
  failed. All 19 fail on the base with the same panic text, so none is
  this diff's: `atrest_carried_coincidence` (1), `coincidence_door` (2),
  `emit_union_borders` (2), `intent_dprime3_assemble_product_slot` (1),
  `intent_s5_c_quietable` (1), `m10_bulge_interval` (3), `revalue_corpus`
  (6), `union_fold_face_face_touch` (2), `witness_premises_rows` (1).
  They are main's own and want rows.

Not run: `editor-core`'s other 392 slow rows, whose files name no pose; the
slow sets of other crates; anything at 1e-6 or 1.37e-12;
the one fast red the implementer reports as main's own
(`the_editors_reading_and_words_of_each_entity`), which I did not check
on the base.

Only read: the Python binding, the viewer's display maps, `unplaced`, the
seam and mesh rows, the tour, the docs.

## Rows worth keeping

Row A, in `crates/viewer/tests/saved_layout.rs` (red on this head):

```rust
/// **A saved frame that stands at no place is said, and not drawn.**
#[test]
fn a_saved_origin_that_is_not_finite_is_reported() {
    let tol = Tol::witness();
    let bench = asm::bench("layout-not-finite", tol);
    let (mut session, path, [_one, two], _moved) = two_parts(&bench, "nonfinite", tol);
    saved(&mut session, &path);
    let text = layout_text(&path);
    let (layout, _) = Layout::parse(&text).expect("parses");
    let at = (layout.frames.iter())
        .position(|s| s.key.frame_key() == two.into())
        .expect("the second part's frame");
    for value in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        for key in ["origin", "axis", "reference"] {
            let mut table: toml::Table = text.parse().expect("TOML");
            table["frame"].as_array_mut().expect("frames")[at]
                .as_table_mut()
                .expect("a frame")
                .insert(key.into(), toml::Value::from(vec![value, 0.0, 1.0]));
            std::fs::write(layout::path_of(&path), table.to_string()).expect("written");
            let (reopened, opened) = open_fresh(&path, tol);
            assert_eq!(said(&opened).len(), 1, "{key} = {value}: said");
            assert!(reopened.display().free_move_of(two).is_none(), "{key} = {value}");
        }
    }
}
```

Row B, in
`crates/step-import/tests/a_step_placement_is_built_by_its_axes.rs`, in
place of the row on `(0, 0, 1)` alone: draw the axis over the sphere,
state the reference as `k` times it for `k` in 1, 2, 3, -1 and 0.1,
print both at 5, 14 and 16 digits, and ask that each import refuses with
`MalformedRecord`, or at the least reports the placement. On this head
43 of 60 do neither.
