---
id: a-witness-rebuilds-refusal-spells-its-node-as-text
kind: issue
title: clearance: the witness rebuild's refusal spells the node it has no value for as text, so the mention is lost
status: dispatched
opened: 2026-11-23
priority: P3
cost: C
refs: [some-spoken-causes-and-reports-are-still-text]
branch: embedsmooth/quick-smallrefusals
---


Found by the OFFER sweep for spoken text that drops its mentions (`some-spoken-causes-and-reports-are-still-text`).

`verify_witness` (`crates/editor-core/src/clearance.rs`) rebuilds the violating pair at `f64` and, where the rebuild has no value for a face's node, writes `format!("the f64 rebuild has no value for a face of the violating pair: {standing}")` into its `Err(String)`. The `NodeStanding` is spelled by tag there, outside any sentence (so the flattening guard does not see it), and the text travels as `EngineRefusal::WitnessUnverified { what: String }` (`crates/topo/src/clearance.rs`), a topo type that cannot hold a kernel `Sentence`. The refusal a clearance then says names the node as words: the viewer cannot draw it as a link, and it is said by tag rather than as the document names it.

The neighbouring `SelectionRefusal::no_body` arm of the same closure (`framed_at`) is spelled the same way.

**The fix** wants the node carried beside the topo refusal (the kernel's `ClearanceRefusal` arm that wraps `EngineRefusal` can hold the standing, and say it as a piece), not a `Sentence` inside topo. The arm is said to be unreachable in practice (`measure-clearance-refused-carries-arms-its-door-never-raises`), so this is P3.

## 2026-12-26: read again, and it is a choice of shape

Still true. `ClearanceRefusal::Engine` holds `refusal` and `sides`, so the standing has nowhere to sit. `ClearanceRefusal::Stopped` shows one route: `verify_witness` records the stop in a `OnceLock` beside its `Err(String)`, and the query refuses with it before it reads the verdict. The standing cannot copy that as it is, because a stop ends the query whatever the sweep says, while a declined witness is one refusal among those the sweep may report (`settle` in `crates/topo/src/clearance.rs` keeps the first upper refusal and goes on). So someone has to choose: a field on `Engine`, filled only when the refusal reported is that `WitnessUnverified`, or an arm of its own that ends the query. The second changes what a query with a later verdict answers. Either one reaches `ClearanceRefusal`'s message, its payload and the files that name it (`eval/wire.rs`, five editor-core suites and `crates/pncad/tests/all.rs`).
