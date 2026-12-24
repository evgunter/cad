---
id: output-answers-none-for-a-copy-whose-body-is-gone
kind: issue
title: Doc.output answers None for a copy that is live but whose body is gone
status: open
opened: 2026-12-23
priority: P3
cost: E
---


## Finding

`Doc.output` (`crates/pncad-py/src/py/doc.rs`) documents `None` as "a node
the document does not hold". It asks `Doc::signature` first, and that is
also `None` where a placement is live and the body it reads, through its
source, was deleted: the port's kind is the kind of what it copies. So a
live copy's output reads as a node that is gone, though the variable is
there and `Doc::first_output` answers it.

Read from the code while sweeping `signature`'s callers for
[a placement over a source whose body is gone](../ux/a-placement-over-a-named-source-whose-body-is-gone-panics.md);
not run.

## Fix

Ask whether the node is live, and then the port's variable by
`first_output` or `output`; the signature is only the count that the
`ValueError` names.
