---
id: a-drafts-refusal-names-a-wall-though-another-may-have-turned-over-the-point
kind: issue
title: A draft's refusal names a wall though another may have turned over the point
status: closed
opened: 2026-12-25
priority: P3
cost: E
closed: 2026-12-25
pr: 11281
---

`topo/src/draft.rs` refuses a draft that moves a wall past a feature of the
part (`DraftError::Passes`), and names the wall and what it passed. By
reading, and driven by nobody, the names can be wrong in two ways:

- **`Plan::passed_by` reads an open question as "no wall".** It takes the
  first wall that `Wall::turned_over` says turned over the point. Where that
  question is left open for a wall, it goes on, and at a corner it names the
  one drafted wall there, though the wall left open may be the one.
- **`shells_nest` guesses with no wall named.** What was passed is then
  `of`'s face wherever the draft changed `around`. If it changed both shells,
  that is one of two, and a member of the box for which `passed_by` does name
  a wall, on `of`'s shell, says the other. So does `f64`, where several walls
  moved at once.

The draft is refused either way, so no body and no certificate rests on it.
Ledger row F75 says that the pick words a refusal; what the refusal then says
is to be true of every member as well.

**Cure:** a wall is named only where every wall's question is answered, and
where both shells changed and no wall is named, the refusal does not say which
passed the other. Rows: a draft of both shells, and a corner with one wall
left open.
