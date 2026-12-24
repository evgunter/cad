---
id: census-undecidable-what-cannot-carry-a-valued-ending
kind: issue
title: topo: CensusUndecidable's what is a &'static str, so a witness decision's margin cannot value its tighten
status: closed
opened: 2026-09-29
closed: 2026-12-24
priority: P4
cost: M
---


(CONTACT-10 implementer, `contact/10-contain-endings`; the rule is D4 ¶1
(i) in `docs/DESIGN.md`.)

## What

`ValidationError::CensusUndecidable { what: &'static str }`
(`crates/topo/src/validate.rs`) is the renderer of every
`census::Undecided` reason. CONTACT-10 carries the point-in-loop walk's
escalating decision into `Undecided::WitnessTooClose(Some(LoopDecision))`.
The escalation's margin (`Indeterminate`) could ride along too, but a
`&'static str` cannot hold the tolerance it gives, so the reason ends in
the decision's lever alone. The same refusal read through
`classify_contain` ends in the lever plus "if this length is intended,
tighten the tolerance below m/K m".

## Repair shape

Carry the reason on the variant (`what: Undecided`, rendered by
`Display`) or widen `what` to an owned string. Then
`Undecided::WitnessTooClose` can hold the `Indeterminate` and end through
`ContainError::ending(Reading::AtRest)`. The field is read as a
`&str` by a dozen `topo` and `sweep` test files (`what.contains(...)`),
so the change moves those rows.

Moved from RESTWORD to RESTFRONT on 2026-11-20, by `git mv`, when RESTWORD merged into RESTFRONT: RESTWORD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one RESTFRONT carries.

## Closed (2026-12-24, tracker clean-up): merged into `ring-contact-and-sliver-split-endings-want-their-decisions`

One unit: give each of `validate.rs`'s unvalued in-band endings the margin that values it.
