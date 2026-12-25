---
id: a-file-whose-pick-reads-itself-aborts-the-load
kind: issue
title: A file whose pick reads itself overflows the stack or hangs in the load door, where every other definition cycle refuses
status: open
opened: 2026-12-25
priority: P3
cost: M
---

Found by reading; no file was built and loaded.

No edit door writes a pick (`VarDef::Pick`) that reaches itself, but a
file is data, and the load door does not refuse one before it walks it.
`Doc::definition_edges` (`crates/editor-core/src/doc.rs:1880`) gives
edges to `Defined`, `Pose`, `Pose2`, `Index` and `Source` and leaves out
`Pick`, so `Doc::expansion_fault` sees neither a pick cycle nor a cycle
of a source and a pick. The walks below follow picks with no memory of
where they have been.

**Two files that overflow the stack**, `p` a pick whose `placement` is
`p` (or two picks that read each other):

- **The product reads `p`.** `validate_snapshot`
  (`crates/editor-core/src/persist/check.rs`) asks
  `edit::product_fault` before its loop over picks. `product_fault`
  asks `Doc::space_of(p)`, and `SpaceWalk::var` (`doc.rs:5010`) calls
  itself on `pick.placement` without end. The kind check passes, since a
  pick is a `Body`.
- **A seat reads a selection of a member of `p`** (`p[k].face`). The
  earlier `Walk::Selection` asks `edit::selection_body_fault`, which
  calls `Doc::unresolved_read(p)` (`doc.rs:2972`), recursive in the same
  way.

**A pose that reads itself takes the second path too.** `flip` of `a` and
`flip` of `b`, reading each other, refuse as `PoseFault::Cycle` in
`Walk::Pose`. `Walk::Selection` runs before it, and `Doc::unresolved_read`
walks a pose's reads the same way (`doc.rs:2977`). So a seat that reads a
selection whose body read is `a[k]` overflows first: `selection_fault` asks
the body's kind only after `selection_body_fault`.

A stack overflow aborts the process, so a caller cannot catch it as a
`PersistError`.

**A file that hangs.** In `edit::pick_fault` (`edit.rs:2107`), the
closure `reach` steps to a pick's last `of` piece, and so do the pieces
it meets. Take `S = assemble{q, bolt}`, `C = place(S)`, a pick `a` of
`C` by `[q]`, and `q` a pick of another copy whose `of` ends in `q`
itself. `reach(q)` then never returns. `q` is refused when its own turn
comes, but only if it is asked before `a`: `definition_order` puts the
two in id order, since neither has an edge. `inside_part` (`edit.rs:2159`)
loops likewise over `placement`.

`Doc::pick_path`, `Doc::operation_of`, `Doc::source_steps` and
`edit::reached` all hold a seen set, or stop at a repeat, so these are
the walks that were missed.

## What is owed

One check, asked before any walk that follows a pick: a pick reaching
itself through `placement`, `of` or a source refuses as a
`SnapshotError` (`DefinitionCycle` says it already). Two ways:

- Give `Pick` its edges in `definition_edges`, and run
  `Walk::DefinitionCycle` ahead of `Walk::Selection`. That moves picks
  in `definition_order`, so check what is keyed or printed in that
  order.
- A walk of its own over picks and sources, run first.

`of` holds variables of the part when the copy is an instance's, so an
edge through `of` counts only where the document holds the variable.

Tests: the three files above, each made by editing a saved one, as
`named_source::the_load_refuses_a_source_cycle` does for sources.
