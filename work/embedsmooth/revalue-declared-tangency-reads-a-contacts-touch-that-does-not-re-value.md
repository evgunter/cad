---
id: revalue-declared-tangency-reads-a-contacts-touch-that-does-not-re-value
kind: issue
title: revalue_declared_tangency is red on main: a contact's Touch and Crossing margins do not re-value
status: open
opened: 2026-12-24
priority: P2
cost: M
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

**The two `_apart_to_its_parting` rows stop earlier, on a pinned count (SCALAR,
2026-12-24).** On main at `edd4ff2ca82`, at the default ε, both fail the
assertion on (decisions in step before the parting, checks paired), which
comes before the one on what does not re-value:

| Row | counted | pinned |
|---|---|---|
| `revalue_boss_union_apart_to_its_parting` | (2949, 2158) | (2955, 2540) |
| `revalue_plate_param_apart_to_its_parting` | (4365, 6453) | (4415, 4061) |

What moved the counts was not looked for. On PR 10435's branch, whose reader
of a loop's turn takes 4 checks more in `plate_param`, `boss_union`'s checks
also differ with ε: 6,165 at 1e-6, 2,158 at 1e-9 and 2,251 at 1e-12, where
the row says its counts hold at every ε.
