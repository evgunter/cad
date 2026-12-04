---
id: the-empty-value-is-spelled-three-ways
kind: issue
title: The empty value is spelled three ways: BooleanValue::Empty, SplitSide::Empty and None places
status: open
opened: 2026-12-04
priority: P3
cost: M
design: true
---

Filed by the `formwords/empty-is-a-body` lane, off the question it
implements (FORMWORDS log, 2026-12-01: "∅ is spelled three ways").

## Finding

Every body seat now reads ∅ by its algebra (`docs/DESIGN.md`
`[topology.conventions]`). The value it reads still has three
spellings, and each reader translates between them by hand:

- **`BooleanValue::Empty`**, a boolean's result
  (`crates/editor-core/src/eval/mod.rs:1812`).
  `ValuePayload::one_body` reads it as `Some(None)`
  (`crates/editor-core/src/eval/mod.rs:1775`).
- **`SplitSide::Empty`**, one half of a split
  (`crates/editor-core/src/eval/mod.rs:1877`).
  It is lowered from topo's `SplitPart::Empty`
  (`crates/topo/src/splitting/finish.rs:111`,
  `crates/editor-core/src/eval/wire.rs:3304`).
  Readers turn it into an `Option` place by hand
  (`crates/editor-core/src/eval/wire.rs:858`, `:1433`, `:3310`).
- **A `None` place**, as in:
  - `FamilyPlace::body` (`crates/editor-core/src/eval/mod.rs:1193`);
  - `Piece::bodies` (`crates/editor-core/src/eval/mod.rs:1849`);
  - a split half projected through a port, which carries
    `BooleanValue::Empty` (`crates/editor-core/src/eval/wire.rs`,
    `split_port`).

The same ∅ therefore reaches a reader as a `Boolean` payload, as a split
side, or as a missing body. A reader that matches one spelling and not
the others treats ∅ as something else: a wrong-kind operand, or a body
it cannot find.

A related edge: an assemble whose every operand is ∅ grafts nothing.
It yields a `Body` of no solids rather than `BooleanValue::Empty`, as
an assemble over an empty domain already did. So ∅ has a fourth form,
a body with no solids, that only `solids(x)` reads as 0.

## Shape of a fix

The design is open. Several answers are viable and need weighing first:

- one ∅ in the payload vocabulary (e.g. `SplitSide` becomes
  `Option<Framed>`, and `BooleanValue::Empty` and a solid-less body
  collapse to it);
- keep the spellings and route every reader through one accessor
  (`one_body` and its family and split siblings).
