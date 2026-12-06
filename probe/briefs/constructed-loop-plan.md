constructed-loop PLAN (interim; base origin/boxfinish/unit-vec2 cbbb0e2af8; nothing built yet)

1. WRITERS of a direction entry: path.rs `Core::stored_segment` (line: `Vertex.director` -> `SegmentDirections::Line`; arc: `BuiltArc::directions()`), `rectangle_kernel` (4 exact-axis directors), `circle_loop` (radials via `BuiltArc::radial`); lib.rs `from_chain` (all None), `without_directions` (all None, = `into_loop`), `ProfileLoop::reversed` (reindexes + `SegmentDirections::reversed` by hand), `ProfileLoop::value_channel` (triple zip), lift.rs `rotated` (copies an input table's directions index-aligned). Feeding them: path `Vertex{at, arc: Option<BuiltArc>, director: Option<UnitVec2>}` — `set_leaving` clears `director` by hand, `direct_leaving` writes it without looking at `arc` (a sibling of the class, same record).
READERS: validate `build_loop_segs` (debug_assert `directions_match_kind`), `canonicalize_loop` (`made` = `chain.directions()` under ByConstruction, `vec![None;n]` under Decide), `seg::validated_kind` (keeps a record of the validated kind, else mints); lift `rotated` (carries them; `compare` never reads them); tests: profile `recorded_directions.rs` (~10 sites), `a_radius_is_decided_before_it_is_read.rs` (2), sweep `swept.rs` test (1, `closed.loop_.directions()[0]`).
CAN A TABLE CARRY THEM: yes, publicly, and nothing needs it. `Deref`/`as_loop` hand out the inner `&ProfileLoop` with directions; `ProfileLoop::reversed` and `.clone()` on it return an owned table still carrying them, which `Profile::new` accepts and validation ignores (the Decide override). `lift`'s `rotated` copies them and nothing reads them. The raw door, `map_scalar`, replay (returns a ConstructedLoop) carry none. No door needs a table's directions -> the table holds no field.

2. IN-STEP CHECKS/HOLDS, each deleted by the shape unless noted:
- `seg::directions_match_kind` + its debug_assert in `build_loop_segs`: DELETED (kind is the arm).
- `validated_kind`'s `(SegKind::Arc, Some(Line))` `debug_assert!(false)` arm: DELETED (each validated kind reads only the record of its own kind; a stored arc that validates as a line just reads no director -> mints, as now).
- `canonicalize_loop`'s `Consistency::Decide => vec![None; n]`: DELETED (a table has none to ignore).
- `ProfileLoop::without_directions` / `into_loop`'s strip: DELETED.
- count: `from_directed_chain`'s three pushes, `value_channel`'s and `rotated`'s zips, `DirectedLink`: DELETED (one Vec of segments that own their records).
- reversal by hand (`ProfileLoop::reversed` + `SegmentDirections::reversed`): becomes ONE `ConstructedSegment::reversed` (arc reversed with radials swapped, director negated); the chain reindex shared by both loop types through one private helper.
- path `Vertex{arc, director}` clear-by-hand: DELETED if you agree to fold it (below).
- `RecordedDirection::Kind`: already gone on base (8364), nothing to remove.
- kept, not this property: `BuiltArc::radial`'s assert_eq on `Facts::Registered`.

3. SHAPE A (lead, would build):
  pub enum ConstructedSegment<T> { Line { director: Option<UnitVec2<T>> }, Arc { arc: Arc2<T>, radials: Option<[UnitVec2<T>; 2]> } }
    fn segment(self) -> Segment<T>; fn reversed(self) -> Self; fn value_channel(self) -> ConstructedSegment<f64>
  pub struct ProfileLoop<T> { vertices, segments: Vec<Segment<T>> }   // a table: no directions field, no directions()
  pub struct ConstructedLoop<T> { vertices: Vec<Point2<T>>, segments: Vec<ConstructedSegment<T>>, joints: Vec<usize> }
    vertices(), segments() -> &[ConstructedSegment<T>], constructed_joints(), to_loop(&self) -> ProfileLoop<T> (owned table), into_loop(self) -> ProfileLoop<T> (drops records by `segment()`), reversed() (joints by reversed_joint), value_channel(), fixture(table, joints) (records none).
    NO Deref, NO Borrow<ProfileLoop>, NO as_loop: a constructed loop is not a table plus extras, and Deref is what let a table with directions out. Cost measured: removing Deref breaks ~270 sites, almost all profile tests reading `.vertices()`/`.segments()` (kept as inherent methods; `.segments()` matches change to `ConstructedSegment::Arc{arc,..}` or go through `.to_loop()`); ~40 pass `&ConstructedLoop` as `&ProfileLoop` -> `.to_loop()`.
  No-record constructions (fillet, side/Centre arc, off-axis hop): `Line { director: None }`, `Arc { arc, radials: None }` — minted at validate as today.
  Validation: one internal chain over `ConstructedSegment` for both inputs (a table enters with every record None); `canonicalize_loop` reverses it with the one helper; `validated_kind(s, director: Option<_>, radials: Option<_>)` read off the stored arm.
  Path layer: `Vertex{at, leaving: Leaving<T>}` with `enum Leaving { Line { director: Option<UnitVec2> }, Arc(BuiltArc) }` (BuiltArc keeps its facts/through), and the line verbs pass their director to `set_leaving` instead of a later `direct_leaving` — so a vertex cannot hold an arc and a director. I'd do this here (same record, inside the fence) unless you say file it.
SHAPE B (defensible, not leading): one generic chain `ProfileLoop<T, S = Segment<T>>`, `ConstructedLoop{ loop_: ProfileLoop<T, ConstructedSegment<T>>, joints }` with Deref to that. One reindex, `vertices()` shared; but `&ConstructedLoop` still isn't a `&ProfileLoop<T>` (different S), so callers change about as much, and the default type param leaks into every public signature naming ProfileLoop. Leaves nothing bad writable either; worse surface. 
Rejected: inner table + parallel `Vec<Record>` (the row's shape again); table + ConstructedSegment both stored (kind twice).

4. PUBLIC SIGNATURES:
- `SegmentDirections` (and pncad's re-export) removed: its arms become `ConstructedSegment`'s fields.
- `ConstructedSegment<T>` added (pncad re-exports it in its place).
- `ProfileLoop::directions()` removed: a table has none.
- `ConstructedLoop`: `Deref<Target=ProfileLoop>`, `Borrow<ProfileLoop>` and `as_loop` removed; `to_loop()`, `vertices()`, `segments()`, `reversed()` added; `into_loop` same signature, now a conversion not a strip.
- `sweep::loft::stacking::Piece` (private): `line: bool` removed, read off `carrier`'s class.
P3 (lower_to's poisoned radius): no free home in A (lower_to writes a table's `Segment`); not taken.
Measuring meanwhile (two-tree setup, reader census in sweep/editor-core/viewer/pncad/demos).
