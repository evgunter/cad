---
id: a-finish-reads-its-records-ties-as-choices
kind: issue
title: AtRestBody::read_ties decides outside scope::checking, though validate's doc says every decision it takes is a check
status: open
opened: 2026-12-23
priority: P3
---

## Finding

By reading, in the review of PR 10118; older than that PR.

`AtRestBody::validate`'s doc says every decision it takes is a check
(`geom_core::scope::checking`), since it reads a body already built. Tier 3,
the records' confirm and the embedding question run so. `Self::read_ties`
(`crates/topo/src/validate.rs`), which both `validate` and
`validate_assembled` call, does not: what `census::self_ties` decides of a
record's sides is logged as choices, in a body that holds a record inside one
solid. Neither
`tier3_tests::tier_three_and_tier_two_record_every_decision_as_a_check` (a
brick, no record) nor `the_gate_confirms_a_bodys_records_as_checks` (a record
between two solids) reaches it.

## Owed

Whether another sign there can change what the finish keeps, and not only
whether it refuses: the ties are kept in the body's facts, and the embedding
question reads them. If it can, the doc is wrong; if not, the reading belongs
under `checking`, with a row whose body holds a tie.
