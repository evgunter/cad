---
id: most-python-doors-run-at-a-work-factor-of-one
kind: issue
title: Python's other doors that evaluate state no work factor, so they run at 1
status: open
opened: 2026-12-24
priority: P2
cost: M
---

A node whose search ran out of allowed work refuses with that as its
recourse (DESIGN `[failure]`), and names the work factor.
`evaluate(doc, work_factor=...)` is the one Python door that takes it.
The others that evaluate build default options, so they run at a factor
of 1 whatever the caller's own run was at:

| Door | Where |
|---|---|
| `Doc.constrain` | `crates/pncad-py/src/py/doc.rs:1342` |
| `Doc.place_mated` | `crates/pncad-py/src/py/doc.rs:1383` |
| `Doc.draw_on_face` | `crates/pncad-py/src/py/doc.rs:1797` |
| `Doc.take_over` | `crates/pncad-py/src/py/doc.rs:1881` |
| `Doc.corner_frame` | `crates/pncad-py/src/py/doc.rs:2087` |
| `Doc.remove_mate` | `crates/pncad-py/src/py/doc.rs:2133` |
| `solve_document` | `crates/pncad-py/src/py/mate.rs:1118` |
| the range search and `certified_range` | `crates/pncad-py/src/py/range.rs:883` (`stop_of`) |
| `monte_carlo` | `crates/pncad-py/src/py/analysis.rs:1230` |
| `split` | `crates/pncad-py/src/py/refactor.rs:469` |

So a document that `evaluate` answers at 4 can be refused at one of
these for a shell that reaches its cap at 1, and the caller has no
argument that follows the refusal. By inspection: no document that shows
it was built.

What is owed: each of them takes the factor as `evaluate` does, or the
reason it needs none. The kernel side has it already, in
`EvalOptions::allowance` and `Stop::allowance`. The viewer's half is
`work/vseam/the-viewer-cannot-allow-more-work.md`.
