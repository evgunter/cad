---
id: a-landing-lists-every-output-for-each-pick
kind: issue
title: A landing lists every output of the document for each node it indexes, so an edit among 400 copies takes most of a second
status: closed
opened: 2026-12-24
priority: P2
cost: E
closed: 2026-12-25
pr: 10879
---

`Evaluation::named_outputs` (`crates/editor-core/src/eval/mod.rs:365`)
answers one node's outputs by filtering every output of the document, and
`output_var` beside it finds one the same way. `NodePick::name_in`
(`crates/editor-core/src/resolve/pick.rs`) asks it for each edge and patch
of each node when a landing builds its pick index.

Measured in a release build at `opt-level = 1`, on an assembly of copies
of one part, each in a space of its own, adding one more: 0.1 s to the
picture at 100 copies and 0.8 to 1.0 s at 400. At 400, 73% of the landing's
samples stood in `named_outputs`, nearly all of it under
`pickindex::clear_of_drawn`, which measures where the new copy is drawn. A
frame asks none of it.

What done looks like: the outputs of a node are read off a table by node,
and adding a copy at 400 costs about four times what it does at 100.

## Closed

An evaluation holds the outputs of each node in a table by node
(`OutputPorts`, `crates/editor-core/src/eval/ports.rs`), and
`named_outputs` and `output_var` read that node's row of it.

One copy added to an assembly of copies, to the picture: seconds, medians
of three, a release build at `opt-level = 1` with nothing else building.

| copies | 100 | 200 | 400 | 400 over 100 |
|---|---|---|---|---|
| before | 0.263 | 0.670 | 2.01 | 7.6 |
| after | 0.199 | 0.358 | 0.726 | 3.7 |
