REVIEW, delta round — PR 8364 at frozen head 589e55e7d4 (reviewer 2). Probes: boxfinish/unit-vec2-review-2, 9eada0276f (merges 589e55e7d4).

**Verdict: APPROVE.** It is mergeable once `gate ok` is green or its remaining reds are accepted as main's. Both reds on this head are main reds; the diff reaches neither (D2). The census red is not in the body's inherited list and no open row holds it: MINOR-1.

## Correctness
**MINOR-1 — a main red the body does not list.** Hosted run 47587495153, job "test (kernel)", step "the slow-set tests this diff adds or edits" = failure, on `geom-core certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`.
- Moved counts: `topo/src/clearance.rs` found 71/20 against pin 65/20; `topo/src/injective.rs` found 294/95 against pin 292/99.
- DEMONSTRATED red on `origin/main` 0b93bc9072 with the identical payload. The diff touches neither file; the run tests the merge ref, so main's drift shows.
- I found no open row naming these two counts (`work/onehome/the-endpoint-census-drifted-on-the-carrier-frames-merge.md` is about other files). To file on GREEN. sure.

**MINOR-2 — the filed `UnitVec3` row's caller list is incomplete.** Row: `work/scalar/unitvec3-map-scalar-…`.
- It omits `RigidMotion::map_scalar` (`linalg/rigid_motion.rs`). Within a kind it carries every axis as `UnitVec3::by_construction(d.get().map(&f))` with `f` any closure, so a frame's three axes scale off unit the same way.
- It also omits `geom::Frame::map_scalar` (`geom/src/frame.rs`), its public wrapper.
- Its target list says "`Dual<f64>`", but the head admits `Dual<T>` for every admitted `T`.
- A `UnitVec2` is NOT reachable through either: `RigidMotion::u()` is a `UnitVec3`. BY-INSPECTION, sure.

**NOTE-1 — the dual gate now exempts a whole file.** `dual-doors-only-through-the-record.sh` makes all of `unit_vec2.rs` a home for one `Dual::new(x, 0)`. The reason given is true today: `lifted`'s only caller is test-support `ValidatedSegment::lift`. The gate still catches every other file, but any later concrete dual in `unit_vec2.rs` goes unseen. likely.

**NOTE-2 — at `Interval` an unbounded input gives an unbounded box, not poison.** The module doc says "where an input leaves the format or names no direction … poison in both components". DEMONSTRATED (`d4_interval_edges`):
- `reflected_across` over a `d` box holding zero gives `[−∞, ∞]²`.
- A `d` box with an infinite end gives `[−∞, ∞] × [−5e-324, ∞]`.
- `normalized` over a box holding zero gives `[−∞, ∞]²`.
- Each still encloses the true images, and none is half a poison. The universal sentence is a fact at `f64` only. unsure if it matters.

**NOTE-3 — "exact" prescale holds except at mixed magnitudes.** `Vec2::prescaled` is exact unless scaling down flushes the small component: `(1e300, 1e-300)` loses its `y`. The direction change is below rounding; `x` reflected across that `d` gives `(0.9999999999999998, 0)`, a unit. BY DEMO, sure; immaterial.

**NOTE-4 — the `Seg::unit` double-division note lives only in a work row.** It is in `work/profile/…held-as-two-numbers.md`, with no pointer at `seg::validated_kind`. A reader at the code will not find it. unsure.

## Per claim
- **D1: held.** No closure. I tried every route from outside `geom-core`:
  - `unit_from_f64` returns a bare `Vec2`, so even a smuggled token (an unsafe ZST `zeroed()`) buys no `UnitVec2`.
  - Implementing the trait requires naming `sealed::Token`, which no other crate can.
  - `Neg`, `turned_by`, `chord` and `radial_from` (any `Arc2`, any `s`) answer a unit or poison (probes).
  - No `Default`, no serde, `test_support` ships nothing of the type, and no public generic helper returns one.
  - Hosted doc-tests are green, and rustdoc checks the `E0599`/`E0277` codes of the two new compile_fail tests. The two older ones carry no code (a twin differing only in the type compiles by inspection).
  - Dual: DEMONSTRATED constant jet (`of_angle(0.3).lifted::<Dual64>()` has deriv 0 where a minted one has cos/−sin). No shipped caller (`lifted` is test-support only); nothing but that cfg stops a future one.
  - Sym/Probe: no caller ever lifted there (no instantiation removed in the delta), so "mints again" describes no existing path.
- **D2: test (app) is now green** (viewer row in the slow set). `gate ok` = failure from "test (kernel)":
  - "test (eps 1e-6, 1e-12…)": `self_intersection_proves_injectivity::a_flush_union_at_the_session_boxs_wall_holds` at 1e-12. Listed inherited.
  - The slow-edited step: the census (MINOR-1).
  - Default eps: 14105 passed. Python, lint, demos, viewer and mesh are green.
- **D3: held.** Mutant restoring carried directions on the table route (`Consistency::Decide` keeps `chain.directions()`, `without_directions` a no-op): `an_arc_verbs_loop_read_as_a_table_over_a_box…` goes RED on 3 of its 4 cells, `via cw` narrow "got finished". The onto-wide cell is the same on both routes, so no direction mutant can move it. GUIDE §2.2 teaches `ConstructedProfile` and states the cost of the table spelling. No README, binding or pncad doc teaches the stripping route.
- **D4: held at `f64`.** Every maker gave a unit or poison in BOTH components:
  - `reflected_across` at short, long, mixed, subnormal, MAX, ±0, ∞ and NaN `d`.
  - `of_angle` at ±∞, NaN, 1e300 and 1e-320.
  - `normalized` at subnormal, MAX, ∞, NaN and ±0.
  - `from_chord_radials` at x ∈ {0, 1e-300, 1e150, ±1e160, ∞, NaN}, both turns, and on subnormal, far and mixed chords.
  - `turned_by`, `quarter_turn` and `radial_from` (sweep ∞, s ∞, s 1e300).
  - Interval: NOTE-2.
- **D5: held.** 11 mutants, each alone, all RED in `geom-core`'s own rows:
  - quarter turn cw, sin/cos swapped, `exact_y`=x, `sensed` ignored, `Neg` no-op, `turned_by` conjugate → `each_maker_points_where_its_name_says`.
  - Interval crossing widened 1e-3, and the dual tangent set to 1 → `each_crossing_is_its_sentence`.
  - Reflection without `d·d` → three rows. Reflection unprescaled and `whole` as identity → `a_maker_at_the_formats_edges…`.
  - Width bounds: 1e-14 on point boxes is tight. 1e-4 on ±1e-6 boxes is about 10–50× the natural width, so a degradation of that order passes. True, but loose. likely.
- **D6: held.** My sweep, shaped differently: separate `.cos()`/`.sin()` pairs into `Vec2::new`, `/ len` divisions near unit/radial/tangent names, and every `spun_toward` caller in shipped `src`. New hits: none. Test-only hits are `arc.rs` and `path.rs`. `revolve::axis`'s `spun_toward(radial_of(..))` is on the filed lathe row.
- **D7: held.** Every remaining maker has a caller outside tests (`turned_by`: `path.rs`; `chord`: `swept.rs`). The `Seg::unit` note: NOTE-4.
- **D8: held.** `box_holds_a_unit` / `unit_gram_sign` sit behind `cfg(any(test, feature = "test-support"))`, enabled by no shipped crate's `[dependencies]`. They read box ends as numbers, certify nothing, and offer no `UnitVec2` door. The census disposition is true.

## My findings on da2c4afca8
- M1 (map_scalar closure): FIXED; sealed `lifted`, no closure (D1).
- MINOR-1 (test app timing red): FIXED. The gate is still red, for main's reasons (D2, MINOR-1 here).
- MINOR-2 (doc said no read into Dual/Sym): FIXED; Dual is admitted with a true sentence, Sym does not compile.
- MINOR-3 (table route unpinned): FIXED; row pinned, and red under my mutant.
- MINOR-4 (reflected_across edges): FIXED; prescale, poison whole.
- MINOR-5 (unit row direction-blind): FIXED; all direction mutants red in geom-core's own rows.
- MINOR-6 (stale rows): FIXED (ovoid, told, extrude-mints corrected). The free-standing row's "length unwritable" is now true.
- NOTE far pose: FIXED; door refusal pinned (`a_far_poses_table_bulge_is_refused_typed_at_the_door`).
- NOTE `turned_by`/`chord` unused: GONE; both now have callers.
- Style:
  - verbs.rs quarter turns: FIXED.
  - Hand UnitVec2→3-D lifts: FILED (`a-plane-unit-has-no-in-plane-lift-…`).
  - map_scalar copy: GONE.
  - README wrap: FIXED.
  - "ProfileLoop::directions vestigial": WITHDRAWN, I was wrong. `ConstructedLoop` derefs to `ProfileLoop` (`as_loop`, `Deref`), so it carries values.
- Spec deviation point 5 ("nobody reads the frame"): now REPORTED in the body.

## Style (delta)
Questions exercised: Q1, Q2, Q3, Q5, Q6, Q7.
- Q1/Q4, sure: MINOR-2. The sealed shape closes the plane witness while `RigidMotion::map_scalar` and `Frame::map_scalar` keep the same closure door one type over; the row lists neither.
- Q7, likely: NOTE-1 (whole-file gate home for one constructor).
- Q3, likely: the 1e-4 wide-box width bound is loose (D5).
- Q5, unsure: NOTE-2 (the "poison in both" universal is stated for every scalar, true at `f64` only).
- Q2, unsure: the two older compile_fail doctests carry no error code, so they pass for any compile error.

## Rubric
- Idiom/structure 4: a sealed target list with one sentence per target, makers total at the edges. The frame closure door remains elsewhere, filed.
- Test quality 4: geom-core's rows now pin direction, width and crossing; every mutant is red there. One width bound is loose.
- Doc honesty 4: crossing sentences true, the deviation is stated. The universal poison sentence over-reaches at Interval.

## Executed
- The geom-core / profile / sweep test build at 589e55e7d4.
- Probes `d1_a_dual_crossing_is_a_constant_jet`, `d4_reflected_across_at_the_edges`, `d4_makers_at_the_edges` and `d4_interval_edges` (committed).
- 11 maker mutants against `geom-core --lib`. The table-route restore mutant against the new sweep row (reverted).
- The census on `origin/main` 0b93bc9072.
- Hosted run 47587495153 read at step level from the job logs.

Read only: the delta's texts and rows, the GUIDE, the dual gate, the `UnitVec3` row and its callers, the D6 sweep hits.
