---
id: readers-of-a-constant-denominator-other-than-one-are-dead-under-the-fold
kind: issue
title: Nine readers still handle a constant denominator other than one, which the fold's invariant makes dead: delete them or keep them as defence
status: closed
opened: 2026-12-06
closed: 2026-12-24
priority: P3
cost: E
---

## What is there

Since PR 8169 a form's denominator is one or holds an indeterminate
(`crates/geom-core/src/sym/form.rs`, "No constant stands below the line",
asserted in `Form::held`). Nine readers still have an arm for a constant
denominator other than one, which that invariant makes unreachable
(review of PR 8169's fold pass, by inspection, line numbers at its head
`c8fdc1d7da`):

- `crates/geom-core/src/sym.rs` 3751, 3798, 3950;
- `crates/geom-core/src/sym/turn.rs` 279-282, 364-370;
- `crates/geom-core/src/sym/trig.rs` 163, 236;
- `crates/geom-core/src/sym/manifest.rs` 518;
- `crates/geom-core/src/sym/root.rs` 490.

Each computes the same value it did before the fold; nothing says whether
it relies on the invariant or is meant to survive without it.

## The question

Delete each arm and let the invariant carry it (with the `debug_assert`
as the guard), or keep each as defence and say so where it stands.

## Closed (2026-12-24, tracker clean-up): merged into `rule-g-s-exact-quotient-is-a-no-op-in-lowest-terms`

One change would do both; what this row asks for is carried under its own heading in `rule-g-s-exact-quotient-is-a-no-op-in-lowest-terms`.
