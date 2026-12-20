---
id: a-scalar-crossing-has-three-spellings-and-method-syntax-picks-the-one-that-carries
kind: issue
title: A scalar crossing has three spellings (inherent map_scalar, OverScalar/value_view, MapScalar::crossed_to), and on Surface they disagree on an approximating surface's certificate
status: closed
opened: 2026-12-13
priority: P1
cost: H
branch: boxfinish/two-doors
closed: 2026-12-20
pr: 9104
---


## Finding

Three ways cross a geometry record from one scalar to another:

1. The inherent `X::map_scalar(lift)` on each geometry family (`crates/geom/src/scalar_lift.rs` and its leaves).
2. `geom_core::value_view::OverScalar::map`, behind `Real::view` and each family's `value_view()`.
3. `geom_core::scalar_map::MapScalar::crossed_to`, the body copy-out's map (PR 8523).

**They disagree on `Surface`.** The inherent `Surface::map_scalar` carries an approximating surface's `OffsetCertificate` verbatim (`ApproxSurface::map_scalar`). The trait drops it: the surface crosses as its spec (`geom::SurfaceImage::Approx`), and its target earns the certificate again.

Until PR 8523 the trait's method shared the inherent name, so `surface.map_scalar(&lift)` resolved to the inherent door and carried the certificate where the trait would not. PR 8523 renames the trait's method `crossed_to`, which closes the silent pick, but three spellings remain.

## The question (design)

Which is the one crossing? What do the other two become: views of it, or retired? Should a crossing that carries a certificate exist at all, given that DUAL-DESIGN DL3's copy-out earns every one at its target?

## The answer (two designers, four rounds, agreed; 2026-12-13)

Recorded on `analysis/design-fork/scalar-crossing`; the program log's
entry of 2026-12-13 says which parts were decided there and which one
is at Ev (PR 9095: where an approximating surface's certificate lives).

**Two doors, the map fixed by the door's type.**
- The **projection** `T → T::Value`: derived by every stored record
  (`MapScalar`, this module). The storing door's proof types may derive
  it too.
- The **inclusion** of stored `f64` geometry at `Interval`: geometry
  only, over a sealed list of targets.
- **No certificate crosses a scalar.** A certificate is earned at its
  target; the same-scalar carries (a move, a remap) are not crossings
  and are named for what they are.
- **The closure-taking `map_scalar` doors go**, with `OverScalar` and
  `value_view` becoming the projection's spelling or retiring.
- **No door embeds `f64` geometry into a dual** (DUAL-DESIGN DL5.2).
  Import's two sites are at concrete `Interval`; `sweep::skin::minted`
  and `rigid_motion::squared_as_stated` are debts of
  `f64-data-left-lifted…`.

**Owed with it.** `impl<X: HoldsNoScalar> HoldsNoScalar for &X` was
added by PR 8523's closing pass for a compile-fail pin's fixture: remove
it and re-make the pin with a fixture that needs no impl outside tests.
`RigidMotion::map_scalar` goes with the closure doors, which closes
`rigid-motion-map-scalar-carries-a-mirror-as-a-rigid-motion` and lets
the gather's handedness guard go.

Cost H: the closure doors have callers across geom, geom-brep, topo,
sweep and editor-core.

## Built (2026-12-13, PR 9104)

The two doors and nothing else:
- the projection, `MapScalar::projected`, derived, over a sealed walk;
- the inclusion, `Included::included::<U: InclusionTarget>`, for `f64` geometry at `Interval`.

The closure doors are gone on every family. `OverScalar`'s one method is the projection, and `crossed_to` is gone.

No certificate crosses: since approx-slot (PR 9197) none is stored in a surface, so an approximating surface projects and is viewed as the approximating surface it is, at the target.

The same-scalar carries are named (the signed-zero fold, `map_approx`'s isometry carry of a spec; `NurbsCurve3<Interval>::bracketed`, the interval net's bracket re-read, retired in the fix pass for `read_brackets`). The narrowing reads are named (`point_values`, `certified_points`, `lower_ends`, `bracket_middles`, `stated_lower_ends`). The certifying lanes' generic bracket read is named too, `read_brackets`, and is owed to `tier-3s-lanes-lift-a-box-value-to-plain-interval-before-reading-it`.

Tests build fixtures through `fixture_at`, which is compiled in test builds only.

**The named reads are opt-in per record (the fix pass).** Geometry and the records a reader states over it name themselves (`impl Reads<T> for …`).
- No proof type (`Proposal`, `Along`, `Bisected`, `Located`, a walk's bracket) and no certificate-bearing record (`EdgeCurve`, `PcurveCache`) does. `compile_fail` pins on `Proposal`'s map hold it.
- The `f64` shadows (`point_values`, `bracket_middles`, `lower_ends`, `certified_points`) also ask for `HoldsNoDirection`, which no record holding a direction or a frame has. Such a record has its brackets read. Into `f64` it is read only by `lower_ends_at_a_point` / `certified_points_at_a_point`, which answer `None` at an enclosure.
- `Curve3::stated_lower_ends` refuses there itself, no longer relying on its caller's guard.
- `NurbsCurve3<Interval>::bracketed` retired for `read_brackets`, which is the identity at `Interval`.

**One spelling of the projection (the fix pass).** Sixteen hand-written value-channel views now derive it:
- geom-core: `Lever`;
- geom-brep: `ExtentBall`, `LeverBounds`, `Spread`, `ConicBend` with `BendBounds`, `OutwardNormal`, `ReferenceNormal`;
- topo: `Dir`, `DividerReach`, `BoundSupport`, `FaceBend`, `FaceDatum`, `Reading`, `Fan`, `Round` with its `Axis`, and `ring_path::SplineArc`.

`Band` (the run's tolerance) and `NoReach` (a reason) hold no scalar and no proof, and cross unchanged, as the hand views carried them. `BoundSupport`'s shipped `unreachable!` for its test-only arm went with its view. `Line::without_tangent` and `ConicArc::without_tangent` were second names for `projected()`, and are gone.

One hand view of the projection remains: `region::Leg<T, C>::values`. Its course is a second type parameter `C`, projected through `Course::values`, which the derive refuses by design. Its `End<T>` derives the projection (the delta fix pass).

**A family of hand-written `f64` reads, unlisted until the delta review.** These predate the unit:
- `UnitVec2::value_channel` (`geom-core/src/linalg/unit_vec2.rs:243`);
- `profile::Stride::value_channel` (`stride.rs:125`);
- `ConstructedSegment::value_channel` (profile `lib.rs:345`);
- `ConstructedLoop::value_channel` (`path/program.rs:3866`);
- `ValidatedProfile::value_channel` (`validate.rs:1363`).

Each reads a record that holds a direction to `f64`, by each number's point value, NaN where it has none (`SpanLocate::value_channel`). That is the read the fix pass took away from `UnitVec3`: a `UnitVec3` at `Interval` has no `f64` shadow, while a `UnitVec2` at `Interval` reads its point values with NaN where wide. The two door families disagree.

They are the 2D profile's own lane: sweep's section channel reads them, `skin`'s `SectionLoop::channel` among them. They are left as they are, named here, until the profile records cross by the two doors: a profile at a dual by its projection, and a refusing point-scalar read where a lane needs `f64`.

## Census (PR 9104, at its fix-pass head)

Production crossings by class. The compiler is the census of record: every production call failed to build until it moved.

- **Projection:**
  - the copy-out (7);
  - `value_view()` (22);
  - the storing door's proposal (1);
  - main's tangent locus in `vtxfac`, `bound_side::ConicArc`, `geom::Line` (merged);
  - the sixteen views above.
- **Inclusion:** 12. These are:
  - `offset_derive`, `mesh::chords`, `step-import` ×4, `pair_section`, `pair_section::spline_implicit::cells`, `ssi::residual`, `pcurve_cache::speed`;
  - the tour's `edge_cover_soundness`;
  - main's `injective::one_stated_conic`.
- **Bracket read:** the lanes' sites, listed on `tier-3s-lanes-lift-a-box-value-to-plain-interval-before-reading-it` (re-listed 2026-12-19). A loop edge and a traversed carrier are each read by one read of the record.
- **Named carries:** the signed-zero fold (`UnitVec3`, `RigidMotion`, `Frame<f64>`), `topo::transform::map_approx`'s isometry carry (of an approximating surface's spec), and `VertexPoints::moved` (any map of a point to a point at one scalar; its caller translates).
- **Named reads:** `read_brackets` (`_whole`, `_noting`), `point_values`, `certified_points` (`_whole`, `_at_a_point`), `lower_ends` (`_at_a_point`), `bracket_middles`, `scalar_map::numbers`, `Curve3::stated_lower_ends`.
- **Debts, left on their rows:** `skin::minted` and `squared_as_stated` (`f64-data-left-lifted-when-the-built-at-t-unit-closed`); `Knots::lift` and `Weights::lift` (`knots-and-weights-lift-cross-scalars-unchecked-outside-the-sealed-walk`); `Size`/`Radius`/`HalfAngle`/`RingTorus`/`SpindleSheet::lifted` and `UnitVec2::lifted` (`size-radius-ring-sheet-lifted-and-unitvec2-lifted-are-crossing-doors-beside-the-two`); the profile records' `value_channel` reads (above); a wrapper of a proof type through the named reads (`a-wrapper-record-carries-a-proof-type-through-the-named-reads`).
- **Tests:** 94 sites that read `f64` geometry at `Interval` call `included()`. The rest build fixtures through `fixture_at`, by argument (approximate):

  | argument | count |
  |---|---|
  | a row's `Stated` closure | 327 |
  | `Embed` | 138 |
  | `T::from_f64` or `test_support::fixture` | ~75 |
  | interval maps a row states | ~30 |
  | a seeded or constant dual | ~17 |
  | named, row-specific | ~70 |

**The sweeps, re-run after the merge and the fix pass.**
- **The name sweep** finds none left in production: no `map_scalar`, `crossed_to`, `on_value_channel`, or `without_tangent(self) -> X<T::Value>` view. A doc's compile-fail pin names `map_scalar`, and `Real::without_tangent` and `Sym`'s are the scalar's own.
- **The `Fn(T) -> U` sweep** finds public closure crossings only in the kept class, leaf maps with public fields: `Point2/3`, `Vec2/3`, `Mat3`, `Affine3`, `StoredHarmonic`. It also finds:
  - `Knots::map` (a constructor that re-validates);
  - `Knots::lift` and `Weights::lift` (their row);
  - `AssertionVerdict::map` (a verdict's payload);
  - crate-private walks (`walk_by`, `SsiTube::map`).
- Main brought `LoopEdge::lifted` and `VertexPoints::map`. They are gone: a loop edge is a mapped record read by one named read, and a vertex table moves at one scalar by `VertexPoints::moved`.
- `Arc2::map` is gone: an arc's one spelling is its derived map, its value channel is `point_values`, and its fixtures go through a test-only `fixture_at`.
- **Blind spots:** a crossing reached through a named wrapper is counted once, at the wrapper; leaf-map counts are by pattern, not by type.
