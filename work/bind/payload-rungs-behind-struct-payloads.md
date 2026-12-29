---
id: payload-rungs-behind-struct-payloads
kind: issue
title: The payload-rung sweep's uncurated discriminants need one curation pass: carry each beside its carrier, or argue why not
status: open
opened: 2026-10-10
priority: P4
cost: M
---


Found by `nurbs/restriction-on-the-description` (PR 4491). Its hoist made
`MappedCurve` a struct over an enum (`MappedSource`), and
`scripts/payload-rung-sweep.py` reads only one rung below a curated
carrier. So the sweep stopped seeing the discriminant. The PR closes
that blind spot as (k): an uncurated struct payload's bare-`pub` fields
are now read as payloads of its carrier, one rung deep, and reported
`via` the struct.

The descent finds fifteen names. `MappedSource` and `Pcurve` are argued
in `crates/pncad/src/prelude.rs` group 4: the scaffold description's
rung is carried whole or not at all. The other thirteen have never been
decided, and this row holds them. Each is listed as payload, then
carrier via struct, with the site the sweep reports. Run
`python3 scripts/payload-rung-sweep.py` for the live table.

Uncurated:
- `AdoptionCandidate` (`step-import/src/error.rs`), under `StepImportError` via `AdoptionAttempt`;
- `BifurcationKind` (`editor-core/src/witness.rs`), under `NodeErrorKind` and `RefusalReason`, via `WitnessBifurcation`;
- `Implicated` (`editor-core/src/witness.rs`), under the same two carriers, via `WitnessBifurcation`;
- `DecisionSite` (`topo/src/coincidence.rs`), under `BooleanBody` via `Coincidence`;
- `Discharge` (`topo/src/coincidence.rs`), under `BooleanBody` via `Coincidence`;
- `RowCell` (`topo/src/coincidence.rs`), under `BooleanBody` via `Coincidence`;
- `OperandKeys` (`topo/src/boolean/ops.rs`), under `BooleanBody` via `BooleanNaming`;
- `Cell` (`topo/src/boolean/mod.rs`), under `BooleanBody` via `BooleanNaming` (its `merge_substitutions`, added by `fuse/fused-into-is-live`, PR 4398, after the descent's count above);
- `EntityKey` (`editor-core/src/names/table.rs`), under `UnnamedEntity` via `EntityRef`;
- `JoinReading` (`topo/src/boolean/edge_join.rs`), under `BooleanError` and `ValidationError`, via `JoinUndecided`;
- `UncrossableCarrier` (`topo/src/splitting/containment.rs`), under `BooleanError` via `Uncrossable`;
- `Origin` (`editor-core/src/coincide.rs`), under `Residual` via `Construction`;
- `Map` (`editor-core/src/coincide.rs`), under `Residual` via `Construction`;
- `Relation` (`topo/src/coincidence.rs`), under `BooleanBody` (prelude) and `StepImport`, via `Coincidence`. It read as cross-list while the sweep resolved by spelling: the `Relation` `document` carries is `editor_core::assembly::Relation`; this one is reachable only through `document::coincidence`, re-exported whole.

Each needs the usual decision: carry it where its carrier is carried, or
argue the non-carriage beside the carrier. When one is decided, move its
`DISPOSITIONS` / `CROSS_LIST_DISPOSITIONS` entry from `filed` to `argued`.
The descent's own limit: a struct inside the struct is not followed.

- 2026-11-03 — moved from LIB to BIND by `git mv` when LIB closed, id and body unchanged; banded P4 and priced M in the move (LIB had three P1 rows left behind 124 closed ones; its library-door rows went to PYDOOR, opened for them, and its tag, stub, census and projection rows to BIND; Ev, in chat).

## Merged from `kprobe-is-a-rung-under-drive-config-on-the-analysis-list` (2026-12-24)

`KProbe` (`crates/editor-core/src/drive.rs`), the `probe` dial of `DriveConfig`, behind the `probe` feature, which `pncad` forwards. A `pncad` consumer with that feature holds a field whose type `pncad::analysis` does not carry. Its only consumer is the K experiment's harness, which reaches `editor_core` directly; if that stays so, say it beside the `pub use` list in `crates/pncad/src/analysis.rs`.

## Merged from `boolean-decision-and-contradiction-are-rungs-under-boolean-error` (2026-12-24)

Under `BooleanError`: `BooleanDecision`, which a caller reads by `AskedReading::decision` (a struct payload, so the sweep does not see it), with `SectorRung` and `CrossingDecision` one rung further down; `SectorRead` (`VertexReadTwice`); `AlongFace` (`PartnerAlongFace`); `SharedStarts` (`SharedVertexCrossings`). `Contradiction` went with declared pairs. Run the sweep for the live list. Python publishes the boolean kind only.

## Merged from `clearance-and-tube-decisions-are-rungs-under-revolve-and-tube-errors` (2026-12-24)

`sweep::ClearanceDecision` under `RevolveError::SliverAxisClearance`, and `sweep::TubeDecision` under `TubeError::Escalated`. Carrying them owes the carried-payloads row in `crates/pncad/tests/all.rs` and a decision on the Python tags (`revolve_error_tag`, `tube_error_tag`). `sweep::EllipseOffAxis` under `RevolveError::EllipseUnbuilt` (what puts an ellipse arc off its axis) owes the same.

## Merged from `wedge-check-is-a-rung-under-sliver-dihedral` (2026-12-24)

`topo::WedgeCheck` under `ValidationError::SliverDihedral { check }`: `Dihedral`, `SecondOrder` or `MaterialSide`, whose recourses differ. Non-carriage is argued beside the declaration (`crates/topo/src/validate.rs`), with its falsifier. To carry it, do as `RingContact` does: the prelude's validation `pub use`, `carried_refusal_payloads_are_matchable_through_the_prelude`, and a word on the Python `ValidationFinding`; then delete the disposition and the pointer.

## Merged from `contact-verdict-is-a-rung-under-contact-contradicted` (2026-12-24)

`topo::ContactVerdict`, with `RestRuling`, `TangentRuling`, `RestRow` and `TangentRow`, under `ValidationError::ContactContradicted`; `TangentRuling` also under `MaterialOnBothSides`. Non-carriage is argued beside the declaration (`crates/topo/src/contact.rs`). The falsifier is a caller who must act on which reading ruled the record out. To carry it: the prelude's section 5 and one word on `ValidationFinding`, `None` on every other arm.

## Merged from `tie-refused-is-a-rung-under-tied-vertex-unread` (2026-12-24)

`topo::TieRefused` under `ValidationError::TiedVertexUnread { cause }`: `InBand`, with a lever, or `Unbounded`, a defect. Non-carriage is argued beside the declaration (`crates/topo/src/tied_vertex.rs`). To carry it, do as for `WedgeCheck`.
`topo::TiedFacesRefused` under `ValidationError::TiedFacesUnparted { cause }` is a second of the same kind, argued beside its declaration (`crates/topo/src/tied_faces.rs`): `Cross` (two faces pass through each other at a vertex) or `Narrow` (they stand within the tolerance of each other there).

## `SelfMeetingUnread`, under `LoopSelfMeetingUndecided` (2026-12-24, PR 9830)

`topo::SelfMeetingUnread` under `ValidationError::LoopSelfMeetingUndecided { why }`: `Escalated`, `Unread`, `NoParts` (with `geom_brep::curve_pair::PartsUnread`), `Tied` or `Unsided`, whose recourses differ. Non-carriage is argued beside the declaration (`crates/topo/src/loop_crossing.rs`), with its falsifier. To carry it, do as for `WedgeCheck`.

## `LoopTurnWhy`, under `LoopTurnUndecided` (2026-12-24)

`topo::LoopTurnWhy` under `ValidationError::LoopTurnUndecided { unread }`, one struct down (`LoopTurnUnread::why`): `Together`, `Thin` or `Crosses`, of which the last is a defect. Non-carriage is argued beside the declaration (`crates/topo/src/loop_winding/turn.rs`), with its falsifier. To carry it, do as for `WedgeCheck`.

## `SplineSideWhy`, under `SplineSideUnread` (2026-12-25)

`topo::SplineSideWhy` under `ValidationError::SplineSideUnread { why }`: `NotFound`, `NoOneRegion`, `RanOut`, `Unlifted` or `Chain`, of which `NoOneRegion` is a defect. Non-carriage is argued beside the declaration (`crates/topo/src/spline_trim.rs`), with its falsifier. To carry it, do as for `WedgeCheck`.
`topo::IntoCornerRefused` under `ValidationError::EdgeIntoCornerUnparted { cause }` is another of the same kind, argued beside its declaration (`crates/topo/src/tied_vertex.rs`): `Cross` (a face of an edge into another face's corner passes through that face) or `InBand` (the edge's bend off the face is not decided past the band).
