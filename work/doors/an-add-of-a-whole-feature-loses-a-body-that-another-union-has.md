---
id: an-add-of-a-whole-feature-loses-a-body-that-another-union-has
kind: issue
title: An add of a whole feature takes a union out of its group, and with it a body that nothing else has
status: open
opened: 2026-12-30
priority: P1
cost: M
---

Found by the second look at PR 12199 (`91deeaefb8`). Measured there and on main at `088d686207`, with the same result.

A group in the product lists a pattern of three boxes. A is a union of boxes 0 and 2, and B one of boxes 1 and 2. An add of A brings both unions (4 boxes). Then C is made, a row of two of A. An add of C says "Replace Union with the pattern of Union in the product". The product is C alone, 4 boxes: B went, and **box 1 is in nothing**. The button does not say which union goes, since both have one name (`two-features-of-one-name-are-not-told-apart-in-a-sentence`). With C made first, the add of A is refused, and nothing is lost.

**A doubling beside it**, from the same look and not measured on main: with a split of each box and a union A of boxes 0 and 2, the group lists the upper halves 0 and 2. Add box 2, then A: both upper halves are there twice, once by themselves and once in A.

**Cured with PR 12360**: a version gives way only where everything that it comes from is in what is added too (`rivals_of`, `crates/viewer/src/group.rs`), for a whole feature as for one body. In the first scene B stays, and box 1 with it. In the second the upper halves give way to A. Rows: `unions_that_share_a_body_stand_side_by_side` in `crates/viewer/tests/one_body_at_a_time.rs`, for the first.

**Still open.** An add of a whole feature is a sweep of the group's list (`AsNow::read`), and no test asks of it that no body is lost: `Scene::loses_nothing` in `one_body_at_a_time.rs` asks that of an add of one body only. **One loss is left there**, as on main and said by the button: where a feature cuts box 0 with box 1 and the group lists the boxes, an add of the whole pattern has "the pattern of Extrude[0] and the pattern of Extrude[1]" give way to the cut, and box 1, the tool, is in nothing (3 boxes to 2). In the second scene box 2 also stays beside A, since it was added by itself and stands in the product's own list, which an add leaves as it was written.

**Done when** `loses_nothing` holds over adds of whole features too, for the scenes of that file, and the second scene is a row.
