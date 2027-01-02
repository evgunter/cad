//! The curated common surface: `use pncad::prelude::*;`.
//!
//! The inventory is *measured*, not chosen by taste. It is what the
//! tour scenes, the STEP-export corpus, and the
//! document-layer corpus actually import — the authoring vocabulary a
//! model needs on the way from a coordinate table to an exported
//! solid. Everything the corpus reaches for less than corpus-wide
//! stays one module hop away (`pncad::topo::…`), which keeps the
//! glob import small enough to be honest about what it brings in.
//!
//! **What guards that, and what does not** (issue #667's Q6). SUFFICIENCY
//! is guarded: `pncad/tests/all.rs` authors the whole ladder — profile,
//! body, booleans, validate, mesh, export — through the prelude ALONE, so
//! a name dropped from this list that a journey still needs fails to
//! compile there. MINIMALITY is not.
//!
//! The shape of it follows the user journey the tour documents:
//!
//! 1. **Numbers and frames** — points, vectors, transforms,
//!    tolerance, the decision `Band` the refusals quote, and the
//!    f64-first constructors
//!    from [`crate::authoring`] so no literal needs `from_f64`.
//! 2. **Author a profile** — the PATHS lattice, loops, sketch planes.
//! 3. **Build a body** — extrude, revolve, loft, fillet. The sweeps along a path
//!    and along a screw are `pncad::sweep`'s.
//! 4. **Combine** — the Boolean operations and their declarations.
//! 5. **Validate** — tiers 1→2→3, the ladder as the journey.
//! 6. **Measure** — mass properties.
//! 7. **Tessellate and export** — mesh, STL, STEP.
//! 8. **Or drive the document layer** — `Doc`, `DocEdit`, `evaluate`.

// --- 1. Numbers and frames ------------------------------------
pub use crate::authoring::{p2, p3, polygon, real, v2, v3, validated};
// `Band`/`BandError` are here because the verbs' typed refusals quote
// them: a caller that matches `BlendError::Band` (this prelude) or
// `ShellError::Band` (reachable as `pncad::topo::ShellError`, through
// the `topo` re-export) has to be able to name what the arm
// carries. No prelude operation
// TAKES a band — every kernel verb derives `Band::linear(tol)` from the
// tolerance witness at its own entry (ε as the coincidence threshold,
// K·ε as the escalation threshold), so a band is a thing the user reads
// out of a refusal, not a thing the user supplies. Constructing one
// directly (`Band::new`, `Band::angular_at`) is a geometry-layer move.
// `Tol` is here for a different reason one rung down: it is the first
// argument of every authoring call that decides anything, and a
// prelude that cannot name it is a prelude you cannot author from.
// `Tol::try_witness()` is the one line a program writes before modelling
// — see `crate::tolerance`.
//
// **`BandField` is NOT here, and that is a measured decision, not an
// oversight.** It is `BandError::InvalidValue`'s discriminant, so it
// looks exactly like the payloads groups 3, 5 and 9 carry beside
// their refusals. What makes it different is that the discriminant is
// CONSTANT at this boundary:
//
// Every kernel verb derives its band from `Band::linear(tol)` at its
// own entry (the paragraph above), which is `Band::new(ε, K·ε)`.
// `Tol`'s invariant is `geom_core::tolerance::admissible`: ε finite and
// positive, K finite, so `Band::new`'s `zero` check cannot fire —
// the only `InvalidValue` reachable from a prelude door is
// `field: Escalate`, the K·ε overflow residue that `Band::linear`'s
// own docs call unreachable for any physically meaningful tolerance.
// The other producer, `Band::angular_at`, has no caller anywhere in
// the workspace outside `geom_core`'s OWN tests — no kernel verb
// reaches it — and `Band::new` is called directly only in
// geometry-layer interiors and test fixtures. `geom_core`'s
// `band_tolerance` test is worth naming rather than waving at: it is
// the one place `angular_at`'s overflow residue is exercised, and it
// lands on `field: Escalate` too.
//
// So a curated `BandField` would publish a two-arm type whose only
// use here is comparison against a value it always has. A curated
// payload earns its place when its arms are different facts about the
// model and a caller branches on which; `BandField`'s two arms
// collapse to one reachable fact, and the field's name is already in
// the refusal's own `Display` prose. A caller who really does
// construct a band directly has left the prelude for the geometry
// layer by definition, and there `Band`, `BandError` and `BandField`
// sit at ONE root together (`pncad::geom_core`) — contract clause 1,
// one crate, one path.
//
// **The discriminant is READ at a boundary and still not variable**,
// which is the distinction this argument turns on. `geom_core`'s own
// `FrameError::Band` crosses to Python with the field's word beside
// it, so a consumer does see `zero` or `escalate` spelled out; every
// producer that reaches that crossing is `Band::linear`, whose `zero`
// check cannot fire under `Tol`'s invariant, so the two arms the
// crossing maps are an exhaustive match's drift alarm and not two
// reachable facts. A word that can be read and never seen to change
// is not a discriminant a caller branches on.
//
// This flips when `field: Zero` becomes reachable — a kernel caller
// of `Band::angular_at`, where `ε/lever_arm` underflows to zero for a
// large enough arm, or a door that takes a band's thresholds from its
// caller. Stated so the next curation pass re-measures rather than
// re-deriving.
//
// **`Indeterminate` IS here, and the count is the argument.** It is
// the two-tolerance escalation payload (D4 ¶1 addendum): the thing a
// refusal carries when the kernel could not certify a sign at the
// tolerance it was given. ELEVEN prelude-curated refusals carry it
// — `BlendError`, `BooleanError`, `ContactRefusal`, `ExtrudeError`,
// `LoftError`, `PathError`, `ProfileError`,
// `RevolveError`, `SelectRefusal`, `TubeError`, `ValidationError` —
// against one carrier for the payload CUR3 carried and one apiece
// for CUR4's four. (`geom_core::UnitVec3Error`, the unit-vector
// witness's refusal, and `geom_core::OrthonormalizeError`, the frame
// witness's, carry it too and are reached at `pncad::geom_core`
// beside the types they refuse for, not through this prelude —
// kernel types' refusals, not curated façade names.) A caller holding an
// `Escalated` arm out of any of them reads `band` off it to decide
// whether tightening ε would help, and could not name what it was
// holding without a module hop.
//
// **`MarginDiag` IS here, and the measurement is the argument.** It
// is `Indeterminate::margin`'s type: the in-band value, the enclosure
// that straddles the boundary, or the fact that the margin was
// poisoned. A door projects the escalation's own SHAPE —
// `geom_core`'s `FrameError::Degenerate` carries an
// `Option<Indeterminate>`, and the Python frame constructors fork on
// the margin's arm to publish it: `margin` for a value,
// `margin_low`/`margin_high` for an enclosure, neither for a poisoned
// one, beside the band's `zero` and `escalate` and the deciding
// `predicate`. The discriminant is read at a boundary and it varies,
// which is what `BandField` one payload over is not.
//
// **Reading the arm is not branching on the margin**, and that
// distinction is the type's own. What the escalation contract forbids
// is recovering the margin to make the sign decision the classifier
// refused; what the three arms separate is whether there was a number
// at all, and `MarginDiag::kind` reads them as a `MarginKind`, which
// carries none (the numbers leave only through the type's one named
// error-text door). A value says the margin landed in the band, or was
// decided on a side the decision does not pass; an enclosure says a
// certified bracket straddles, which is the subdivision driver's lever,
// or was decided likewise; a poisoned margin says nothing was measured,
// and it is the one arm none of `COINCIDENCE_RECOURSE`'s three levers
// answers. Different next moves, off a struct this list already
// carries.
//
// So the rung under a carried struct is carried too: a caller holding
// an `Escalated` arm out of any of the twelve reads `band`,
// `predicate` and `margin` — and the margin's kind — by bare name in
// one import. `Indeterminate`, `MarginDiag`, `MarginKind` and `Band`
// sit at ONE root together
// (`pncad::geom_core`) for anyone who prefers the module path — a
// longer path, never a second crate.
//
// This flips back if the escalation's shape stops being projected
// anywhere, so that every consumer of every carried refusal reads the
// margin out of the kernel's prose again: then the type is telemetry
// with no consumer, which is what a curated list does not publish.
pub use geom_core::{
    Affine3, Band, BandError, Indeterminate, MarginDiag, MarginKind, Mat3, Point2, Point3, Real,
    RigidMotion, Tol, Tolerance, Vec2, Vec3, decisions,
};
// The D6 quantity layer: value types, unit constants
// (`25.0 * MM`), and the display formatter. NAME DISCIPLINE: this
// `Length` is the API-boundary quantity newtype; the kernel-internal
// classify-seam margin type is `geom_core::predicate::Margin<T>`
// (renamed from `Length<T>`), which has never been prelude
// surface and must not become it. Scope: the prelude carries the
// value types + the six unit constants + the formatter; the unit
// TABLE itself and the prefix data (`UNITS`, `unit_by_symbol`,
// `MILLI`, `CENTI`, `ONE`) stay one module hop away at
// `pncad::quantity`, per the corpus-measured prelude rule (module
// docs above).
// `WrittenLength`/`WrittenAngle` are value types by the same rule and
// ride here for the same reason `Length` does: they are what an
// authored quantity IS at this boundary — a magnitude plus the
// notation it was written in — and `Formula::written_length` is the door
// they open, which is how a library recipe records `300 mm` rather
// than `0.3` for a reader to interpret.
pub use quantity::{
    Angle, AngleUnit, CM, Count, DEG, FmtQuantityError, IN, Length, LengthUnit, M, MM, PI, RAD,
    WrittenAngle, WrittenLength, fmt_angle, fmt_length,
};

// --- 2. Profile authoring -------------------------------------
// NAMEABLE, NOT MINTABLE:
// `ProfileLoop` stays here because read-back hands it back and
// `ProfileError` payloads point into it, and `ConstructedLoop` because
// `validated` and `polygon` take and return one — a prelude user must be
// able to name what the ladder passes around. What left is the raw
// MINTING tier:
// `ProfileLoop::new`/`polygon` live on `profile::RawLoop`, which is a
// FIXTURE door behind that crate's `test-support` feature — absent from
// every shipped build, so there is nothing here to decline. Loops are
// authored through the lattice below, and a table that already exists
// crosses scalars through `ProfileLoop`'s walk.
pub use ::profile::{
    ArcSweep, ConstructedLoop, FilletLegShape, Profile, ProfileError, ProfileLoop, SegmentKind,
    SketchPlane, ValidatedLoop, ValidatedProfile, bulge_from_center, bulge_from_via,
};
// The PATHS authoring algebra: `start` (a chain's entry), `circle` (the
// one-step closed-carrier program form) and the §2c spec modes the one
// `arc_to(spec)` leg and the fused fillet family dispatch through
// (`Bulge`/`Via`/`Center`/`Radius`/`Sweep`/`ArcLen`/`End` + the `ArcSide`
// bit), with the states an arc arrival can leave the chain in. `ClosedLoop`
// and `circle_split` belong to this group because a closing verb RETURNS a
// `ClosedLoop`, so a prelude user could hold the value and not name its type
// (and `OpenPath` for the same reason: `.end(tol)` returns one); and
// `circle_split` is the declared-subdivision carrier the boss corpus authors
// with (the `bossplate` scene's three-arc rim IS one), so `circle` alone left
// half of the closed-carrier vocabulary a crate away; `ellipse` and
// `rectangle` are the other complete-loop forms, beside them.
pub use ::profile::{
    ArcLen, ArcSide, ArrivesTangent, Bulge, Center, ClosedLoop, CornerReason, CornerRefusal,
    CornerWindow, End, LineTarget, OntoTarget, Open, OpenPath, PartialPath, PathError,
    PathNoCornerReason, Radius, Start, Sweep, Via, circle, circle_split, ellipse, rectangle, start,
};
// **The profile refusals' own payload vocabulary**, carried beside
// the refusals for the reason the blend four ride in group 3: a
// curated list owes MATCHABILITY and not only nameability, and
// `ProfileError`, `CornerReason` and `PathError` are on this list
// while the types their arms carry were not.
//
// The reach is the SHORT one here, and that changes nothing. The
// profile layer is curated name by name rather than re-exported
// whole, so every name below has always been spellable as
// `pncad::profile::…` and contract clause 1 was met. What was not met
// is that a caller holding a prelude-carried refusal could not branch
// on what its arms say without leaving the prelude, and a one-module
// hop fails that exactly as a three-module one does.
//
// What each one decides:
//
// - `ContactKind` is `NonSimple`'s: a transversal crossing, an
//   isolated endpoint touch, or a shared sub-locus of positive
//   length. Three self-intersections with three repairs, and the arm
//   is the only place the profile says which.
// - `EscalationSite` is `ProfileError::Escalated`'s: which decision
//   could not be made — one segment, a segment PAIR, or a loop's
//   orientation. All three are facts about the authored geometry, and
//   a caller that cannot name the site cannot act on the refusal. The
//   fillet construction is NOT among them: its gates leave through
//   `PathError::Escalated`, whose site is `EscalatedAt`.
// - `Gate` is what every escalation arm carries: the closed decision
//   whose subject and ending the refusal states, and `EscalatedAt` the
//   path door's site for one. `ArcRead` is which read of a constructed
//   arc missed, in `PathError`'s two read-back arms.
// - `SegmentRef` is the rung under that one, and under every other arm
//   that refuses a segment: one that is refused by itself carries one, and
//   `NonSimple` and `TangentialContact` two apiece. It is where in
//   the INPUT profile a refusal points — a loop index and a segment
//   index, in the input's own ordering — so a caller that cannot name
//   it cannot hold the site it was handed.
// - `ArcCheck` is `InconsistentArc`'s and `ArcBelowSceneResolution`'s:
//   which of the three consistency conditions a stored arc failed
//   against its vertices — its start off the carrier, its sweep landing
//   off its end, or its sweep out of range — or which one read a
//   difference the scene could not resolve. Three conditions, and those
//   arms are the only place the profile says which.
// - `FilletLeg` is which side of a corner a fillet did not fit,
//   incoming or outgoing: `CornerReason` names it in two arms and
//   `PathError` in a third, and it is the one thing a caller
//   shortens.
// - `FilletLegCarrier` is that side's carrier kind, and it decides
//   the UNITS of the numbers beside it — a straight leg's setback and
//   extent are linear distances, a circular leg's are arc lengths —
//   with the carrier radius and the angular margin riding on the arc
//   arm and on no other.
// - `NoCornerReason` is `NoTangentCircle`'s, and it closes a PAIR
//   this list carried one half of. `PathNoCornerReason` above is the
//   lattice door's own no-corner refusal and has been curated all
//   along; this is the fillet constructor's, one door over, with the
//   same shape and different conditions. Carrying one of the two and
//   not the other is the inconsistency, not the reach.
// - `LeveredTurn` is the payload of `PathNoCornerReason::TurnWithinTolerance`
//   and of `PathError`'s junction and seam turn refusals: a turn's sine
//   and cosine and the length it was levered by. `TurnLever` is its
//   lever kind — the shorter leg's arm or the anchors' separation — and
//   so which length the caller moves.
// - `DirectionBoundBy` is `PathError::DepartureOffDirection`'s: what
//   bound the direction that the leg leaves otherwise than along, and
//   so which step the way out changes.
//
// **`Step` is NOT here, and that is measured — the `MappedCurve`
// argument in group 4 read on a value rather than on a refusal.** It
// is `ClosedLoop::program`'s element type: one recorded authoring
// verb, of which a closing verb hands back a whole `Vec`. What
// settles it is that the RECORDING half of this layer is uncarried
// WHOLE. `replay` — the door that consumes a program — is not here,
// and neither is the refusal it returns, the verb and tip vocabulary
// its arms name, nor the structure record `ClosedLoop` carries in its
// third field. Carrying the element type alone would make one field
// nameable and leave every door that does anything with it a module
// hop away, which is the blend rung's fourth name in reverse.
//
// `ProfileError::Structure`'s payload is that same fence seen from
// the refusal side and stays out with it: a guided validation is what
// produces one, the guided doors and the record they replay are the
// recording half, and the unguided validation this list authors has
// no record to disagree with.
//
// This flips if a door on this list ever takes or returns a recorded
// program. The rung is then carried WHOLE — the step, the verb, the
// arrival data its arms name and the replay refusal — because the
// element type is the last thing a replay caller needs and not the
// first. Stated so the next curation pass re-measures rather than
// re-derives.
pub use ::profile::{
    ArcCheck, ArcRead, ContactKind, DirectionBoundBy, EscalatedAt, EscalationSite, FilletLeg,
    FilletLegCarrier, Gate, LeveredTurn, NoCornerReason, SegmentRef, TurnLever,
};

// --- 3. The four body operations ------------------------------
pub use sweep::blend::{BlendError, Filleted, fillet_edges};
// The fillet's ruled sibling shares its refusal vocabulary
// (`BlendError`, above): one verb, one edge-blend front door, the
// band the only difference.
pub use sweep::chamfer::{Chamfered, chamfer_edges};
// `BlendKind` names WHICH blend a shared refusal came from — the
// recipe layer's `Node::Chamfer` and `Node::Fillet` carry one kernel
// error type between them, so the discriminant has to cross with it.
// `BlendRefusal` is how it crosses at the kernel doors: the refusal
// both `fillet_edges` and `chamfer_edges` return, the verb attached
// once around the shared verb-neutral error.
pub use sweep::blend::{BlendKind, BlendRefusal};
// **The blend refusal's own payload vocabulary**, carried beside the
// refusal for the reason every carried refusal's payload rides
// beside it: a curated list owes MATCHABILITY, not just
// nameability, and `BlendError` is on this list while the types its
// arms carry were not.
//
// The reach is worse here than for a payload at `topo`'s root, which
// `pncad::topo::` names; `sweep` re-exports NOTHING from `blend`, so without this line the
// only spelling is a longer one, `pncad::sweep::blend::Convexity`.
// Contract clause 1 was met (one crate, a longer path); what was not
// met is that a caller holding a prelude-curated `BlendError` could
// not branch on what its arms say.
//
// What each one decides, which is why matchability is worth carrying
// each:
//
// - `UnbuiltEnd` is `BlendError::UnbuiltEnd`'s whole content: why a
//   band's end is not built, one tag per reason, each carrying its own
//   site. A valence-4 vertex says "end the band at a flat-faced
//   trivalent corner"; a seam says "ask for the rim whole", a door that
//   EXISTS; a tangent run-out names the edge the run goes on into, whose
//   request carries the band on. Different recourses, so a caller
//   branches, which
//   is exactly CUR3's test. What a built end IS stays the blend's own:
//   no end-kind type is public.
// - `UnbuiltRun` is `BlendError::UnbuiltRun`'s: how the walls' seams, or
//   another edge, meet a closed edge in a way that is not carved. Most ask
//   for a wall drawn with its seam elsewhere, two for another order of
//   making, and one for an edge left out.
// - `OddEdge` is the run-out's payload at a vertex whose edges round
//   both ways: the edge that rounds the other way, and its convexity.
// - `BlendSite` is `Escalated`'s: link, joint, or the chain whole —
//   the payload half of the two-tolerance shape (D4 ¶1 addendum).
// - `BlendDecision` is `Escalated`'s too: the question that could not
//   be taken, which alone decides the refusal's recourse.
// - `BlendSizeRefusal` is `Size`'s: a number that is no size, or a
//   size the band decides zero — one asks for a positive or finite
//   number, the other for a larger one.
// - `Breach` is `BodyNotIntact`'s: a key that did not resolve, a walk
//   that did not close, construction scaffolding, a degenerate stored
//   carrier, or keys that disagree with the blend's reading — the
//   cause the refusal states, and the one a bug report needs.
// - `Convexity` is `ConvexitySignFlip`'s: which way the chain's
//   material wedge turns. It is NOT one of the three the CUR3 bank
//   named — the struct-payload sweep found it — and leaving it out
//   would ship a `BlendError` matchable in three arms and not the
//   fourth.
// - `UnsettledWedge` is `WedgeUnsettled`'s: whether the edge's wedge,
//   read whole, escalated at a station, disagreed between stations, or
//   is the lamina — each its own recourse.
// - `ClassifiedMargin` is every definite refusal's margin: the reading,
//   the band it was judged against, the predicate that judged it and
//   the `Sign` it decided, which a caller reads to tell a refusal a
//   tighter tolerance would pass (a decided Zero) from one past the
//   band. `Sign` rides with it for that branch.
// - `PairMiss` is `SpineUnsupported`'s and `ChamferArmUnsupported`'s:
//   whether the pair's kinds have no arm, or its arm's supports were
//   decided off one axis, by how much.
// - `KnifeRefusal` is `KnifeEdge`'s: why the knife is not built.
// - `Ungrown`, its `UngrownWhy` and `GrowthEnd` are `Ungrown`'s: why no
//   blend of the size grows from the edge, and where, and whether that is
//   a fact of the edge or a limit of the reading.
// - `Meet` is where a link's faces meet, an edge or a line contact:
//   `BlendSite::Link`'s and the knife's, ball's, arms' and repeat's,
//   and the key a blend request names its sites by.
// - `ContactUnbuilt` is `ContactUnbuilt`'s: why a line contact's band
//   is not built.
// - `Crescent` is `BlendSite::Link`'s: which of a line contact's two
//   void crescents the link fills (the first on an edge).
// - `ClearanceFit` and its `Room` are `FaceClearanceUncertified`'s: the
//   setback against the room the face has for it, where the caller
//   measured them, and a size the door built in the refused one's place.
//   `BlendLever` is `BlendError::story`'s answer, the levers a caller
//   branches on to say what to change.
//
// The Python half of the CUR3 treatment does NOT apply to these, and
// that is measured rather than skipped: `BlendError` projects no arms
// into Python at all (`node_error_tag` reads the VERB, giving one
// `fillet`/`chamfer` tag for the whole refusal), so there is no tag
// here to split and none to pin. That the blend door is unprojected
// is #1479's census row, not this list's business.
pub use geom_core::Sign;
pub use sweep::blend::{
    BlendDecision, BlendLever, BlendSite, BlendSizeRefusal, Breach, ClassifiedMargin, ClearanceFit,
    ContactUnbuilt, Convexity, Crescent, GrowthEnd, KnifeRefusal, Meet, OddEdge, PairMiss, Room,
    UnbuiltEnd, UnbuiltRun, Ungrown, UngrownWhy, UnsettledWedge,
};
// **`RevolvedKind` is `Revolved::kind`**, and it is the same claim one
// value over: the payloads above are what a carried REFUSAL says, this
// is what a carried RESULT says, and a curated list owes matchability
// on both.
//
// `revolve` hands back a `Revolved` — the key bundle a downstream
// pass addresses the new body by — and its `kind` field is the
// ratified case split (the revolve module docs), which is not a label
// on one shape but two disjoint sets of handles. A `Partial`
// revolution has wedge CAPS (`start_cap`, `end_cap`) and both
// meridian chains; a `Full` one has no caps at all and one seam
// chain, its `wire` flag saying whether the profile touches the axis.
// So "which faces did my revolve make,
// and which can I fillet" is answered by branching on this
// discriminant and by nothing else: the fields are not `Option`s on
// one struct that a caller could probe, they are arms.
//
// Every key kind the arms carry is already on this list (`FaceKey`,
// `EdgeKey`, group 4), so the rung under it closes here rather than
// stopping. And no Python tag moves: `Revolved` does not cross at all
// — Python speaks the document layer, where a revolve is a
// `Node.revolve` whose answer is a body — so there is nothing here to
// split or pin, the `BlendError` reading on a value rather than a
// refusal.
// `SideWall` and `BandWall` are `Extruded::walls` and `Revolved::bands`
// — the one wall per run of pieces each verb builds — so a caller
// reading those handles can name their element type. `Cavity` and
// `CavityOrigin` are `Revolved::cavities`' element and its key — which
// pocket, a hole loop or an axis gap, a cavity shell revolves — and
// `CavityOrigin` is also `RevolveError::VoidInsertion`'s subject, so a
// caller can match which cavity refused. `OneWall` is
// `Lofted::one_wall_junctions`' reason, why a wall–wall junction is
// stated on one wall, so a caller reading that record can match it.
// `Seam` is the element of `Lofted::seam_edges` and `joint_edges`.
// `LoftMatch` is an argument of `loft_body`, and `StrutEnd` what an author
// writes its struts with. `sweep_places` gives the planes of a loft along a
// curve.
pub use sweep::{
    BandWall, Cavity, CavityOrigin, ExtrudeError, ExtrudeSide, Extruded, Extrusion, LoftError,
    LoftMatch, Lofted, OneWall, Revolution, RevolveAxis, RevolveError, Revolved, RevolvedKind,
    Seam, SideWall, StrutEnd, TubeError, TubeWindow, extrude, loft_body, revolve, sweep_places,
    tube_along_arc, tube_along_arc_hollow,
};

// --- 4. Bodies and Booleans -----------------------------------
// `geom::SurfaceKind` rides here on purpose: it is the payload
// of `BooleanError::CurvedBooleanUnsupported`, so any code that
// matches on a curved-Boolean refusal needs it in the same breath as
// the error itself — the one-dependency contract's closure over
// error payloads (crate docs, contract clause 1).
pub use geom::SurfaceKind;
// `CarrierRelation` rides here because it is the verdict a
// `FlushFinding`'s evidence carries (SameOpposite = resting contact,
// SameOriented = flush walls), so code inspecting findings names it.
//
// **The KEY set is four, not three.** `VertexKey`, `EdgeKey` and
// `FaceKey` were here and `LoopKey` was not, and the missing one is
// named by a refusal this prelude already carries:
// `ValidationError::RingMeetsOuter` is `{ face: FaceKey, ring:
// LoopKey, contact: RingContact }`, and `RingContactEscalated` beside
// it carries a ring too. So the arm named three key types, two of
// which a prelude consumer could spell. The claim a key makes here is
// weaker than a payload enum's — a key is bound and passed on, never
// branched on — but the inconsistency was inside ONE group of this
// list rather than a rung below it, and it went unseen because
// `LoopKey` is minted by `slotmap::new_key_type!`: a scan of `pub
// struct` declarations cannot see a macro's output, so no payload
// sweep this façade has run could report it.
//
// **`EntityId` and `GeomRef` ride with the keys**, because they are
// what the same module means by "any entity" and "any geometry": the
// type-erased sums over those keys, which is the form a refusal
// reports a site in. `ReadbackError::Dangling`'s payload is an
// `EntityId`, and `BlendError` names an `EntityId` DIRECTLY in three
// arms — so a caller matching a prelude-carried refusal was binding
// a value whose type sits in this very group and could not spell it.
// The four key kinds neither sum reaches by a curated name
// (`SolidKey`, `ShellKey`, `HalfEdgeKey`, and the three geometry
// keys) are bound out of an arm and never branched on, and they are
// one module hop away at `pncad::topo::…` — the rung this list stops
// at, deliberately, for the reason CUR3 and CUR4 both stopped one
// rung out: what a curated list owes is the DISCRIMINANT, and both
// sums' discriminants are matchable now.
//
// **This is the `topo` seat's vocabulary and not the document
// layer's**, which is the distinction the arena-key seal is actually
// drawn on. `pncad::topo::query` answers keys from a `Body` and this
// group carries the keys it answers with; what does not cross is
// `editor-core`'s `EntityRef`/`EntityKey`/`Entry` — the document
// layer's (body index, key) pair and its name-table entry, which are
// body-lineage-scoped against the evaluation that minted them and
// which `pncad`'s own guard forbids naming.
//
// **`MappedCurve` and its discriminant `MappedSource` are NOT here,
// and that is measured — a further entry of the `BandField` family of
// payloads argued OUT of this list, and the first whose reason is the
// ARM rather than the payload.** `MappedCurve` is
// `EdgeDescription::Scaffold`'s payload: the sketch pushforward a D3
// scaffolding description carries, a struct of the `MappedSource` a
// reader would branch on and the sub-range the edge covers. The
// payload-rung sweep reaches `MappedSource` through that struct (its
// blind spot (k)) and pins it to this argument. Three measurements
// settle it.
//
// The arm is fenced to CONSTRUCTION and refused at rest. `Scaffold`
// is the transient door — a pushforward standing in for an edge whose
// surfaces do not exist yet — and tier 3 refuses one on any edge that
// has two adjacent faces (`ValidationError::ScaffoldAtRest`). This
// list carries the validation ladder in group 5, so the bodies a
// prelude consumer holds are the ones the ladder passed, and the arm
// names a state they do not occupy.
//
// Nothing here can state one either. The authoring form is
// `EdgeDescriptionSpec`, which no curated list names, so a façade
// caller can neither be handed a scaffold at rest nor write one. In
// the kernel the discriminant has consumers and every one of them is
// a re-MINT rather than a read — `transform`, the axial offset and
// `replace_face` each match `MappedSource`'s three arms to rebuild the
// same arm under a map — which is the construction half of the CUR3 rule, on
// the side of the boundary that owns the scaffolding.
//
// And the rung is uncarried WHOLE, not at one arm.
// `EdgeDescription::Chart` carries a `ChartCurve`, whose `pcurve`
// field is a four-arm `Pcurve` — a real discriminant a reader of an
// at-rest conventional edge would branch on — and neither is curated.
// Carrying `MappedSource` alone would make this refusal's read-back
// matchable at the fenced arm and not at the one every at-rest
// conventional edge actually has, which is the inconsistency the
// `Convexity` carriage in group 3 closed, in reverse.
//
// This flips if a door ever hands a caller the description of a
// TRANSIENT edge — the Euler scaffolding surface, which this façade
// does not expose. When it does, the rung is carried WHOLE
// (`ChartCurve`, `Pcurve`, `MappedCurve` and `MappedSource` together), because the
// fenced arm is the last one a reader needs and not the first.
// Stated so the next curation pass re-measures rather than
// re-deriving.
//
// **`CurveSelector` and `Structural` ARE here**: the discriminant a reader
// of an at-rest `Intersection` branches on. `SharedRow`'s payload is a
// `Pcurve`, which stays out on the argument above.
pub use geom_brep::CarrierRelation;
pub use topo::{
    AtRestBody, Backing, Body, BooleanBody, BooleanError, BooleanOp, BooleanResult,
    BooleanResultKind, Cited, Cites, ContactRecords, Curve3, CurveSelector, EdgeCarrierSite,
    EdgeDescription, EdgeKey, EntityId, FaceKey, GeomRef, LoopKey, Operand, PairRefusalSite,
    ScrewMeets, ShellOrientation, Structural, Surface, TransformError, VertexKey, intersect,
    subtract, transform_rigid, union,
};

// --- 5. The validation ladder ---------------------------------
// The tier-3′ census vocabulary rides with `ValidationError` for the
// group-9 reason again, and here the list was already half-persuaded:
// `ContactPair` — the record `ValidationError::ContactContradicted`
// names — has been curated (through `crate::select`)
// all along, so the surface already carried ONE payload of this
// refusal and left its siblings a module hop away. These are
// that inconsistency closed, not a new policy:
//
// - `CensusContact` is `UnrecordedContact`'s: which coincidence the
//   census found. The arms are not one fact — `EdgeFacePierce` is
//   interpenetration and undeclarable, while `EdgeEdgeOverlap` is
//   certifiable through the D3 reconstruction. A caller that cannot
//   tell them apart cannot tell "declare this" from "you cannot
//   declare this". `CrossingSideVerdict` is `EdgeEdgeCross`'s `side`,
//   carried with it: a same-side crossing is interpenetration, an
//   opposite-side one a contact, so it is that arm's discriminant.
// - `StaleDeclaration` is `StaleContactDeclaration`'s: which record
//   lost its witness, so which record to withdraw.
// - `RingContact` is `RingMeetsOuter`'s: vertex-on-vertex,
//   vertex-on-edge (either loop's vertex), edge-along-edge, two edges
//   meeting at a point, or two whole circles crossing or touching.
//   `RingPairContact` is `RingMeetsRing`'s: the same shapes between
//   two rings of one face.
// - `CensusSubject` is what `CensusUnsupported` and
//   `CensusLaneUnsupported` are ABOUT, and it is the sharpest of the
//   list because both of its payload types are already on it.
//   `Entity(EntityId)` and `FacePair(FaceKey, FaceKey)` are not two
//   spellings of one site: an entity subject is one carrier outside
//   the certifiable inventory, and the recourse is that carrier's —
//   simplify it, or certify it through a supported lane. A face PAIR
//   is a candidate CONTACT, and its recourse is the declaration
//   protocol: declare the coincidence, or separate the two faces.
//   The pair is also unordered as a subject (its `PartialEq` says so
//   rather than deriving the arena's order), which is a fact a caller
//   resolving a refusal against its own records has to have. So the
//   discriminant is the whole of what these two arms say, and until
//   it was carried it was the ONLY thing between a caller and a
//   subject whose parts this list already spelled.
//
// THE RUNG BELOW IS CARRIED TOO, and where it stops is one further
// down. `CensusContact::ConformalPatch` and `FaceFaceTangent` carry a
// `topo::ContactFinding`, which rides in group 9 with the rest of the
// contact vocabulary; `ReadbackError::Dangling` carries an
// `EntityId`, which rides in group 4 with the keys it sums over. What
// this list still stops at is the rung under THOSE — a
// `ContactFinding` is a `ContactPair`, already here, a `CensusSubject` is an `EntityId` or two
// `FaceKey`s, all three already here, and the sums' remaining key
// kinds are bound out of an arm and never branched on. The rule is
// unchanged and only
// the reach moved: a caller binds a payload and branches on the
// DISCRIMINANT, and every discriminant these refusals name is
// spellable from this list, save `ContactContradicted`'s verdict and
// `MaterialOnBothSides`'s ruling (`topo::ContactVerdict`,
// `topo::TangentRuling`, filed:
// `work/bind/payload-rungs-behind-struct-payloads.md`).
//
// All four cross to Python as well, and this list is what made that
// spellable. `ValidationError.findings` carries one word per failure —
// the arm, plus `CensusContact` as `contact_kind`, `CensusSubject` as
// `subject_kind` with the entity's and the pair's kinds beside it, `StaleDeclaration`
// as `stale_kind` and `RingContact` as `ring_contact_kind` — so the
// asymmetry these entries were written under, a Rust caller matching
// the arm while a Python caller read the sentence, is closed for every
// payload discriminant this refusal carries. One attribute per
// concept, `None` on every arm that carries none. The sequence is the
// one on this surface: `validate*` is the one door that reports many
// refusals at once, and `failure_count` says so.
pub use topo::{
    CensusContact, CensusSubject, CrossingSideVerdict, RingContact, RingPairContact,
    StaleDeclaration, ValidationError, validate, validate_closed, validate_geometric,
    validate_pseudomanifold,
};

// --- 6. Mass properties ---------------------------------------
// `Settle` is what a measurement is asked (`[tolerance.measure]`), with
// the vocabulary its variants carry, `Budget` what it may spend, a
// `Question` the two stated together (`Settle::within`), and `Stop` why
// it stopped.
// `Mass` is a volume and an area: `MassProperties` holds one of its
// closed-form faces and one of its quadrature's. `VolumeEnclosure` is a
// certificate's bracket. `MassMeasurement` is
// what a measurement answers (a finished body's `AtRestBody::measure`
// continues its finish's certificate to one), and
// `SettleVerdict` what `Stop::Settled` says a deciding predicate
// decided; each is the one name in Rust and Python (Python's
// `MassMeasurement.verdict` is a `SettleVerdict`, spelled as its words).
// `HoldsAt` is what a claim the model does not determine would hold at,
// carried with the refusal that names it.
// `ShellRole` is a sign's verdict, carried with its carrier, and
// `Unmet` what `MassMeasurement::met` answers where the number went
// unmet.
pub use topo::{
    Budget, HoldsAt, Mass, MassMeasurement, MassProperties, MassPropsError, Question, Settle,
    SettleVerdict, ShellRole, Stop, Unmet, VolumeEnclosure, mass_properties,
};

// --- 7. Tessellation and export -------------------------------
// `read_bounds` is the STL writers' door: they take only the `Bounds` it
// makes, and `Unbounded` (with its `BoundaryFailure`) is what it refuses
// with, so a caller who writes a file can match on the refusal it gets.
pub use mesh::{
    BoundaryFailure, Bounds, Mesh, TessellateError, Unbounded, read_bounds, tessellate,
};
pub use step_export::{StepExportError, StepOptions, step_string, write_step};
// **`PromotedKind` is `StepImportError::RecognitionAmbiguous`'s
// discriminant** — which analytic kind's estimator declined on a face
// that could not import without promotion (D7 stage 1, ruling #256).
// It is a `pub` field of a prelude-carried refusal, so the arm was
// matchable and the fact it reports was not.
//
// A caller branches on it because the two kinds have different next
// moves. `Plane` declining means the patch is not flat within ε_in
// and the recourse is the tolerance or the emitting CAD's own
// planarity; `Cylinder` declining means the axis estimator was
// ill-conditioned — collinear azimuth samples — and the recourse is a
// re-export with more of the patch, or the face left as NURBS. The
// refusal's own prose names the kind, which is exactly the
// situation this curation rung exists to close: a fact
// readable only out of a message is not matchable.
//
// The Python halves differ, and the difference follows the carrier
// each time. `StepImportError` projects a tag, so `PromotedKind`
// projects its own beside it (`StepImportError.promoted_kind`);
// `ImportOptions` crosses FIELD BY FIELD rather than as a type —
// Python's `import_step` takes `eps_in=`.
// **The SUCCESS half crosses under the same clause, and it is the
// reach one.** `import_step` answers
// `Result<StepImport, StepImportError>`. The refusal above is
// matchable; the answer was not spellable at all — a prelude caller
// could call the door, destructure what came back by inference, and
// could not state the type in a field, a return position or a `let`.
// Contract clause 1 held throughout (everything is one hop away at
// `pncad::step_import::…`); what did not hold is that a door's own
// answer is spellable from the list that carries the door.
//
// So `StepImport` joins the list with the record vocabulary its
// `Solid` arm names, because the arm's fields are the answer and each
// is a `pub` field of a curated type: a door's answer is spellable
// from the list that carries the door. The
// records are what the adoption CHANGED about the file, and the
// types' own documentation says twice that a caller reads them:
// `SurfacePromotion` is "reported, never silent", and the assembly
// record is "kept whether or not the file states an assembly at all".
//
// `StructureNormalization` is the re-minted boundary graph (its
// `NormalizationKind` and the `FaceCensus` pair it maps between),
// `CurvePromotion` the analytic carrier a NURBS one certified as (its
// `PromotedCurveKind`), read off that ledger, and `PlacedInstance` the
// A7 assembly record, with the `HeldBy` rows that say which assemblies
// hold it. `CellOrigins`, what each cell of the body is of the file, is
// read by arena key, so no Python door reads it, and its vocabulary is
// reached at `pncad::step_import` as the `Wireframe` arm's is.
// `PassedOver` is what the file states beside its shape that was not
// read, and `PassedOverWhy` why the shape was returned without it.
// `SnapRelation` is `NormalizationKind::Snapped`'s discriminant: which
// catalogue construction moved a surface.
// `PromotedKind` was already here as the refusal's discriminant and
// is `NormalizationKind::SurfacePromotion`'s too — one type, two
// carriers, and the entry above says what it means on the refusal.
// The `Wireframe` arm's payload is `step_import::WireframeCurve`, a
// `Curve3` (on this list at group 2's `topo` re-export) and the span of
// it the file states; no Python door reads the arm (it is the import
// door's typed refusal there), so it is reached at `pncad::step_import`
// rather than named here. Its ledger is the same
// `StructureNormalization`.
//
// The Python half follows the carrier rule again, and lands on the
// opposite side from `ImportOptions`. `StepImport::Solid` crosses as
// a value — `ImportReport`, with `body`, `enclosure`, `eps_in` and
// the five lists of its report as frozen rows — so the vocabulary it names
// crosses as attributes on those rows: `NormalizationKind` and
// `PromotedCurveKind` as `kind` words beside their payload fields,
// `PlacedInstance::placement` as the `Frame` the surface already has.
// `enclosure` is why the value shape matters rather than only the
// spelling: it is the gate's own certificate continued to the number,
// so a Python caller who reads it measures the import once instead of
// twice — and on an admitted body whose volume is not measurable at
// this ε, reading it raises the measurement refusal with the
// bracket the measurement held (`ImportReport.enclosure`).
pub use step_import::{
    CurvePromotion, FaceCensus, HeldBy, ImportOptions, NormalizationKind, PassedOver,
    PassedOverWhy, PlacedInstance, PromotedCurveKind, PromotedKind, SingularityFound, SnapRelation,
    StepImport, StepImportError, StructureNormalization, import_step,
};
// `StlError` is the writers' own refusal type — what `write_ascii` and
// `write_binary` return. The option errors beside it
// (`BinaryHeaderError`, `SolidNameError`) refuse at option
// CONSTRUCTION; a prelude that carries the writers but not the type
// they fail with leaves a caller unable to match on the failure it can
// actually get.
pub use stl::{
    AsciiOptions, BinaryHeader, BinaryHeaderError, BinaryOptions, SolidName, SolidNameError,
    StlError, write_ascii, write_binary,
};

// --- 8. The document layer ------------------------------------
// `parse_formula` is the expression TEXT door: the checking
// parser whose every reduction runs the Formula smart constructors;
// `unparse` is the same door outward, source text the parser reads
// back as the same tree. `Formula` is what a caller writes and `Expr`
// what a document stores; a node an edit carries is an `AuthoredNode`.
// The v4 program vocabulary: the profile payload is the
// Expr-bearing `ProfileProgram`, curated through the ONE document
// surface (`crate::document`). `VarEnv` rides here because
// `select_where` takes one, so it is needed to write a position filter
// at all.
// `VarName`, `FreeVar` and `VarDecl` ride here because they are what
// `DocEdit::DeclareVar` and `Formula::named` take, and `VarDef` because it
// is what a document's variable reads back as, so a prelude user
// could otherwise hold the variable doors and not open them — the
// parametric flagship (`plate_param`, guide §3.2) imports them.
// `RecordedNotation` rides beside `LoopProgram` because it is the other
// argument of `LoopProgram::from_recorded_with_notation`: a prelude user
// holding the lift door but not the notation can only lift a recording
// with the unit its author wrote thrown away.
// `SitedFace` is a mate's head and `FaceName` is the name in it, whose
// one constructor answers `NotAFaceName`: a prelude user who can spell
// `Node::Mate` can spell its two heads, and handle the refusal a name
// read out of a file gets. `VarNameFault` is the same thing for
// `VarName::new`, the door a name that arrives as text goes through.
pub use crate::document::{
    AuthoredNode, CancelToken, Dimension, Doc, DocEdit, EditError, EvalOptions, Evaluation, Expr,
    FaceName, Formula, FreeVar, LoopEntry, LoopProgram, Node, NodeError, NotAFaceName, ParseError,
    ProfileProgram, ProgramArcData, ProgramDirectedTarget, ProgramDirection, ProgramStep,
    ProgramTarget, RecipeNodeId, RecordedNotation, RecordedProgramError, SitedFace, SlotId,
    StepArg, ValuePayload, VarDecl, VarDef, VarEnv, VarName, VarNameFault, apply, evaluate,
    parse_formula, unparse,
};
pub use editor_core::{NameTextError, StableName};

// --- 9. Names: obtain them, inspect them, select them ---------
// `StableName` sits in group 8 with no door there to obtain or read a
// value of it: the naming table, the whole-body
// materializers and the key→name inversions all stayed one crate
// away, so a prelude user could hold the type and do nothing with it.
// These are that door, curated as one group in `crate::select` (whose
// module docs carry the worked examples).
pub use crate::select::{
    CONTACT_RECOURSE, CapEnd, Cmp, ContactFinding, ContactPair, ContactReach, ContactRefusal,
    CurveKind, CurveKindSet, Denotation, EdgeTurn, EdgeTurnSet, EntityKind, GeomPred, GlueClass,
    InterrogateError, Lean, LeanSet, LeanUnread, MeridianEnd, NameOrigin, NamePat, NameRef,
    NameTable, OffsetIs, OffsetUnread, OpGroup, PieceRole, PieceRun, Pose, ProfileEdgeRef,
    ProfileVertexRef, ReadbackError, RegionRef, RimSupport, RolePath, RoleSeg, RunLine,
    SectionCircle, SegPat, SegTag, SelectRefusal, SelectionRead, Selector, Sense, Side, SplitHalf,
    StepId, SurfaceKindSet, TagPat, TurnUnread, all_bodies, all_edges, all_faces, all_vertices,
    attribute, denotation, edge_carrier_kind, edge_frame, edge_name, face_carrier_kind, face_frame,
    face_name, select, select_where, vertex_position,
};
// The KERNEL query seat (`topo::query`): the same selection
// vocabulary as a pure function of a `Body`, for the caller who holds
// arena keys and no document. Re-exported as the MODULE, not its
// items, because the two seats' materializers deliberately share
// names — `all_edges` above answers names from an evaluation,
// `query::all_edges` answers keys from a body — and a prelude must
// not make one shadow the other. The vocabulary types the doors speak
// are already above, each one definition re-exported upward: the kinds
// `CurveKind` and `SurfaceKind` from `geom`, beside the enums they
// mirror, and `EdgeTurn` and the sets from `topo::query`.
pub use topo::query;
