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
  (`crates/editor-core/src/eval/mod.rs:1836`).
  `ValuePayload::one_body` reads it as `Some(None)`
  (`crates/editor-core/src/eval/mod.rs:1788`), and
  `ValuePayload::is_empty` asks for it alone
  (`crates/editor-core/src/eval/mod.rs:1800`).
- **`SplitSide::Empty`**, one half of a split
  (`crates/editor-core/src/eval/mod.rs:1899`).
  It is lowered from topo's `SplitPart::Empty`
  (`crates/topo/src/splitting/finish.rs:118`,
  `crates/editor-core/src/eval/wire.rs:3339`).
  Readers turn it into an `Option` place by hand
  (`crates/editor-core/src/eval/wire.rs:871`, `:1446`, `:3345`).
- **A `None` place**, as in:
  - `FamilyPlace::body` (`crates/editor-core/src/eval/mod.rs:1210`);
  - `Piece::bodies` (`crates/editor-core/src/eval/mod.rs:1873`);
  - a split half projected through a port, which carries
    `BooleanValue::Empty` (`crates/editor-core/src/eval/wire.rs:4191`,
    `split_port`, through `OpOut::empty_in`, `:91`).

The same ∅ therefore reaches a reader as a `Boolean` payload, as a split
side, or as a missing body. A reader that matches one spelling and not
the others treats ∅ as something else: a wrong-kind operand, or a body
it cannot find.

There is no fourth form. An assemble whose every operand is ∅, or that
reads a family holding no body, grafts nothing, and is
`BooleanValue::Empty` (`crates/editor-core/src/eval/wire.rs:5882`),
as a union or an intersect of no body is; no producer at a body seat
makes a `Body` of no solids.

## Shape of a fix

The design is open. Several answers are viable and need weighing first:

- one ∅ in the payload vocabulary (e.g. `SplitSide` becomes
  `Option<Framed>`, and `BooleanValue::Empty` and a solid-less body
  collapse to it);
- keep the spellings and route every reader through one accessor
  (`one_body` and its family and split siblings).
