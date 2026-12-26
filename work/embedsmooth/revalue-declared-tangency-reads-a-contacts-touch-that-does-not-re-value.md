---
id: revalue-declared-tangency-reads-a-contacts-touch-that-does-not-re-value
kind: issue
title: revalue_declared_tangency is red on main: a contact's Touch and Crossing margins do not re-value
status: closed
opened: 2026-12-24
priority: P2
cost: M
closed: 2026-12-24
pr: 10642
---

**What happens.** The slow-set row
`editor-core::all revalue_corpus::revalue_declared_tangency` fails on main at
`0e1abbc94e`, run alone at the default ε. Main's own text, cut where the
list of decisions seen begins:

```text
thread 'revalue_corpus::revalue_declared_tangency' panicked at crates/editor-core/tests/revalue_corpus.rs:457:5:
assertion `left == right` failed: declared_tangency: the predicates whose margin re-values away from the p1 build (laundered: a computed value re-entered as a constant) — Found { compared: 4014, moved: 2811, drifted: 0, opaque: 76, escalated: 0, laundered: {"geom_brep::ContactRead::Crossing", "geom_brep::ContactRead::Touch"}, after_flip: {}, flips: [], mode: Some(Apart), seen: {…
  left: {"geom_brep::ContactRead::Crossing", "geom_brep::ContactRead::Touch"}
 right: {}
```

So under two decisions of the contact reader, a margin evaluated from the
first build's expression at the second build's parameters is not the margin
the second build took.

**What is known.**

- It is red at `b1b9779bc2` too. On that main merged into the at-rest gate's
  branch the list held `Touch` alone; between the two mains PR 10178 changed
  the contact reader.
- It passed on the gate's branch with main at `f6c8ec80dd` merged in.

**Where to look, a guess.** Both decisions are taken in
`crates/geom-brep/src/contact.rs`, which PR 9707 rewrote between those mains.
No run separates that PR from the others of its range.

**Why no check showed it.** The row is in the slow set, which a pull request's
checks do not run.

**It is eight rows, and `Crossing` in all of them (SCALAR, 2026-12-24 06:49Z).** On main at
`94615570618`, all sixteen slow `revalue` rows of `editor-core` at the
default ε:

| Row | What does not re-value |
|---|---|
| `revalue_declared_tangency` | `Crossing` and `Touch` |
| `revalue_a_chart_on_a_cap_tilted_at_zero` | `Crossing` |
| `revalue_measured_web` | `Crossing` |
| `revalue_cut_cylinder` | `Crossing` |
| `revalue_boss_union`, and its `_apart_to_its_parting` | `Crossing` |
| `revalue_plate_param`, and its `_apart_to_its_parting` | `Crossing` |

The other eight pass. The same eight fail on PR 10173's merge with main, with
the same decisions, so they are not that PR's. To run them, in a minute or
three once built:

`RUST_MIN_STACK=8388608 cargo nextest run --profile ci -p editor-core --no-fail-fast --ignore-default-filter -E 'test(revalue)'`

**Narrowed (ONECOPY, 2026-12-24).** At `8dc1c6c98e`, the first parent of PR 10178's merge, `revalue_measured_web` and the two `_apart_to_its_parting` rows pass at the default ε. With main at `d2f6c0e86f` merged into PR 10358's branch, they fail. PR 10178's merge itself was not run, so PRs merged between it and `d2f6c0e86f` are not ruled out.

**PR 10178 brings it in (ONECOPY, 2026-12-24).** `revalue_measured_web` at the default ε passes at `8dc1c6c98e`, the merge's first parent, and fails at the merge itself, `cd1e5e3ca77`, on `ContactRead::Crossing` alone. The other seven rows were not run there, and neither was the merge's second parent.

## Closed

**Closed (PR 10642).** Two causes, both the contact reader's.

- `Touch`, since PR 9707: a norm's coefficient that reads exactly 0 became the
  literal constant 0 (`Norms::magnitude`). The expression now holds the choice.
- `Crossing`, since PR 10178: a cover recorded the piece closest to the band,
  picked by value, and rounding alone tells tied pieces apart, so the two
  builds recorded different ones. A cover's pieces are now one decision, over
  their least margin or their greatest touch.

`contact::tests::a_covers_decisions_hold_at_other_parameters` holds both in
the `ci` set. No contact margin is laundered in any of the eight rows at any
ε. Seven of them pass; `revalue_boss_union_apart_to_its_parting` is off a
count pin that other merges moved
(`work/green/boss-unions-checks-pair-to-another-count-at-each-eps.md`).
