---
id: the-readers-of-a-list-are-found-by-a-scan-of-every-node
kind: issue
title: A takeover finds the readers of a list by reading every node, once per list it visits, on each pick
status: open
opened: 2026-12-24
priority: P4
cost: E
---

Found by the review of PR 10530. `lists::readers` (`crates/viewer/src/lists.rs`) asks every node of the document what it reads, and the takeover's walks call it once for each node that they visit. A combine's offer is made at each pick. Not measured.

`Doc::readers` builds the same reverse edges once for a walk, and the document keeps other such indices (`Doc::placements_of_var`).
