---
id: a-fold-steps-row-that-restates-a-judged-one-is-reported-as-a-second-finding
kind: issue
title: A coincidence that a pair's judgement decided is reported again, in the same words, for the fold step that met it too
status: dispatched
opened: 2026-12-25
priority: P2
cost: M
branch: partorder/the-cell-that-is-meant
---


Found by the review of PR 11244. Main has it.

Cut a rod of radius 3 by one prism whose edge lies on its wall, and by a second tool.
The pair's judgement publishes that the edge lies on the wall, and so does the step
that cuts with that prism, about the same two cells. `unproven_coincidence` reports
both, and the two findings read alike.

A step's row is dropped for a judged one only where both name one member vertex
(`restates`, `crates/editor-core/src/eval/wire.rs`, by
`NamedCoincidence::at_one_vertex`). A row that names an edge and a face, or two edges,
fixes no point by its cells, and the code keeps it as a decision of its own, because
one pair can meet at two points.

A step's row about a wall made of several faces is held against the judged rows already
(`saying_so`), and is dropped where one of them says it. Doing the same for every row
would close this. It would drop the second of two points as well, but both are in the
judged rows then, each with its own. What is to be checked is which pinned lists of
rows count the doubled ones.
