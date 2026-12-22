---
id: notdecided-names-the-bound-but-not-the-node-it-stopped-on
kind: issue
title: NotDecided.budget names the bound a range ran out of but not the node it stopped on
status: open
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
