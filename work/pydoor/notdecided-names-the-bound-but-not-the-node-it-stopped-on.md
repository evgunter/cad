---
id: notdecided-names-the-bound-but-not-the-node-it-stopped-on
kind: issue
title: NotDecided says "budget" or "parted" and exposes neither the node nor what stopped or parted there
status: open
priority: P3
cost: E
opened: 2026-12-20
---

Left by `boxfinish/drive-totals`. A `Budget` refusal now carries the
node the refinement stopped on and what it was unsettled on
(`RefusalReason::Budget { kind, stopped_on }`, `StoppedOn` in
`crates/editor-core/src/drive.rs`). The binding's `NotDecided.budget`
getter (`crates/pncad-py/src/py/range.rs`) reads only the kind
(`budget_kind_tag`, `crates/pncad-py/src/tags.rs`), so a Python caller
told `"depth"` cannot say which node the range search stopped on,
though the Rust caller can.

**Done when** the binding exposes the stopped-on node (and its
unsettled kind) of a budget floor, or the program rules it out and
says why.

## Merged from `a-parted-reason-exposes-neither-its-node-nor-what-parted-to-python` (2026-12-24)

`RefusalReason::Parted { node, at }` reaches Python as the word `"parted"`. No getter gives `node`, nor `at`: which walk parted (choices or checks), how, and at which step along it. The Rust facade and the viewer's sentence have both. It wants a getter per field, or a `gap:` that says why not.

- 2026-12-24, tracker clean-up: P3, from unbanded: a Rust-to-Python gap in one report class.
