---
id: python-lists-the-variables-that-are-no-numbers
kind: issue
title: Python has no list of the variables that are no numbers
status: open
opened: 2027-01-02
priority: P2
cost: E
---

`Doc.params` and `Doc.definitions` list a document's numbers by name, and
`Doc.vars` its free ones (`crates/pncad-py/pncad.pyi`). A pose, a selection,
a source, a table of threads and a size appear in none of them. A caller
who knows a name finds the variable by `Doc.var`, and one who does not
cannot learn that a loaded document holds a size.

What it wants: one list of every named variable with its kind.
