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
symbolic session installed (`SpanRefusal::NeedsSession`). The
constructor below them, `geom_core::Sym::param_over`
(`crates/geom-core/src/sym.rs:5180`), takes a value of any width and,
"outside a session", drops the bracket and answers `param`: a symbol
whose value channel is wide and which no session will read. So does
`Sym::param` handed a wide `T`. In shipped code the only caller is the
document's door (`named_span`, which now checks first); every other
caller is test code (each call site read to sit in a test module or a rows file): 62 files in the kernel crates (by
`grep -rl 'param_over(\|Sym::param(\|::param(ParamSymbol'`, 2026-12-13:
`geom-core` 34, its defining file among them, `sweep` 9, `geom-brep` 9,
`topo` 7, `profile` 3; PR 9196's review counted 57 with a narrower
pattern) and six `editor-core` test files (`revalue_corpus`,
`intent_vars_2_table`, `intent_vars_3_readers`, `intent_s4_h_placed`,
`m10_9_evidence_interval`, `intent_literals_d_constants`), most of them
inside a session by reading, none checked by execution.

**Final state** (DESIGN `[unrepresentable]`): a symbol over a span of
width is minted only inside a session, either because the constructor
takes the session's handle (which needs a session to be a value, the
same design change the named-span unit names) or because it refuses
with none installed. Latent: no shipped path reaches it, so P3.
