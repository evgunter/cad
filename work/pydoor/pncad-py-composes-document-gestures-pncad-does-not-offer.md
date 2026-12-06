---
id: pncad-py-composes-document-gestures-pncad-does-not-offer
kind: issue
title: pncad-py composes document gestures pncad does not offer: take_over by copies, a labelled insert, the pattern presets, the binder's naming and ends
status: open
opened: 2026-12-05
priority: P2
cost: M
---


Found by BIND's façade audit (`the-python-facade-holds-code-that-is-not-a-call-to-the-rust-facade`).
Ev's rule (PR 5742): the Python façade holds no code that is not a call to the Rust façade.
Each site below is a gesture or a policy that lives only in `crates/pncad-py`, so a Rust caller
and the viewer cannot reach it. None is a mechanical move, because each needs a new pncad door shape.

- **`Doc.take_over`** (`py/doc.rs`, `Doc::take_over`, near line 2098). It maps copies to their
  sources, refuses a repeated copy, and refuses two placements that share a source
  (`TakeOverSharedSource`, a rule raised nowhere else). Then it deduplicates and calls
  `d::take_over` on the sources. Owed: a pncad door that takes the copies (for example
  `take_over_copies`) and owns those refusals.
- **A labelled insert** (`Doc::minting` / `insert_node` / `insert_edit`, and the `label=` tail of
  `Doc.draw_on_face`). Each is an insert followed by `DocEdit::SetLabel` on the minted id,
  recorded as one action. Owed: a labelled insert in pncad, either a `Recording` method or a
  `label` on the insert edit.
- **The pattern presets** (`Doc.linear_pattern` / `grid` / `circular_pattern` / `bolt_circle`,
  plus `py/each.rs` `preset`). Each is one action holding the binder (`each::preset`), the
  pattern node and its yields. A circular ring with no `step` is decided to be a full ring of the
  binder's count. `ring_axis` defaults a mated ring's slide to zero and refuses `slide=` with
  `About` by its own rule. The related row `a-full-ring-step-copies-its-count-formula` is about
  the lowering, not about where this lives.
- **The binder** (`py/each.rs`):
  - `fresh` and `open` own the index naming rule (stem `k`, `{stem}{at}`, collision suffix `_2`…).
  - `open` assembles `DocEdit::DeclareVar` from `index_def` and chains each index after the
    previous one.
  - `ends` computes the yields (the nodes added inside the binder, minus assertions, minus those
    another added node reads). That is pure graph logic, and `pncad::pattern` has no door for it.
- **`MembersArg::bodies`** (`py/doc.rs`). It decides the splice rule: a plain read becomes
  `Bodies::Spelled([Spell::All(read)])` and an indexed read becomes `Bodies::one`. No `Bodies`
  constructor states this.
- **`Node.assertion`** (`py/doc.rs`). It picks the claim value's dimension: a scalar-kinded `Var`
  is read at its own kind's dimension, and anything else at the bound's.
- **`DocEdit.set_param`** (`py/doc.rs`). It branches on `slot.dimension()` to choose
  `SlotValue::Read` or `SlotValue::Formula`. Related row: `doc-param-edit-doors-drop-the-python-dimension`.
- **`loops_on_face`** (`py/doc.rs`). It rewrites the `loop_` index inside a
  `SlotDimensionMismatch` that `chain_loops(vec![chain])` returned. Owed: a `chain_loops` over the
  whole list, or one that takes the loop's index.
- **`Doc.assert_quieting`** (`py/doc.rs`). It checks the finding's evaluation is of this document
  itself, because `Quieting::edits` does not.
- **`Doc.constrain` / `Doc.remove_mate`** (`py/doc.rs`). Both pass `EvalOptions::default()`, which
  has no resolver, into a gesture that reads the copy's geometry, so an instance's part cannot
  resolve. `draw_on_face` and `take_over` take `resolver=` and these do not.
- **`Formula.ratio`** (`py/expr.rs`). It reads arbitrarily wide ints, reduces them by GCD and
  range-checks them; `Formula::ratio(i64, u64)` takes only narrow ints. **`Formula.params`** sorts
  and deduplicates `named_reads`, and no `param_names()` door exists.
- **`RangeSearch` / `certified_range`** (`py/range.rs`).
  - `certified_range` repeats `pncad::analysis::certified_range`'s loop over its own
    `RangeSearch`.
  - `budget` replaces `RangeBudget::for_seed`'s `max_depth`.
  - `RangeSearch.__new__` defaults `max_replays` to `usize::MAX`.
  - `admitted` stitches together the seed, `admit` and a dimension check.
  - `RangeField::read` mints `VarId::new(0, 0)` inside a `NotAContinuousParam` refusal for an
    unknown name.

- **`py/measure.rs` `sited` and `MeasurePrimitive.solids`**: these choose how a family member's
  body is read. `(xs[i], name)` becomes `Operand::select(..)` / `Operand::source(..)` /
  `SitedRef::new`, and a plain body becomes `at.read()`. That is the binding deciding the
  operand shape for a cell. Owed: a pncad constructor such as `Operand::cell(at, name)` that
  states it once.

**The invented `VarId::new(0, 0)` is one class across two rows.** This row's
`RangeField::read` (`py/range.rs`) and
`certread/pncad-py-reads-an-analyzed-box-axis-by-name-and-mints-a-fake-var` (`py/analysis.rs`
`sample_offset`) both make up an id because a kernel door keys by `VarId` and the caller holds a
name. Fix them together: each kernel door gains a by-name read, or a refusal that names the name.

What fixing it is: one pncad door per gesture, each called by `pncad-py` in place of the
composition. Move the site in the same PR that adds the door.
