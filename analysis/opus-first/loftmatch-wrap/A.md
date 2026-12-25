# Review: `wrap` (PR 10979) at d44674303a2, base 880b51a8a4e

**Verdict: NOT-MERGEABLE-AS-IS.** The kernel geometry is good: the hull held everywhere I tried it. But from a
document, most three-section lofts of polygons and circles panic (M1), and names silently move to other edges (M2).

My tests are on a branch of its own (14986047ad0). The branch changes no source.
"Hosted" below means a `probe` run on that branch, so on the frozen source: runs 51743428293 and 51745811484.

## MAJOR

**M1. Evaluating a square, a square and a circle from a document panics.** DEMONSTRATED, hosted and in Python.
- `crates/editor-core/src/names/emit_sweep.rs:903` (`walk_corner`): "loft strut … does not leave the vertex … below it".
- `walk_corner` reads a missing seam edge as a pinned corner, whose vertex stays where it was. This PR gives the
  absence a second meaning in `loft.rs` (`void`): the edge is the next strut's, and the vertex does move on.
- It happens where two struts are one edge in a slab and part in a later one. For `wrap` that is any later section
  with a side that faces as nothing in an earlier slab's two sections does, where both of those give one point.
- Panics in Python: square-square-circle, square-square-diamond, circle-circle-square, square-diamond-circle,
  square-circle-diamond, circle-square-diamond, and a bottle (square, square, circle, circle).
- Builds in Python: circle-square-square, square-circle-circle, square-circle-square, circle-square-circle,
  three squares, three circles.
- **`struts` has it too, and there it is a regression.** Square-square-pentagon through vertices was the typed refusal
  `StrutsShareASlab` at the merge base (by inspection of the diff). It now panics from a document.
- In Python it is a `PanicException`, which `except Exception` does not catch.
- The kernel suite covers this case (`a_square_a_square_and_a_circle`). No document test has three wrapped sections.
- A local repair that filled the absent edge from the next strut turned the bottle and the listed struts green. It did
  not fix `a_triangular_bottles_shoulder_…`: the joints of a wide arc go through the same walk (second call site).

**M2. A name that survives an edit can mean a different edge, with no refusal.** DEMONSTRATED, hosted.
- `emit_sweep.rs`, `started` and `facing`: a part is named by the strut that starts it and not by where it ends.
- Input: two rounded squares under a circle, the first turned from 0.3 rad to 0.7, past the second at 0.5. The second
  and the circle do not move.
- The edge `RimEdge(End, circle piece 0) + PastFacing(first's side)` was at 17.2° to 28.6° of the circle. Afterwards the
  same name is at 40.1° to 118.6°. The two ranges are disjoint. Three edges do this.
- Turned to 0.5 exactly, so that the sides are parallel, four edges do it. The sliver's name goes to its big neighbour.
- With a second circle on top, faces do it too: 4 of the 8 names that moved, and 3 of 6. I saw that only with the local
  repair of M1, since that stack panics on the frozen source.
- This falsifies the new sentence in `names/README.md`: "the walls whose pieces change take new names … is not bound to
  what is there now". A fillet or paint on that edge moves without a word.
- `PastStrut` has the same form, and N1 accepts sliding a listed strut. Whether a strut may *pass* another is not
  written there. If this is accepted, the README has to say so.

## MINOR

**m1. A side that agrees with two others that disagree is refused only if it lies between them.** DEMONSTRATED, hosted.
- `wrap.rs`, `directions`: an item is compared with the open group only, never with the group before or after.
- Two sides of 8, 100 bands apart, and one of 0.008 that is within the band of both. With the short one at −0.5, 0.5
  and 1.5 of the angle between them the answers are "11 walls", refused, "11 walls".
- The README says "So does a third section that agrees with each of two others where they do not agree".

**m2. A strut's end can be thousands of bands from where its side faces.** DEMONSTRATED, hosted.
- `wrap.rs`, `lever` and `on_arc`: the lever is the shorter of the two sides. A third section's arc takes its point from
  the first item only (`here[0]`), and its radius never enters.
- Two sides of 1 mm half a band out of parallel, under a circle of radius 10: the strut is 5e-6 m off, 5000 bands at ε = 1e-9.
- The surface moves far less, by about Rθ²/2 (my arithmetic, not measured). It reaches ε for a small enough side under
  a large enough arc.
- The README's rule is "would move a strut's end by no more than the band". Either refuse, or say what is measured.

**m3. The number of struts along a straight run depends on the order of the sections.** DEMONSTRATED, hosted.
- `wrap.rs`, `across`: a new vertex is compared with the first section already at the station, not with each.
- Three squares of side 8, 0.008 and 8 with cuts 80 bands apart: 6, 5 and 6 walls in three orders. The body is flat
  there, so its shape is the same. The faces and names are not.

**m4. Holes a full width apart can refuse `HolesUndecided`.** DEMONSTRATED, hosted.
- `wrap.rs`, `clearance`: any length between two corners of the differences that is in the band stops the search, though
  another direction already parts the holes.
- Two 1 × 10 slots, staggered and 1 apart, one moved by 3ε between the sections. A move of 0, 0.1ε, 30ε or 1e6 ε builds.
- The message gives a margin of 3e-9 m for holes that are 1 m apart, so it sends a person to the wrong thing.

**m5. `in_order`'s refusal does not mention `wrap`.** DEMONSTRATED (Python). `strut.rs:597`.
- A rectangle to a circle under `in_order`, the case PR 9154 was about, is told only to "match them with `struts`". The
  README asks a refusal to name "a match that would build", and `wrap` would.
- The converse too: `NotConvex` offers `in_order` for an L of 6 vertices against a square of 4, which `in_order` refuses.

**m6. The tests miss much of what the PR decides.** DEMONSTRATED by planted faults, run against the PR's own
`a_wrapped_loft_…` suite (relevant rows for each fault; `a_circle_anywhere…` was not run on any).
- Caught (4): no tangent directions in `clearance`; holes that touch allowed; `since` never reset; no step back in `start`.
- Survived (11):
  - the *longer* side as the lever, and 1 in place of the radius;
  - the refusal of three that disagree removed;
  - `on_arc`'s check against the earlier strut removed;
  - holes checked in the first slab only;
  - no side normals, and no corner directions, in `clearance`;
  - half the pairs, and half the steps, dropped in `Pair::of`;
  - an arc's reach not cut off at its ends;
  - a vertex not matched to the one there in `within`.
- Two more survived that I take to be equivalent (stations never merged; a degraded bisector).
- My holes fuzz catches the arc's reach. I added tests for the second slab and the shorter side; they pass on the frozen
  source, and I did not run them against the faults. Normals, corners and `Pair::of` also survived my fuzz, so they may
  be redundant.
- By inspection: `one_piece_names_a_direction_that_several_face` says "in whatever order the loft lists them" and lists
  one order. Nothing there tests the least-id rule, since its two sections never face one way. I built faults for the
  name rules but could not run them.

## NOTE

- **n1. No gate ran at this head.** The PR is a draft and its CI run is "draft, nothing runs". The tests named in the
  body are the author's runs, which I did not check.
- **n2.** "Listing sections in another order renames nothing" (PR body) is true of the strut's part only. `LoftWall`
  holds its pairs in section order (`wall_rims`), so walls are renamed. By inspection.
- **n3. v-degree 2 or more:** two holes that change places build and nothing says so (DEMONSTRATED, local). The README
  and the PR body disclose it. `docs/GUIDE.md` and the Python docstring do not mention holes at all.
- **n4.** Of 32 random stacks of three or four, 15 refused because slabs turn tangent along an interior ring. I take
  that to be the general v-degree 1 rule and not `wrap`'s. A person who offsets a bottle's neck may meet it.

## Claims

1. **Rule: held** for two sections. Oracle: outlines sampled to polygons, Minkowski sums, Simpson. 48 random pairs, with
   rounded outlines, D shapes, arcs past half a turn, 1:50 sizes, misses in plan, turned frames, and 300 m offsets.
2. **Band: falsified** by m1, m2 and m3. No third body appeared: of 240 stacks within 0.01 to 1e4 bands of a
   coincidence, 106 built to the oracle's volume and 134 refused. I found no angle or ratio compared with a length.
3. **Three or more sections: held in the kernel** (17 random stacks to the oracle, slab by slab). **Falsified from a
   document** (M1), for `struts` as well.
4. **Holes: held for crossing holes** (800 random draws against sampled slices, those that overlap at an end skipped). **Falsified for "exactly"**
   by m4. The blend proof stands, for the outer loop too; I checked that part by argument only.
5. **Names: falsified** (M1, M2). With two sections, resizing and moving keep every name (the author's tests).
6. **File and Python: held in part.** Save and load, `repr` and the error kinds work. Copy, paste, split, nesting and
   files written before: by inspection only.
7. **Refusals: words held, "no input panics" falsified** (M1). L, L drawn clockwise, an L-shaped hole, a tilt, a flip,
   an ellipse, unequal hole counts and swapped holes all name the right profile and step or loop. A spline was not tried.
8. **Tests:** see m6.
9. **PR body: not true** on "now build, for `struts` too", or on renaming (M2, n2). The three-section gap is not disclosed.

ε: everything of mine ran at the default, 1e-9. 1e-6 and the least were not tried.

## Deviations from the spec
- Reported: planes not parallel, v-degree 2 with a corner, holes at v-degree 2.
- Silent: M1, M2, m1 to m4.

## Ratings
- **Idiom and structure: 3.** Typed refusals and one walk for all sections. But 1300 lines hold three jobs, and
  several `unwrap_or(0)` stand where the crate fails loud.
- **Test quality: 3.** The volume oracle is independent and strong. 11 planted faults survive, and the document tests
  stop at two sections.
- **Honesty of docs and comments: 3.** Careful, and gaps are marked. Four README sentences are untrue as shown above.

## What using it showed
- A square-to-round funnel in three lines, with the right volume and a mesh, is what was asked for. A tapered boss with
  two holes built first time. A 30° turn of the neck about the axis works.
- A bottle was the first three-section loft I wrote, and it panicked.
- Shelling a wrapped body refused in the 3 I tried: a rectangle to a circle, a rectangle to a rectangle, a square to a
  diamond. Of the 28 edges of two bodies, a 0.2 fillet took on 2. These are other units' limits, but a hood wants both.
- Boring the hood needs a placement first. The refusal says so clearly.
- "The part past where section 1 faces as piece 2 of loop 0 step 0 … does, of the end rim edge" is right and hard to read.

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8. Q6 only through the deviations above. **Bold** matters most.

- **s1 (sure, Q4). `None` in `Lofted::seam_edges` now means two things**: pinned, and "the next strut has it". One reader
  was updated (the strut loop in `loft.rs`) and one was not (`walk_corner`, whose comment still says "a slab that pins it
  keeps it"). `side_faces` got a second `None` as well. A type with both cases would have found M1. Look at every other
  reader of both maps.
- **s2 (sure, Q1). `keep_clear` walks the holes again**: `in_first_plane` and `items` run for each hole in `rounds` and
  again there, with the same decisions logged twice.
- **s3 (likely, Q7). `Pair::of` builds a `Walk` for its merge alone**, with `loop_index: 1` written in and a band it does
  not use. The merge wants to be a function of two item lists.
- s4 (sure, Q1). `Facing`, `Faced`, `FacedBy`, `LoftFacing`, `WrapRead::Facing`, `Laid`, `Run`, `Met`: eight names near
  one idea. `FacedBy` and `LoftFacing` are the same enum on two sides of a crate.
- s5 (sure, Q1). `strut.rs` has `type Walk` and `wrap.rs` has `struct Walk`, unrelated, in modules that import each other.
  `enum Apart` and `fn apart` are unrelated too.
- **s6 (likely, Q7). Silent fallbacks:** `unwrap_or(0)` in `start`, `on_arc`, `run` and `across`, `map_or(0, …)` in
  `struts`, and `Run::past` and `Run::station` returning 0 for a point. Each is thought impossible, and elsewhere the
  file writes `unreachable!` for that.
- s7 (likely, Q7). `0.7` in `start` and `1e-3` in `clearance` are bare numbers. The second is a share of a distance that
  the ledger row F78 calls "plainly enough" without giving it.
- s8 (likely, Q2). `ARC_STEPS` exists to make a sine order two directions. Its comment and those in `start`, `together`
  and `Apart` all argue the same quarter turn. One comparison of directions by quadrant and sine might need none of it.
- s9 (unsure, Q7). `clearance` tries every pair of corners, each against every piece: cubic in the sides of the holes.
  Two holes drawn as many-sided polygons may be slow. I did not time it.
- s10 (likely, Q8). `wrap.rs` holds the direction walk, the laying of struts and a hole-clearance test. The last shares
  only `items` and the merge with the rest.
- s11 (sure, Q3). `a_circle_anywhere_…` costs 96 s by the PR's own table, and 14 bodies are one property. My fuzzers
  are slow too: they run at small counts, and need rows in the slow set if they are kept.
- s12 (likely, Q5). `section_slab` now writes a wall that "is on no face", on the knots of any side it finds, so that a
  grid stays full. That is a placeholder the types cannot tell from a wall.

## My tests
- Red on the frozen source, sweep (`a_wrap_is_held_to_a_minkowski_oracle`): `a_side_that_agrees_with_two_…` (m1),
  `a_big_arcs_struts_…` (m2), `vertices_along_three_runs_…` (m3), `slots_well_apart_…` (m4).
- Red, editor-core (`a_wrapped_lofts_names_stay_where_they_were`), all six: `a_bottles_shoulder_…`,
  `a_triangular_bottles_shoulder_…`, `listed_struts_that_are_one_edge_…`, `every_part_of_a_random_stack_…` (M1);
  `…_when_directions_pass`, `…_when_directions_meet` (M2). The random stack has never run past the panic.
- Green: the two hull fuzzers, the holes fuzzer, the near-boundary fuzzer, and three fixed rows for holes and sides.
- I did not see any of the other reviewer's work. The local faults and the repair were never committed and are reverted.
