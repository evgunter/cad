---
id: pncad-py-holds-evaluation-side-logic-pncad-does-not-offer
kind: issue
title: pncad-py holds evaluation-side logic pncad does not offer: the product memo and its run_checks copy, the gated measurement, the history read, the node map's order
status: open
opened: 2026-12-05
priority: P2
cost: M
---


Found by BIND's façade audit (`the-python-facade-holds-code-that-is-not-a-call-to-the-rust-facade`).
Ev's rule (PR 5742): the Python façade holds no code that is not a call to the Rust façade.
These are the read-side sites. Each needs a pncad door shape, so none is a mechanical move.

- **`crates/pncad-py/src/product_memo.rs`**:
  - `ProductMemo` memoizes the gathered product (`d::product_recorded`) per tolerance in a
    `OnceLock`, which is a domain product cached in the binding.
  - `ProductMemo::paired` re-spells the DI3 pairing predicate, though `editor_core::ident::mispaired`
    is the same check and is `pub(crate)`.
  - `checks_report` copies `editor_core::run_checks`'s branch on `needs_a_subject`.
  - `body` / `body_and_names` chain the memo, `export::product_body_in_space` and the product's
    names.

  Owed: the product cached where editor-core caches census verdicts (`Census`'s `OnceLock`), or a
  public cache type, with `run_checks` and a `product_named` door reading it.
- **`crates/pncad-py/src/gated.rs` `gated_measurement`** (`Body.mass_properties`,
  `Body.validate_geometric_measured`). It is a three-call gesture: the budget check, then
  `topo::validate_geometric_certificate`, then `.measure`, with its own `GatedRefusal`. Owed:
  `pncad::topo::validate_geometric_measured`.
- **`crates/pncad-py/src/identity.rs` `interactive`** (`Doc()` with no seed). It is
  `random_document_id()` plus `ProfileDoc::empty`. The viewer repeats the pair (`app.rs`,
  `session.rs`). Owed: a pncad interactive-document door.
- **`crates/pncad-py/src/node_map.rs` `in_target_id_order`**. It re-sorts a refactor's `NodeMap`
  by target id. Owed: the ordered list on the split or inline outcome.
- **`py/store.rs` `Workspace.history` and `History.children`**.
  - `history` composes `HistoryArea::over`, the head, `attach` or `nodes`, an invented
    `UnknownId` and the cursor filter.
  - `children` filters by parent.

  Owed: `Workspace::history(id)` and `Attached::children`.
- **`py/value.rs`**:
  - `Evaluation.select` / `select_where` stitch the `one_body` family refusal to the infallible
    `select`. Owed: a refusing `select_one_body`.
  - `Value.bodies` lists every body a value denotes, flattening a split's sides.
  - `Evaluation.coincidences` runs `coincide::prove` on one node's rows. Related row:
    `coincide/python-coincidences-replays-the-document-per-node`.
  - `Evaluation.resolve`, Node arm, is a decision chain (`at_var`, `read_of_node`, `stranded_at`)
    ending in a binding-made `ValueError`. `viewer/src/nodes.rs` `pick_resolution` holds a
    parallel chain.
  - `Evaluation.reading`, on a measure refusal, re-runs `value(node)` to raise the root cause.
    That is the ladder `Evaluation::reading_spoken` holds as `pub(crate)`.
- **`py/step.rs` `CarrierPieces.__call__`**. It checks `step().admits(role)` and builds
  `StepHandleRefusal::RoleNotDrawn` itself. `ProfileProgram::piece` holds the same check.

What fixing it is: one pncad door per site, called in place of the composition.
