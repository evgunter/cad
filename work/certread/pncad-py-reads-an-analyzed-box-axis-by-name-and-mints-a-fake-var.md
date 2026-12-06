---
id: pncad-py-reads-an-analyzed-box-axis-by-name-and-mints-a-fake-var
kind: issue
title: pncad-py reads an analyzed box's axis by spoken name and mints a VarId(0,0) to call sample_offset: the analysis API has no by-name door
status: open
opened: 2026-12-05
priority: P3
cost: E
---


Found by BIND's façade audit (`the-python-facade-holds-code-that-is-not-a-call-to-the-rust-facade`).
In `crates/pncad-py/src/py/analysis.rs`:

- `AnalyzedBox::axis` (used by `get`, `tail_mass`, `box_mass`) scans the axes for one whose
  spoken name matches. `editor-core/src/analysis.rs` keys every read by `VarId`.
- `sample_offset` builds `SpokenVar::new(VarId::new(0, 0), Some(name))` to call
  `a::sample_offset`. The id is invented.
- `agreed` / `offset` and `AnalyzedBox::box_mass` check that an offset's dimension agrees with
  the axis's. The kernel's `Distribution` carries no dimension, so this check exists only in
  Python. Related row: `pydoor/doc-param-edit-doors-drop-the-python-dimension`.

What fixing it is: a by-name axis read on the analyzed box, a `sample_offset` that takes a name,
and typed offsets in the distribution constructors. `pncad-py` then calls them.
