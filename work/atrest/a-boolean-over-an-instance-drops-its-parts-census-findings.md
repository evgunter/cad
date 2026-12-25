---
id: a-boolean-over-an-instance-drops-its-parts-census-findings
kind: issue
title: A boolean over an instance drops the part's carried census findings, so the host reports none of the part's interference or could-not-look rows
status: closed
opened: 2026-10-27
closed: 2026-12-24
priority: P2
cost: M
---


## What

Found by the sweep in `an-instance-carries-its-parts-coincidences`;
read from the code, not yet witnessed by a row.

A part's census findings (`CarriedInterference`, `CarriedAtRestFinding`)
reach the host's report only through the product gather:
`product::sources_of` reads `value.carried` for a `ValuePayload::Body`
(an instance and its placements, which copy `carried` through) but
hands `norows()` for a `ValuePayload::Boolean` arm. Booleans build their
`OpOut` with `OpOut::plain` (`eval/wire.rs`), whose `carried` is the
default. So a host that unions (subtracts, intersects) an instance with
another body, and puts the result in its product, gathers no carried
rows: the part's interference and could-not-look findings are silent
there, and `Certified` reads the silence as at rest. A pick of an
instance's piece (`wire.rs`, the pick arm's `carried: Arc::default()`)
drops them the same way.

The coincidence rows the same PR carried do not have this gap: the
host's door reads every evaluated value's `carried.coincidences`
(`checks::carried_coincidences`), not the product's sources, so an
instance consumed by a boolean still reports its part's rows.

## Witnessed (the carry, PR 5903)

The carry (`a-placement-carries-its-sources-at-rest-result`) witnessed
it for a cut, and the pick half above is gone: a pick now carries its
piece's findings (`eval/wire.rs`, `pick_of`, `Carry`).

A part `a ⊔ a'` whose blocks overlap, instantiated in a host, and the
host's `instance − tool` (a tool clear of both blocks). The cut
distributes over the instance's pieces (`eval/wire/distribute.rs`,
`distribute`): each piece's result carries the piece boolean's own
output, so the instance's `Carry::findings` reach no piece, and the
cut's value carries none. The cut's door then censuses the cut pieces
and finds the part's overlap again, reported as the host's under the
cut's read (`read <cut>: read … and read … overlap, …`) where the
instance alone reports it as the part's, through the instance. Whether
a cut door's census over pieces it cut decides a new meeting or
confirms the operand's carried one is the census-per-`⊔` unit's
question (each `⊔` decides its operands' meetings).

## Done when

A row: a host unioning an instance of the overlapping part
(`intent_part_census_seam::overlapping`) with a far block, the union
its product, reports the part's overlap once as `CarriedInterference`.
Whether the fix reads every evaluated value (as the coincidence rows
do) or carries the rows through the boolean's value is the lane's call.

## After `embed/records` (2026-11-18)

Untouched. The finished body holds records, not findings: an
assembly's reported overlap riding the body is PR 7068's third decision
(`work/embed/an-op-over-an-assembly-answers-only-for-what-it-made.md`).

## Closed (2026-12-24)

The host reads every evaluated value's carried findings
(`checks::at_rest::carried_findings`), so what a boolean makes of an
instance's copy does not matter. The row above is the `union` host of
`a_host_reports_what_its_parts_space_holds_once_wherever_the_part_stands`
(`crates/editor-core/tests/a_space_other_than_the_world_is_checked.rs`).
A cut's own census still finds the part's pair again between the pieces it
cut: `a-cut-of-an-instances-copy-reports-its-census-row-in-the-parts-reads`.

The row that "Done when" asks for cannot be built as written: a union
refuses an operand whose own pieces overlap
(`a-union-of-a-part-that-overlaps-itself-calls-it-a-kernel-defect`). The
rows that stand for it are a union of a part that holds the overlap in
another space, a union of a part whose product holds an in-band pair, and
a cut of a part whose product holds the overlap
(`a_parts_finding_is_reported_once_whichever_nodes_read_its_instance`).
