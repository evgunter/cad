---
id: boolean-decision-and-contradiction-are-rungs-under-boolean-error
kind: issue
title: BooleanDecision and Contradiction are payload rungs under BooleanError that the prelude does not carry
status: closed
opened: 2026-09-29
closed: 2026-12-24
priority: P4
cost: E
---


(TOPO, PR 3493: `scripts/payload-rung-sweep.py --check` found the two
new rungs.)

## What

PR 3493 gives `topo::BooleanError` two closed decision types (D4 ¶1
(i)), both declared in `crates/topo/src/boolean/refusal_routes.rs`:

- `BooleanDecision`, carried by `BooleanError::Escalated { decision, diag }`.
  Its `Corner` variant carries a `SectorRung`.
- `Contradiction`, carried by `BooleanError::DeclarationContradicted { fact }`
  and by `MergeCoplanarError::DeclarationContradicted`.

The prelude carries `BooleanError` (`crates/pncad/src/prelude.rs`,
section 4) but neither payload; `scripts/payload-rung-sweep.py`'s
`DISPOSITIONS` files both here.

Two more types ride one rung further down, where the sweep does not
look (it reads the types a curated carrier's own declaration names,
and these are named by `BooleanDecision`'s): `SectorRung`, under
`BooleanDecision::Corner`, and `CrossingDecision`, under
`BooleanDecision::Crossing`. The carry below owes them too.

## Why they are not carried yet

A Rust caller can already name and match all four types, since `pncad`
re-exports `topo` whole. What the prelude list would add is the CUR3
property row `carried_refusal_payloads_are_matchable_through_the_prelude`
extended to the new published payloads, and a Python word for each, so
the binding's callers could branch on the decision instead of reading it
out of the sentence. Both are the façade crate's to write.

**The falsifier is a caller who must act on which decision refused**: a
viewer that highlights a corner for `Corner` and a face boundary for
`Containment`, or a Python caller that retries at a smaller tolerance
only where the ending offers one.

## Repair shape

Carry `BooleanDecision`, `Contradiction`, `SectorRung` and
`CrossingDecision` in the prelude's section 4 beside `BooleanError`, as
`SurfaceKind` rides for `CurvedBooleanUnsupported`. Extend
`carried_refusal_payloads_are_matchable_through_the_prelude` to them,
and give each a Python word or a `NOT_BOUND` family in
`crates/pncad-py/tests/test_binding_census.py`. Then delete the pointer
in `Contradiction`'s doc and the two disposition rows.

## One more rung (TOPO, PR 3506)

PR 3506 adds `TorusConvention` (`crates/geom-brep/src/torus_convention.rs`,
re-exported as `topo::TorusConvention`), the
ring-torus convention's half, carried by `BooleanError::DegenerateTorus
{ convention, .. }` and one rung down by `BooleanDecision::Torus`. It
is declared in `geom_brep`, not beside its carrier, so the payload-rung
sweep's narrowed shape (payload and carrier in one crate) does not
count it and it has no disposition row; it is on no curated list all
the same, so carry it with the others. Two further
closed types ride under refusals the prelude does not reach as
payloads: `PlaneRung` (under `CarrierEqError::Escalated`,
`MergeDecision::DeclaredPlanes` and `BooleanDecision::Neighbours`) and
`MergeDecision` (under `MergeCoplanarError::Escalated`).

## More rungs (TOPO, PR 3513)

PR 3513 adds, re-exported beside `BooleanDecision`: `Coincide`,
`DeclarationRead` (what a coincidence's door read of the pair's
declaration, carried with its `Coincide` by
`BooleanDecision::Coincidence`), `LeverArm`, `WallRung` and
`SectionRadius` one rung under `BooleanDecision`; and `NeighbourOffset`, carried by
`BooleanError::CoplanarNeighbours { offset, .. }`. The last is a payload
rung of `BooleanError` itself, so the sweep counts it, and its
disposition is this row.

Its third fix pass adds `SphereQuestion` (under
`BooleanDecision::Sphere`), `SelfCheck` (under
`BooleanDecision::SelfCheck`) and `Settling` (under
`DeclarationRead::Settles`), each one rung under `BooleanDecision`, and
`PlaneRung::Norm`; `BooleanError::SpheresMeet { verdict }` carries
`geom_brep::recourse::Refused`, as `CurvedSectorSideUnsupported` does.

`Corruption` and `BooleanError::CorruptOperand` are gone: a tier-1
operand at the gate, and a traversal that fails at a vertex, panic
naming the record (D2 row 4), so neither is a rung to place.

TOPO's PR 4055 adds `BooleanError::PointInFaceRefused { operand, face,
refusal }`, which carries the face door's `ContainError` whole (the
containment reads' lone-vertex loop, unreadable loop, exhausted ray
schedule and curved chart refusal, which the boolean answered as
`ClassificationInvariant` before). `ContainError` is itself an error
type, so the sweep's narrowing does not count it a payload rung, and
this row gains no name.

## One more rung (TANG, PR 4234)

PR 4234 adds `SectorRead` (a vertex-on-face pierce or a vertex-vertex
pair), carried twice by `BooleanError::VertexReadTwice { reads, .. }`
(`crates/topo/src/boolean/mod.rs`). The sweep went red on main when it
merged; its disposition is this row.


## One more rung (TANG, PR 4413)

PR 4413 adds `AlongFace` (how a touching vertex's partner meets the
pierced face: curved, a face on it, beside a flush touch, or a sector
pair in one plane), carried by `BooleanError::PartnerAlongFace
{ along, .. }` (`crates/topo/src/boolean/mod.rs`). It is
`SectorRead`'s shape, a sibling refusal's discriminant under the same
carrier, so its disposition is this row.

- 2026-11-03 — moved from LIB to BIND by `git mv` when LIB closed, id and body unchanged; banded P4 and priced E in the move (LIB had three P1 rows left behind 124 closed ones; its library-door rows went to PYDOOR, opened for them, and its tag, stub, census and projection rows to BIND; Ev, in chat).

## `Contradiction` retired (SEAL, `seal/tangent-verdict`)

`topo::Contradiction` and `BooleanError::ContactContradicted`, its only carrier, are gone: the Boolean decides a glued tangency once and mints no contradiction (`work/seal/a-tangent-reading-returns-a-verdict-and-only-a-record-is-contradicted`). Its `DISPOSITIONS` row is deleted. This row's carry is now `BooleanDecision`, `SectorRung`, `CrossingDecision` and the rungs added below; the title still names `Contradiction`.

## One more rung (GAUGE, PR 6832)

PR 6832 adds `SharedStarts` (why the pairs at a shared vertex took no
choice of starts: none clear, or too many pairs to search), carried by
`BooleanError::SharedVertexCrossings { why, .. }`
(`crates/topo/src/boolean/mod.rs`). It is `AlongFace`'s shape, a
sibling refusal's discriminant under the same carrier, so its
disposition is this row.

## 2026-12-01 — names this file cites that GERM S3a retired (PR 7998)

`SectionRadius`: retired with the section arms' radius guards on a cylinder
and a sphere. Such a radius is decided once, where its surface is
minted (`geom::Radius`, under a row of `geom::rows::RadiusMint`), and
no section arm reads its sign. What this file says of those names is
the state before that; what it says of a torus's tube or ring stands.

## Note (GERM `[sizes]` S7, PR 8230, 2026-12-05)

`TorusConvention` (`geom_brep::torus_convention`, re-exported from
`topo`), cited above, is deleted. Its two halves are now decided where a
torus is minted: the ring half `R − r` under `ring_torus_convention`
(`geom::RING_ROW`) by `geom::RingTorus::of`, whichever producer mints,
and the tube half as a radius under its producer's row
(`geom::RadiusMint`). A repair above that ends in
`TorusConvention::{Tube, Ring}` ends in those mints' refusals
(`geom::NotARingTorus`, the radius mint's) instead; the question this
row asks is unchanged.

## Closed (2026-12-24, tracker clean-up): merged into `payload-rungs-behind-struct-payloads`

The finding is carried in `payload-rungs-behind-struct-payloads` under "Merged from"; one lane would do both.
