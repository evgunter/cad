---
id: a-door-carries-its-own-decision-and-its-words
kind: issue
title: A refusal's words are looked up from its predicate, and a decision with none prints as unnamed
status: open
opened: 2026-12-26
---

## Finding

An escalation says what was undecided by looking its predicate up in a
table. A decision that no table names still compiles, and the user reads "an
unnamed decision" and "no recourse is recorded for this decision".

The tables, asked in turn by `crates/editor-core/src/decision.rs`:

- `topo::decision_words` (`crates/topo/src/boolean/mod.rs:583`), a match over
  about 170 variants, which itself asks
  `geom_brep::sector_shape::rung_words` and
  `geom_brep::carrier_pose::decision_words`;
- `sweep::decision_words` (`crates/sweep/src/loft.rs:402`);
- editor-core's own rows (`names::DECISION_WORDS`, `eval::DECISION_WORDS`, and
  `Decision`, which holds the endings).

A predicate raised under two decisions has no true entry, so
`topo::decision_words` leaves `ContainRead::Vertex` and
`SectorPairRead::Crescent` out.

## Shape

PR 9460, option A, which Ev approved: the words belong to the door's
decision. Each door's refusal carries its own decision beside the reading, as
`BlendError::Escalated` and `BooleanError::Escalated` (an `AskedReading`)
already do, and that decision's type holds the words and the ending.

It deletes the three `decision_words` tables, `rung_words`,
`geom_core::MissingRecourse`, `geom_core::UNNAMED_DECISION`, the `None` arm of
`Indeterminate::ending_by`, and editor-core's lookup with its census row.

Size: a unit of several PRs, by door. The doors left are those that editor-core
renders from a bare `Indeterminate`; the first step is a list of them, which
nobody has made. It is easier once `Indeterminate::predicate` is no longer
optional.
