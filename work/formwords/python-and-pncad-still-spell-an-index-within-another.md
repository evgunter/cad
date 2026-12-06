---
id: python-and-pncad-still-spell-an-index-within-another
kind: issue
title: Python's VarDecl.index and pncad's index_decl still spell a binder's second index as within
status: closed
opened: 2026-11-23
closed: 2026-12-04
---

The kernel stores a binder's further index as `IndexSeat::After(prev)`
(`crates/editor-core/src/var.rs`, `VarDecl::Index { after }`). Python and
pncad still spell it the old way:

- Python's `VarDecl.index(count, within=…)` (`crates/pncad-py/src/py/doc.rs`
  `VarDecl::index`, and the `within` getter).
- pncad's `pattern::index_decl(name, count, within)`
  (`crates/pncad/src/pattern.rs`).

Each lowers `within` to `after`, so the word no longer matches the
model. Rename it to `after`, or retire it in favour of
`Doc.each((m, n), …)` and the presets
(`python-writes-repetition-through-doc-each-and-binder-presets`).

## Actionable now (2026-12-04)

The binder door this item waited on is built (PR 8238, `Doc.each` and
the preset writers). PR 8238's review found a third hand-built
`VarDecl::Index { after }`, so three sites now spell a binder's further
index:
- `pncad::pattern::index_decl` (`crates/pncad/src/pattern.rs:39`), behind
  `within`;
- `Doc.each`'s `open` (`crates/pncad-py/src/py/each.rs:176`), which builds
  the declaration by hand;
- the viewer's `add_pattern` (`crates/viewer/src/session.rs:4522`).

Python's `VarDecl.index(count, within=…)` still says `within`. **Done
when** one spelling (`index_decl`, renamed `after`) builds the
declaration at all three sites, and Python's keyword says `after`, or is
retired in favour of `Doc.each((m, n), …)`.

## Closed (2026-12-04)

Of the item's two resolutions, **renamed to `after`**, not retired in
favour of `Doc.each((m, n), …)` (the orchestrator's ruling, 2026-12-04).
Three reasons:
1. `VarDecl.index` and `DocEdit.set_yields` stay public as the
   edit-by-edit spelling of a binder (PR 8238's docs present them so).
   Retiring the keyword would leave that spelling unable to write a
   binder's second index.
2. `test_pattern.py`'s `after_no_index` row drives the kernel's refusal
   from Python. Without the keyword, that refusal is unreachable from
   Python.
3. A loaded grid's second index has an `after` whichever way the
   keyword goes, so `VarDecl`'s getter and repr must name it, and they
   said `within`.

`within` and `after` were never ratified text: neither appears in
DESIGN.md nor any crate README, only in DESIGN-FORK-LOG row 99 (FORK-PAT
option B, history).

Built on `formwords/binders`:
- `pncad::pattern::index_def(count, after)` is the one spelling of an
  index's declaration, over `IndexRead` (a name or an id).
  `pattern::index_decl` builds on it. So do `Doc.each`'s `open`
  (`crates/pncad-py/src/py/each.rs`) and the viewer's `add_pattern`
  (`crates/viewer/src/session.rs`).
- Python: `VarDecl.index(count, after=…)`, the `VarDecl.after` getter,
  and the repr `VarDecl.index(n, after=…)`. Row:
  `test_pattern::…test_an_index_says_the_index_it_comes_after`.

The fresh-name ladders (`three-fresh-name-ladders-for-a-new-index`) did
not fall out of this: unifying them changes the viewer's index names. They
stay their own item.
