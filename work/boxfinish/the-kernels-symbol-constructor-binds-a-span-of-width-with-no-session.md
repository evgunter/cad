---
id: the-kernels-symbol-constructor-binds-a-span-of-width-with-no-session
kind: issue
title: geom_core::Sym::param_over binds a span of width with no symbolic session installed, below the document's axis door
status: open
opened: 2026-12-13
priority: P3
cost: M
---

(Filed 2026-12-13 by BOXFINISH's named-span unit, from its sweep.)

**The finding.** The named-span unit makes the document's named axis
doors (`AxisScalar::axis_of` / `axis_of_in` at `Sym<T>`,
`crates/editor-core/src/analysis.rs`) refuse a span of width with no
symbolic session installed (`AxisRefusal::NeedsSession`). The
constructor below them, `geom_core::Sym::param_over`
(`crates/geom-core/src/sym.rs:5186`), takes a value of any width and,
"outside a session", drops the bracket and answers `param`: a symbol
whose value channel is wide and which no session will read. So does
`Sym::param` handed a wide `T`. In shipped code the only caller is the
document's door (`named_span`, which now checks first); every other
caller is a kernel crate's test (about thirty files across
`geom-core`, `geom-brep`, `topo`, `sweep` and three `editor-core`
rows), most of them inside a session by reading, none checked by
execution.

**Final state** (DESIGN `[unrepresentable]`): a symbol over a span of
width is minted only inside a session, either because the constructor
takes the session's handle (which needs a session to be a value, the
same design change the named-span unit names) or because it refuses
with none installed. Latent: no shipped path reaches it, so P3.
