---
id: a-profile-on-a-face-holds-that-faces-outline-or-a-hole
kind: unit
title: A profile drawn on a face holds that face's outline, or the hole through a named edge, lowered at each evaluation and its pieces named by source edge (FACELOOP U2)
status: closed
opened: 2026-11-22
closed: 2026-12-26
pr: 11597
priority: P1
cost: H
parent: a-faces-loop-or-closed-trace-cannot-become-a-profile-loop
branch: faceloop/face-loops
---


The build of the ruling itself (`work/faceloop/plan.md`), on U1's joint
read. One unit, because the loop form, its lowering and the names of
the walls it sweeps cannot land apart: a sweep of a profile holding the
form reaches `eval/anchor.rs`'s piece walk, which today asserts one
minted id per authored step and one kernel step per piece
(`unreachable!` there), and a positional name landed first would be a
persisted name that has to break later (N1).

## The ruled text

`docs/DESIGN.md` `[variables.kinds]` (PR 7284): "A profile drawn on a
face's chart may also hold that face's boundary loops as loops of its
own: the outline, or the hole through a named edge. Such a loop stores
names and no number, and is the face's boundary as it is at each
evaluation, as a shell's open face is." The agreed state is the parent
row's "Weighed (2026-11-21)" section.

## Done when

**The form.** `LoopProgram` (`crates/editor-core/src/program.rs`) gains
`Boundary(Outer | Through(edge))`. It is a loop of a profile whose
frame is a `PoseDef::FaceChart` (`crates/editor-core/src/pose.rs`); the
face is that chart's `face`, so the form stores no face of its own.
`Through` stores one `Edge` read. `authored_steps` is 1, so
`ProfileProgram::ids` mints one `StepId` for it. It persists, loads,
and replays bit-identically (D9).

**The lowering.** At each evaluation, and at each lane scalar
(`f64`, `Interval`, and the `Sym` replay), `LoopProgram::resolve_with`
walks the loop on the face's body as that evaluation built it and
lowers it to kernel steps the lattice already has, read through the
chart's map into sketch coordinates (`eval/wire/trace.rs`'s
`body_to_sketch`):

- one closed circular edge: `Step::Circle`, centre and radius off the
  edge's carrier (`topo::readback::edge_pose`);
- a straight edge after a corner: `line_to` its end vertex
  (`topo::readback::vertex_point`);
- a circular edge after a corner: `arc_to(Center { c, winding, p })`,
  `c` the carrier's centre, `winding` from the edge's sense against the
  face's outward normal;
- at a joint U1 reads **tangent**: `.tangent()` then the continuation
  the lattice admits after it (`line_to(p)` or `arc_to(End { p })`),
  the close at `Start` likewise.

**Tests a bug could break:**

- Ev's elbow by the API: a pipe (radii `R`, `r` variables, extruded),
  a profile drawn on its end cap holding `Outer` and `Through(bore
  rim)`, revolved a quarter turn about `(3, 0)` heading −π/2: builds.
  Change `r` and re-evaluate: the elbow's bore follows. Heading +π/2
  refuses today, and that refusal is LATHE's row, not this unit's
  (below); assert the building heading only.
- The same profile extruded: its walls lie on the pipe's own carriers.
- A box top's `Outer`, extruded: four walls. Fillet the box's vertical
  edges upstream: eight pieces, the joints tangent where U1 reads them
  tangent, and no wall renamed that was not touched.
- **Names.** Each lowered piece is named by the loop's `StepId` and
  the stable name of the edge it came from, never by position: a new
  `ProfileEdgeRef` variant and its `ProfileVertexRef` twin
  (`crates/editor-core/src/names/role.rs`), on the wire and in words
  (`names/words.rs`). A test: fillet one corner of the box upstream,
  and every wall name off the other three corners still resolves to
  the same wall.
- **Refusals, each typed, each naming the loop and its step:** a frame
  that is not a face's chart (`NotOnAFace`); the face's name lost or
  ambiguous (the selection's own N5 refusal); the hole's edge lost, or
  not on the face, or on its outer loop (the outline is `Outer`, one
  spelling per act, `[one-way]`); an edge whose carrier the profile
  vocabulary lacks (an ellipse, a NURBS curve, a spiric), naming the
  ovoid row's profile ellipse arc (`an-ovoid-cannot-be-authored`) as the
  recourse; U1's refusals (valence, in-band joint, slit), passed up;
  and a resolution outside an evaluation, as the trace forms refuse
  (`crate::trace::TraceStepFault::Unevaluated`).
- `tests/switch_program_vocabulary.rs` and `LoopProgram::ALL_NAMES`
  carry the new form.

## Where, by name, and how big

- `crates/editor-core/src/program.rs`: `LoopProgram`,
  `authored_steps`, `resolve_with`, `loop_shape`, `shape`, `drawn`,
  `partition`, `pieces`; 11 `LoopProgram::Rectangle`
  match sites, so about as many arms.
- `crates/editor-core/src/step_handle.rs` (1 site),
  `crates/viewer/src/pane/profile.rs` (1) and `crates/viewer/src/sketch.rs`
  (3): exhaustive matches that break at compile. In the viewer the
  arms show the loop and offer no handle on its pieces; the click is
  U3.
- `crates/editor-core/src/eval/wire/trace.rs`: `drawn_in` reads the
  frame's face only as a plane today (`eval/wire/pose.rs`'s
  `on_frame`, through `read_off(.., K::Plane, ..)`); the lowering needs
  the face's body and key at the lane (`select_one`, `read_named_body`,
  as the traced faces are read there), carried in `Drawn` and in
  `crate::trace::Traces`.
- Names: `ProfileEdgeRef` / `ProfileVertexRef` sites in
  `names/role.rs` (3), `names/words.rs` (2), `names/nest.rs` (1),
  `refactor.rs` (3), `eval/anchor.rs` (1), `eval/mod.rs` (1),
  `coincide/stated.rs`, `resolve/mod.rs`, and
  `crates/pncad-py/src/py/step.rs` (1, PYDOOR's ground, an arm only).
  `eval/anchor.rs`'s walk maps each replayed piece to its authored step
  by index (`steps.get(p.step)`); a `Boundary` step draws many pieces,
  so the lowering must hand that walk the source edge of each.
- Persist: `crates/editor-core/src/persist/wire.rs` and `check.rs`.
- `crates/editor-core/src/names/README.md` N1 gains the locator; the
  `DrawnOn` and `ProfileProgram` docs in `program.rs` say a profile on a
  face's chart may hold its loops. Both describe code this unit lands.

## First checks, before building

1. **A rim's name through a keyway.** The ruled example is that a
   keyway cut later is in the loop. For `Outer` that holds by reading.
   For a hole named `Through(rim)`, a keyway through the bore splits the
   rim edge: does the `Edge` read then resolve to one successor, or
   refuse N5 `Ambiguous`? Build it first. If it refuses, the ruled
   sentence "a lost face name or hole edge refuses typed" still holds,
   but Ev's worked example (the elbow keyed through its bore) does not:
   **stop and report**; it is a question for Ev, not a naming change to
   improvise.
2. **The lane pass reads the f64 pass's loop.** The structure is chosen
   at `f64` and the lane replays guided (`eval/wire/trace.rs` module
   docs). Check that the lane's body walks to the same edges in the same
   order (by stable name, not by `EdgeKey`), and that the `Sym` replay's
   vertex points and carrier centres reach the lowering without a
   `from_f64` site. If the lane's walk can differ from the witness's,
   stop and report.
3. **The static doors.** `ProfileProgram::shape`, `partition`
   and `pieces` answer without an evaluation, and a
   `SetProgram` that keeps named steps calls `partition` (`edit.rs`,
   the `Reshaped` door). A `Boundary` loop's pieces are not known
   without the body. How those doors answer for it is listed as an open
   question in `work/faceloop/plan.md`; settle it with the orchestrator
   before writing them, do not pick one.

## Left for later units

- The click: `a-click-on-an-edge-of-the-sketched-face-writes-its-loop`
  (VSEAM, U3).
- Python: `a-faces-loop-has-no-python-spelling` (PYDOOR).
- Part of an outline, or a section where no edge exists:
  `part-of-an-outline-or-a-section-where-no-edge-exists-has-no-profile-form`
  (PROFILE, `design`).
- The revolve's refusal for one heading:
  `work/lathe/a-revolve-refuses-a-profile-on-one-side-of-its-axis-as-across-it.md`.
  The union of pipe and elbow:
  `work/heldrecords/a-pipe-does-not-union-with-an-elbow-revolved-off-its-own-cap.md`.

## Ground crossed, and who is told

`python3 scripts/work.py territory --files -` on the list above:
`program.rs`, `persist/check.rs` (DOCTAIL, SELFREF); `edit.rs`,
`persist/wire.rs`, `resolve/mod.rs` (DOCTAIL); `eval/mod.rs`,
`eval/anchor.rs` (BORDERS, TALLY); `eval/wire/trace.rs` (TALLY);
`names/role.rs` (DOCTAIL, REFS); `names/words.rs` (REFS);
`names/README.md` (BORDERS, REFS); `coincide/stated.rs` (COINCIDE);
`viewer/src/*` (CHROME, VSEAM); `pncad-py` (PYDOOR). Coupled, so owed
an announcement while live: **SELFREF**, which adds document reads to
the same resolve hop (`resolve_with`, `Traces`); **PROFILE**
(its PR 7251 build is done: at a smooth joint this lowering writes
`Step::Tangent`, then `Step::LineTo` or `Step::ArcTo(End)`); **REFS** and **DOCTAIL** for the
locator variant; the away channel for the persist schema.

## Rows it closes or changes

With U3, it closes the parent row. It makes the elbow a body;
LATHE's and HELDRECORDS's rows above stay open and are what still
refuses.

## Review

**Dual**, difficulty **H**: a persisted form and a persisted name
variant (names are forever), and a lowering read at three lanes whose
joints must never be re-decided.

## 2026-12-20: unparked, U1 closed (cross-program sitting)

U1 closed on `faceloop/joint-off-the-body` (`topo::face_loop_joints`;
its `## Closed` has the first check's measurements), so this row is no
longer parked on it. Plan question 4 is settled by that check: a
sweep stores `TangentIntersection` at a drawn tangent joint, read at
every lane including `Sym<Interval>` over a box of width. The plan's
questions 1–3 are still open on it, hence `design: true`. The joint
read reaches a filleted body at every lane, `Sym<Interval>` over a box of
width among them.

## 2026-12-26: what moved under this spec

Where this section and the body above differ, this section holds.

- **The elbow revolves on both headings.** Its union with the pipe builds
  where the bend leaves the pipe (heading −π/2 with −π/2, +π/2 with +π/2) and
  refuses where it runs back into it, which is
  `work/tang/a-nested-rim-whose-bend-changes-sign-has-no-overlap-arm.md`'s.
  The rows assert the revolve on both headings, and the union on a pose
  that builds.
- **An ellipse edge lowers.** The profile has `ellipse` and
  `ellipse_to`, so an ellipse is no refusal; a spline or a spiric is.
- **The extrude of an ellipse edge** refuses its wall today, so a lowered
  ellipse is asserted on the profile and not on a sweep of it.

## 2026-12-26: first checks 1 and 2, measured

`crates/editor-core/tests/a_faces_loop_as_a_reader_meets_it.rs` holds what is
said here to be kept.

- **One keyway anywhere in a bore leaves neither arc of its rim its name**
  (kept). The rim is two arcs with two vertices in common. The cut leaves two
  edges at a vertex that it does not reach, and joins the arcs across it, so
  both are part of one `Merged` edge. A slot that takes both vertices in one
  cut leaves both arcs their names.
- **Where the rim is one closed edge** (kept, on a pipe revolved a full
  turn), one keyway leaves its name, and two divide it, and it refuses. PR
  7454 makes a drawn circle such an edge.
- **The table says where every stretch went** past a cut, a fillet and a
  shell, a stretch that is part of a longer edge included (`Left`,
  `crates/editor-core/src/names/table.rs`). Past a union it does not, and
  where the union itself made the cut there is no record at all
  (`work/refs/a-shortened-edge-loses-its-selection-past-a-union-or-an-intersect.md`).
  `NameTable::stretches_of` does not say which of these it is.
- **A rib across a hole** (kept) leaves two holes. A side that it misses
  keeps its edge, in one of them. A side that it cuts has a stretch in each.
- **Every lane walks the same loop** (kept): the same names, order and first
  edge at `f64`, `Interval`, `Sym<Interval>` over a box, and the replay. The
  order and the direction are guaranteed (`CycleLoop::cycle`; tier 3's check
  6). The first edge is not, and a ring's index moves when a hole is put in
  before it, so nothing may read either.
- **The lowering's reads hold no constant**: a vertex's point and a
  carrier's centre and radius are terms in the document's variables (kept).
  The radius is on the certified carrier (`Curve3::Circle`), and not in
  `edge_pose`, as the body above has it. `body_to_sketch` was not run.
- **An arc after a smooth joint is written about its centre** (kept):
  `.tangent()` then `arc_to(Center { .. })` passes at every lane, and over a
  box of ±1e-3 on the filleted box. `arc_to(End { .. })` is undecided there,
  since each arc then derives its centre from the one before.

## The design

Ev approved how a hole is found and what is swept from a loop is named by
(PR 11399, 2026-12-26: "cool, this sounds good!"). The rest is the build's.
Two designers weighed it (reports on
`analysis/design-fork/a-face-loops-pieces-and-the-static-doors`). Where this
section and the body above differ, this section holds. What a name cites, and
how a hole is found, is `crates/editor-core/src/names/README.md` (N1, "a
face's own loop"; N5).

- **The stored form.** An entry of `ProfileProgram::loops` is one of three: a
  loop drawn in steps, a block of one, or a face's loop, `Outline` or
  `Hole { edge }`. The block moves out of `LoopProgram`, and `NestedBlock`
  goes, since a block in a block can no longer be written. The hole's edge is
  an `Edge` selection read held in the entry, at a seat of its own. A face's
  loop has one step id. The persist channel is told.
- **Without the body.** `partition` holds the step as the body's to list: it
  `denotes` any piece, wall or corner of that step that is said by edges, and
  no drawn role of it, as it holds a block's member. So `reshaped` and `took`
  take nothing from a kept step, and a dropped one is `Took::Step`. `pieces`
  refuses typed outside an evaluation; the evaluated profile answers.
  `structure` has no caller outside tests, and goes.
- **The doors refuse** a face's loop on a profile that is not drawn on a
  face's chart, in a path, and a hole's edge selected on another body than the
  chart's face. **Evaluation refuses** a hole by N5's rule; an edge of the
  outline, naming `Outline`; a spline or a spiric; and what the joint read
  refuses.
- **The locators.** `ProfileEdgeRef::Edge { step, edge }`, `edge` cited by
  `edge_line`, with its ends where another edge of the face lies on that line
  or a merged edge there lists it (`NameTable::sets_listing`); a closed edge
  is cited bare. `ProfileVertexRef::Between { step, from, to }`, both by their
  lines and in the walk's order; two corners that spell alike tie. A run of
  pieces on one carrier is a set, in name order (NS1).
- **A merged edge in a run.** A wall off two arcs of one bore holds both. Once
  a keyway joins the arcs, its one edge is `Merged` of the two. Spell the wall
  by the constituents, so that it keeps its name; N3 already reads a run and
  a `Merged` alike. Not weighed by the designers: the lane checks it.
- **The hole's read** needs the record in full: which edges hold a stretch,
  each with whether it holds more, and whether one was not followed.
  `stretches_of` answers only the first.
- **The lowering.** `circle` or `ellipse` for a closed edge. Otherwise
  `line_to`, `arc_to(Center { .. })` and `ellipse_to`, each on the edge's own
  carrier, after `.tangent()` where the joint is smooth and `.cusp()` where
  it is a cusp, so `face_loop_joints` answers a cusp as a third kind. The
  seam cannot declare a cusp, so the walk starts at another joint, and a loop
  whose joints are all cusps refuses. No answer reads where the walk starts.

- **Offers.** Where a side is divided, a selection of its old wall refuses and
  is offered the walls off the side's parts. N5 offers a face only a merge or
  an undivided parent today, so this is the unit's to add.

**Checks for the lane.** A mirrored body upstream reverses the walk, which
swaps the two corners of a two-sided loop unless the mirror marks its names
(N1, *Not yet*). The profile's memo key has to feel its pieces' edge names.
The first pass has to read the nominal bodies for a face's loop, as it does
where `reads_a_trace()`. `BandCut(e)` is not read through by `edge_line`:
find whether a planar face's side can be one.

**Left out**: a side as a revolve's line
(`a-side-of-a-faces-loop-is-no-line-for-a-revolve`).

## Read 2026-12-26 (nothing run)

Can a planar face's side be a `BandCut`? Likely yes. `RoleSeg::BandCut`'s own
doc (`crates/editor-core/src/names/role.rs`) calls it the surviving piece of a
source edge the band's trimline cut, "on a ruled band a cap rim edge", and
`emit_blend.rs` names every edge of the blend record's `meridian_remnants` so.
A planar cap bounded by such a rim edge then has it as a side: a block with
one upright edge filleted should be the plain case.
`wrapped_edge_of!` (`role.rs`) lists `From`, `SplitFragment`, `Member` and
`Copy`, so `edge_line` stops at `BandCut` and gives a line other than the
uncut edge's. So a profile that cites such a side by `edge_line` changes its
name when the blend is put in or taken out.
Next step: a row with that block, a profile on its cap, and the fillet
suppressed and restored.

## Closed

2026-12-26. An entry of `ProfileProgram::loops` may be
`LoopEntry::OfFace(FaceLoop)`, `Outline` or `Hole { edge }`
(`crates/editor-core/src/face_loop.rs`), lowered at each lane by
`eval/wire/face_loop.rs`. `crates/editor-core/tests/a_profile_holds_its_faces_own_loop.rs`
holds the elbow, its union with the pipe, and the keyed elbow, one keyway and
three.

What the checks for the lane found:

- **`BandCut(e)` is a side of a filleted face**, so a wall cites the edge
  through it (`names::side_line`).
- **A mirror does swap the corners of a loop of two sides**, filed as
  `a-mirrored-faces-two-sided-loop-swaps-its-corners-names` (REFS).
- **The memo key feels the edges' names**, and the first pass reads the
  nominal bodies (`ProfileProgram::reads_a_face`). Both have tests.
- **A wall over two arcs of one bore keeps its name** when a keyway joins the
  arcs, since a joined edge is spelled by the edges it was made from.

Filed too: `a-profile-holding-a-hole-cannot-move-to-another-body`. A refusal
that the spec does not list is `PartlyOff`, where part of the hole's edge is
no longer on the face.
