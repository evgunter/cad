---
id: census-a-witness-yields-its-own-decision
kind: unit
title: a boolean witness yields its own Decision, so a site cannot raise another's key
status: open
opened: 2026-12-11
priority: P4
cost: H
design: true
refs: [8965, census-offer-rows-snapshot-retires]
---

From PR 8965 (Q6). The MY5 class: a site raises one decision under another's key (a declared-Tangent witness raised as `Rim`). Final state: the reading or witness that asks the question yields its own `Decision` variant, so a site cannot choose its key. Open: whether every variant has such a witness (all three designers were unsure). Ev, on PR 8965: the type changes of this family need no `[ev]` PR unless the design turns out unclear.

## The design (2026-12-15)

A read-only survey of `crates/topo/src/boolean` and two designers (one
Opus, one Fable, from the same problem statement; their reports agree)
settle the open question, and the answer ties this unit to
`census-decided-names-are-a-closed-type` (Q7b).

**The open question, answered: a reading alone does not have a
decision, so "every variant has a witness" is the wrong test.**
`Coincide`'s own doc defines a question by its pass set, what the
deciding code does with each verdict ("sites whose code passes on
different sets ask different questions"), and the pass set belongs to
the consumer. One margin formula, `bool_vertex_face_side`, is consumed
three ways (`VertexOnFace`, `VertexOnCoveredFace`,
`VertexOnCurvedFace`); those are three questions sharing a formula, not
one reading under three keys. Of the ~110 production raise sites, ~18
already take their key from the reading; 15 readings are raised under
two or more keys; ~7 variants (`Sectors`, `Join`, `Section`,
`Crossing(OnEdge)`, ...) gather many readings, which is many-to-one and
not a defect.

**So the rule this unit makes true: a decision is stated once, at the
call that decides its margin, and an escalation is never re-keyed
afterwards.**

1. **One closed type is both the decide key and the refusal key.** The
   Boolean's Q7b decision type maps totally onto `BooleanDecision`
   (a gate per decide call, grouped by a `const fn decision`, as
   `profile/src/gate.rs` does), so there is no second list of names to
   keep in step with the decisions. `boolean::decision_words`, a
   `match` on predicate strings, is deleted with it.
2. **`BooleanError::Escalated` carries a token with private fields**,
   minted only by the Boolean's decide funnel or by a total map from a
   lower crate's typed escalation (`of_normal`, `of_lever` generalised).
   `BooleanError::coincidence(which, ..)`, the `Escalated { decision: X,
   .. }` literals and the ~20 key-taking helpers go; a raise is `?`.
3. **A lower crate's escalation carries that crate's own key** (geom-brep,
   or topo root under `[topo.homes]`, which may not name a Boolean
   type). Where the Boolean's question depends on its own state, the map
   takes the typed fact the site already branched on (a cover, the
   upstream decided reading), never a `BooleanDecision`. Lower errors
   that throw their producer away today are fixed at their source:
   `geom_brep::SectionError::Escalated` (done), `MeetKind`,
   `Placed::NappeGap`.
4. **`DeclarationRead` stops doing two jobs.** It is minted under one
   question and used as a lookup of the pair's glue class (`recl.rs`,
   `vtxfac.rs`, `insert.rs`), then raised under another (`sectors::
   junction_lump` under `Rim`, `tangent_lump` under `TangentLocus`): the
   MY5 example. Routing reads the pair's class; the declaration offer is
   carried only by the variants whose ending reads it (`Sectors`,
   `FlankSense`).

**Sequencing.** This is one type change with Q7b, not two: if Q7b lands
a flat list of topo predicate names, this unit needs a second closed
type and a hand-kept map between them, which recreates the class. Q7b's
type must therefore (a) hand a crate back its own typed key without a
downcast (a funnel returning an `Escalation<D>` token, or a generic
`Indeterminate<D>`), (b) be per reading family, the existing rung enums
being the model, and (c) in topo be per home: root modules and
`boolean/` separate. This unit is parked on Q7b and lands with or
right after it.

The two designers part only on a follow-on, not filed here: whether the
key should own its pass set, so `decide` returns only passing signs
(one leaned to doing it next, the other to filing it). The refinement
of Q6's wording, "no site re-keys" for "a site cannot choose its key",
changes what is achievable, not the intent, so no `[ev]` PR is opened.

A live instance found on the way is filed:
`spline-nappe-gap-is-raised-under-the-wrong-decision`.

## The survey (2026-12-23)

Every production site under `crates/topo/src/boolean` that raises a
`BooleanError::Escalated` was read (about 110), before any was
converted. Converted since: `zip.rs`, `insert.rs`,
`ops/interior_cuts.rs`, `node.rs`, `factored_crossing.rs`, `fate.rs`,
`slit.rs`, `vtxfac.rs`, `sectors.rs`, `join.rs`, `fan.rs` and
`reduce.rs`, which is all of the group below. `ConeNappeRead` is asked
by `Asked::of_wall_nappe`, whose site says whether the edge is a line, and
by `Asked::of_spline_nappe`. Until
this unit lands, `BooleanError::Escalated { decision, diag }` has public
fields, so a Boolean site can raise a reading under any
`BooleanDecision`: the typed `Escalation<D>` guarantees its key only
inside the family that decided it.

**1. The site decides under a Boolean enum itself** and erases the
escalation to raise it. These become `?` through a total map from the
enum to the question, with no lower change: `factored_crossing.rs`
(`FactoredCrossingRead`), `fan.rs` (`FanRead`), `fate.rs` (`FateRead`),
`insert.rs` (`InsertRead`), `join.rs`'s distance and winding readings
(`GermJoinRead`), `node.rs` (`NodeRead`), `reduce.rs` (`VertexFaceRead`,
`TouchSheetsRead`, `JunctionRead`),
`sectors.rs` (`SectorPairRead`), `slit.rs` (`SlitRead`), `vtxfac.rs`
(`VertexGlueRead`), `zip.rs` (`ZipRead`), `ops/interior_cuts.rs`
(`InteriorCutRead`).

In four of these the escalation is erased below the site, so the helper
is retyped with the module. The doors that read at a lever's two bounds
(`geom_brep::decide_at_lever` and its kin, `decide_levered`,
`star::corner::corner_holds`) and `ops/interior_cuts.rs`'s helpers
return the typed escalation. `join.rs`'s
`FootRefusal::Heading` carries the typed one.

**2. One variant, two questions**: each is split before its enum can map.
- `reduce.rs`'s vertex-face side: `VertexOnFace`, `VertexOnCurvedFace` and
  `VertexOnCoveredFace`. Split: `VertexFaceRead::{Plane, Curved, Covered}`,
  chosen where the arm is.
- `FanRead::Parallel`: `CornerCrossing` for two unglued planes, otherwise
  `Sectors`. Split: the second is `FanRead::SheetsParallel`, chosen where
  the pair is, at the decide call.
- `FanRead::ShareApex` (`fan::cones_share_apex`): `Section` in `join.rs`'s
  arm and its straight lane, `Join` in its `two_rulings`. Split: the door
  takes its caller's reading: the straight lane's is
  `GermJoinRead::ConesShareApex`, and the second is `GermJoinRead::ShareApex`.
- `carrier_distance::departure`'s side: `SectorSide` in `departure_code`,
  `Sectors` in `wall_side`. Split: the door takes its caller's reading,
  `SectorPairRead::{FaceDeparture, WallDeparture}`, and `DepartureRefusal`
  carries it.
- `star::germ_line`'s reading: `SelfCheck::GermLine` in `insert.rs`,
  `Sectors` in `vtxfac.rs`. Split: the door takes its caller's reading,
  `InsertRead::GermLine`, `VertexGlueRead::PierceGermLine` and the split's
  `StarCutRead::Line`.

**2a. The question also carries the declaration the site read**, which the
reading does not determine. The family's map names the coincidence
(`refusal_routes::CoincidenceQuestion`), and the raise takes the typed
`Option<DeclarationRead>` (`BooleanError::with_read`), never a
`BooleanDecision`; `None` is a site that takes no declaration. A reading of
the family with no such question is split off. `WithinSectorRead` is one
such family: `Sectors`, with the caller's read, or none at the star's cut.
- `FactoredCrossingRead::{EndOnPartner, PlaneSide}`: `VertexOnCurvedFace`.
  `PlaneSide` has the caller's read in `factored_crossing.rs`, and none at
  the node's landing there and in `node.rs`. `InBisector`:
  `EdgeOnCurvedFace`.
- `DeclaredSectorRead::{LumpSenses, BoundSideOfLocus}`: `TangentSide`;
  `{JunctionSite, JunctionBoundRidesRim}`: `Rim`, each with the pair's read.
- `FanNappeRead::Nappe`: `Sectors`, with the caller's read or none.
- `VertexFaceRead`, each of its three; `VertexSectionRead`: `VertexOnSection`.

A site that reads the declaration only to refuse on it hands over the
lookup (`BooleanError::reading`), which is asked under the reading's own
coincidence, so it names none.

**2b. Readings no site raises.** They move to an enum with no question, so
`?` on one does not compile. What an undecided one becomes today:

| Reading | Undecided becomes |
|---|---|
| `NodeRead::Ray` (now `NodeUnraisedRead`) | not the ray looked for; no single match is a desync |
| `NodeRead::Side` (now `NodeUnraisedRead`) | `ClassificationInvariant` |
| `VertexGlueRead::HeldCarrierDatum` (now `VertexGlueUnraisedRead`) | the two carriers are not one |
| `VertexGlueRead::PierceApexPlane` (now `VertexGlueUnraisedRead`) | `ClassificationInvariant` |
| `SectorPairRead::DividerSection` (now `SectorUnaskedRead`) | no bound curve |
| `SectorPairRead::EntersRise` (now `SectorUnaskedRead`) | quoted by the arm's gate, raised under the arm's question |
| `GermJoinRead::PlaneNormal`, `ConeApexPlane` (now `GermJoinUnraisedRead`, as the next two) | a desync |
| `GermJoinRead::SeamGermSide` | no side code |
| `GermJoinRead::SeamGermOnPlane` | the refusal is carried (`HoldingUnread`) |
| `FanRead::PlaneNormal` (now `FanUnraisedRead`) | `ClassificationInvariant` |
| `ContainRead::Vertex` at a short piece's midpoint (now `ReduceUnraisedRead::PieceMidpointAtEnd`) | the piece is read where it leaves a corner |
| `ContactVerifyRead::BendSign`, `SecondOrderAt` (now `ContactVerifyUnraisedRead`) | a station of no evidence; the table's own reading stands |
| `RimWedgeRead::CoverPiece` (now `RimWedgeUnraisedRead`, as the next) | the stretch has no length and is passed over |
| `RimWedgeRead::CoverCrossing` | a candidate more, which must still decide on the locus and inside the edge |

Six of these become an answer or are dropped: `Ray`, `HeldCarrierDatum`,
`DividerSection`, `SeamGermSide`, `CoverPiece` and `CoverCrossing`, the last
two argued at their sites. `Ray`'s site argues it: in the bisector
pose a node's four rays are two square pairs of opposite ones, so one at most
is along the ray, and no one match refuses. `HeldCarrierDatum`'s
argues it too: an undecided carrier is "not this one", which reads the
face rather than passing it over. `DividerSection`'s falls back: a divider
with no section is read by the side reading charged for the face's bend.
`SeamGermSide`'s site argues nothing, and the open row
`work/standing/value-discards-read-a-refusal-as-nothing-found.md` lists it.

**3. The reading is a lower home's.** No site of `boolean/` writes a
question beside such a reading any more. Each takes the lower refusal to
one of the maps of `refusal_routes::Asked`, which pairs the two (3b). The
readings those refusals hold are erased, so what they rest on is listed
there too.

One map reads a key: `Asked::of_collinear`, which tells a span past its
charge from a line (`census::is_span_precision`). The census hands on the
first of several readings its pass pushed.

**3a. A door that answers one thing from readings of several families**
(`RimUnread`, `census::WedgeRefusal`, `SectionError`) fixes
no question by its family: those families ask other things elsewhere. The
consumer's map is over the error's variants instead, which is PR 9460's
"typed fact it branched on" ("A higher crate that asks its own question of
a lower crate's escalation maps it with a total function from the lower
typed key, or from the typed fact it branched on, onto its own enum"). For
that the variant has to be the door's to build. Its own family's readings
stay typed, one variant holding the `Escalation<D>` under the family's own
map; what it carries of a lower door is a second variant, a struct with a
private field, built only in the door's module from that door's typed
refusal. No blanket `From<Indeterminate>`, and in a public error no public
`From<Escalation<D>>` either: that mints the variant from any crate. The map
lives in `boolean/`, total over the variants with no `_` arm. Two consumers
that ask different questions each have a map; one consumer that asks two is
a split.

- `RimUnread` is done. `InBand` holds the door's `RimWedgeRead`, and
  `MidpointInBand` a margin of the containment door, erased there already
  (`ContainError` holds no typed escalation). `Touch::holds`' reading, which
  asks the junction end's question, is `TouchExtentRead`, and the two
  readings never raised are `RimWedgeUnraisedRead`.
- `SiteRefusal` and `CarryError` are done. Each holds a margin geom-brep
  builds (`SiteMargin`, `CarryMargin`), and `SiteMargin` says whether it is
  the site's gap off its component's carrier, from `CarrierEscalation::Gap`,
  which `geom`'s on-carrier door now names apart from its other readings.
  That is what the join reads a stood-in circle's miss on, in place of the
  key. Three consumers ask three things of a site, each its own map: a
  node's ray the sectors, a site on its section the section, a germ's foot
  the join.
- `curve_face::PoseRefusal::InBand` is done: its rung was the typed fact
  already, and its reading is a `PoseMargin`, which geom-brep builds.
- `census::WedgeRefusal` is done. `Inside` holds the wedge's own reading,
  its names out of `CensusRead` as `LineWedgeRead`, and `Undecided` a
  `WedgeMargin`, filled in the census's module only, from the refusal of the
  face's normal, the wedge's shape or a run's end on a span. The first two
  say which decision they branched on (`NormalDecision`, `SectorRung`), and
  the third stays erased.
- `contact::TangentVerdict::InBand` is done. It holds a `TangentInBand`:
  `Read` the table's own reading, `NoLength` the alignment's lever, which
  the Boolean asks another question of, and `Lower` the margin of the
  faces' run or of the witness between samples. Two sites that compared a
  key to tell these apart match the variant.
- `TangentLocusError::Escalated` is done. It holds a `LocusMargin`, which
  only geom-brep builds (`door_margin!`), and the Boolean raises it through
  `BooleanError::of_margin` under the one coincidence it asks of that door
  (`refusal_routes::MarginQuestion`).
- `SectionError::Escalated` is done. It holds a `SectionMargin`, whose
  fields are private and whose constructors are `pub(crate)`, since many
  modules of geom-brep build it. The join asks two questions of it, so the
  margin says which it is about (`SectionQuestion`: the axes' parallelism,
  or the pose), and the join matches that. It reads as its `Indeterminate`,
  so a reader that asks one question is unchanged. What stays open: the
  public `From<pair_section::PoseRefusal>` and its kin still take a refusal whose
  `Indeterminate` any crate can fill, and `SectionError::ApexStandOff`
  holds a bare one that no Boolean site raises.

**3b. What the close claims, and what it does not.** It claims that a
Boolean site cannot choose the question for an escalation it raises: the
question follows from the family that decided, or from the variant the
lower error refused with. It does not claim that a lower error's variant
always holds the right reading. These hold theirs erased, and there that
rests on the code that fills the variant:

- `MeetFault` and its groups in `MeetKind`, `CrossWhy`, `BoundaryRefusal`,
  `StoreRefusal`, `RootUnplaced::Band` and `SplineFaceRefusal`: the
  crossing readings' refusals. topo fills a `MeetFault` itself in three
  places (`splitting/classify.rs`'s stored crossing, `stretch_reading.rs`'s
  run, `face_reading.rs`'s boundary fault), so a margin only geom-brep
  builds does not fit. None of the three decides: each hands on the reading
  of a lower refusal, so there is no family's `Escalation` to take there.
- `EndRootRefusal` (a junction's end), `geom::CarrierRefusal` (a point
  on a carrier) and `curve_pair::on_surface::FamilyRefusal` (a cut's
  seam).
- topo's own: `ContainError::Escalated`, `NormalAtError::Escalated` and
  `SectorFault::Rung`, whose decision or rung is typed beside the reading;
  `NappeRefusal::Escalated`, `VertexRefusal::Side`, `link::Unread`,
  `JoinError::{Escalated, SectionEndEscalated}`,
  `DescribeRefusal::OffFace`, `ApexRulingFault::Escalated`, `GluedRun` and
  `SideArm`, `bound_side::Hidden::Moved`, `RegionRefusal::Escalated` and
  `PointInSolidError::Escalated`; and `CarrierEqError::Escalated`, with its
  rung.
- topo's own, erased inside though built beside the reading:
  `census::CollinearMargin`, `chord_join::WindingMargin` and
  `sectors::OnReading`, whose tie names its predicate by an erased key.
- topo's own with fields a caller can fill:
  `loop_winding::LoopTurnUnread` and `CensusEscalation`, whose decision is
  typed beside its reading.
- Typed errors with a public constructor that takes a bare reading:
  `LeverEscalation::reading`, `WedgeEscalation::at` and
  `MustCarryEscalation::at`. topo calls the first in `bound_side.rs`.
- geom-core's `UnitVec3Error::Escalated` (a cut-in's arc) and
  `solved::Unreached` (its half reading).
- `SectionError`'s public `From` conversions, and so what it hands on: from
  `PoseRefusal`, `TorusPoseRefusal` and `ConeTorusRefusal`, whose own
  readings are erased.

Nor does it claim that a site calls the right map. The Boolean asks all of
its questions in `refusal_routes::Asked`: a question paired with its
reading, built only by the maps beside it, one per consumer and each a
function of what was refused. Most list every variant; `of_apex_section`,
`of_section_end` and `of_cut_in_piece` answer `None` to the variants they do
not name, so a new one that holds a reading would be refused without it. A site holds an `Asked` and says where the refusal
stands. Where two consumers ask different questions of one type (a
`SiteMargin` is where the surfaces meet, how sections' ends pair, or which
way a germ leaves a node), a site names its consumer's map.

**4. Already typed, with a total map**: `NormalAtError`
(`BooleanDecision::of_normal`), `LeverEscalation` (`of_lever`),
`CarrierEqError::Escalated` (`of_plane_rung`), `MustCarryEscalation`,
`ContainError::Escalated`, `CensusEscalation`, `SectorFault::Rung`.

`star::corner::corner_holds` is already generic over the caller's rows.

**5. Readers of the literal**: `factored_crossing.rs`, `vtxfac.rs`,
`sectors.rs` and `slit.rs` match an escalation and hand it on or drop
it, and about 70 test sites in topo, sweep and editor-core match
`Escalated { decision, diag }`. They need accessors once the fields are
private.

**The order, in small PRs.** Each touches a few files, compiles by
itself, moves no margin, and is one row here. A PR of steps 2 and 3 lists
each site it converts with its reading and its question before and after.
Under way: steps 1 to 3.

1. *Readers first.* `BooleanError` gets an accessor for its question and
   its reading, and the matches on `Escalated { decision, diag }` outside
   `boolean/` move to it: topo's tests, then sweep's, then editor-core's
   (three PRs, about 70 sites).
2. *Group 1, one module a PR*: a total map from the enum to
   `BooleanDecision` beside the enum, and the module's raises become `?`.
   A family whose readings each ask one question whatever the site is a
   `refusal_routes::OneQuestion`; one of 2a's takes the read, its readings
   split off where that is small; 2b's have no map.
   The one-enum modules first (`zip.rs`, `ops/interior_cuts.rs`,
   `node.rs`, `factored_crossing.rs`, `fate.rs`), then `insert.rs`,
   `slit.rs`, `vtxfac.rs`, `sectors.rs`, and `join.rs`'s own readings.
3. *Group 2, one split a PR*, each before its module's map: the
   `VertexFaceSide` split with `reduce.rs`; `Parallel` and `ShareApex`
   with `fan.rs`; `star::germ_line` with `insert.rs` and `vtxfac.rs`.
4. *Group 3, one error type a PR*, producer and its readers together. The
   narrow ones first: `VertexRefusal` (done but for its `Side`),
   `link::Unread`, `WedgeRefusal` (done), `DescribeRefusal`. `BoundSideFault` and
   `ReadFault` are done: `Bend` holds the bend's own escalation, and
   `Departure` and `Parting` a `LeverEscalation`, which has its map. Then the ones read
   in ten files or more: `JoinError`, `PoseRefusal` (done);
   `MeetKind` keeps its readings erased (3b);
   `TangentLocusError` and `SectionError` are done.
   With them goes the one site that chooses a question by comparing a key.
5. *`DeclarationRead`* (item 4 of the design), in `recl.rs`, `vtxfac.rs`,
   `insert.rs` and `sectors.rs`. 2a's maps already take the typed read as
   an argument, so this step narrows that argument's type and which
   questions keep it, and no map is undone. The site still names the
   coincidence once, to look the declaration up, save where it raises by
   `BooleanError::reading`; a lookup under another
   coincidence loses its offer silently. `recl.rs` and `vtxfac.rs` look up
   under `TangentSide` a read `junction_lump` raises under `Rim`, harmless
   while those doors admit no class. This step has the reading name it for
   the lookup too.
6. *The close*: `Escalated` holds the token with private fields,
   `BooleanError::coincidence` and the key-taking helpers go, and
   `decision_words` with them. By then no literal is left, so this is
   `mod.rs`, `ops.rs` and `refusal_routes.rs`.

Steps 2 to 5 do not depend on one another except where a split precedes
its module's map, and `reduce.rs` follows `VertexRefusal`. geom-core's README and the row
`census-decided-names-are-a-closed-type` say a Boolean site can still
mis-key an escalation; step 6 removes both sentences.
