---
id: unparse-writes-a-whole-number-literal-with-a-trailing-point-zero
kind: issue
title: Doc::unparse writes an author's whole-number literal as 2.0, so every display echoes what nobody wrote
status: open
priority: P2
cost: M
opened: 2026-12-04
---

Found by the review of PR 8174 (`chrome/driven-shape`), which puts a
driven value's expression in front of the user wherever the value is
shown (`<name> = <expression> = <value>`, `crates/viewer/src/props.rs`
`Equation`).

The expression shown there is `Doc::unparse`
(`crates/editor-core/src/doc.rs:2167`), and that writes a dimensionless
literal through `write_quantity`
(`crates/editor-core/src/expr.rs:2602`, `Dimension::Scalar => format!("{value:?}")`).
So an author who typed `w / 2` reads `x = w / 2.0 = 0.035 m`, and one
who typed `2 * t` reads `2.0 * t`. The same spelling opens a driven
field's keyboard edit, so the text the user edits is not the text they
typed.

The `.0` is load-bearing in today's grammar: the comment at
`expr.rs:2595` explains that `2` parses as a `Count` and `2.0` as a
`Scalar`, so a bare `2` written back would not read back to the same
tree. A fix therefore has to keep the round trip. Possible routes:

- the literal remembers whether it was written as an integer that was
  coerced to a scalar;
- the printer writes `2` where the grammar's coercion would read it
  back to the same `Scalar`.

Nearest existing row: `work/vgeom/whether-a-formulas-source-spells-its-numbers-positionally.md`
is the nearest row. It covers the scientific spelling of large and
small literals on the same path, not the trailing `.0`.
