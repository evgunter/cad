---
id: the-early-forms-are-not-forgotten-when-a-bracket-moves
kind: issue
title: The leaf's early forms are not forgotten when Sym::param_over moves a bracket, though each is a function of the brackets
status: dispatched
opened: 2026-12-20
priority: P2
cost: E
branch: readreach/early-forms
---

Filed by BOXFINISH's form-remainder-bound lane (branch
`boxfinish/form-remainder-bound`), from the two designers' record on
`analysis/design-fork/gap-a-read-encloses`.

**What.** `Session`'s doc (`crates/geom-core/src/sym.rs`, "Caches valid
for the leaf") says `forms_early`, `trig_closed`, `reductions`,
`budget_frozen` and `budget_short` are each "a function of its key, the
dials and the brackets". `Sym::param_over`, where a bracket is new or
moved, clears `sess.points` and calls `sess.reads.forget` (the read
door's memo) and nothing else. So an early form built over one bracket
is served over the next: an early form takes a `select`'s arm where the
decision read (`sym::signed`) settles it over the brackets, which may
not hold over the moved bracket.

**Where it bites today.** Latent: the identity test's early pass reads
`forms_early`, and a bracket moves within one session only in tests
that call `param_over` twice (`sym::read`'s
`a_zero_across_a_moved_bracket_is_the_new_enclosures_alone` is one).
It becomes live where the read door reads a box-resolved form
(`the-read-doors-exact-method-reads-the-plain-form-where-a-selects-atoms-have-no-enclosure`).

**The fix.** Clear `forms_early` (and whichever of the other four the
doc's claim is true of) where `param_over` clears the read memo, or
key them by the brackets. A row that moves a bracket, then asks a
`select` whose arm the move changes, is red today.

**Not checked:** which of `trig_closed`, `reductions`, `budget_frozen`
and `budget_short` actually reads a bracket (a grep for `params` in
their builders would say); the doc claims all five do.
