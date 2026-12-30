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

**Cause, read.** An add of a whole feature is a sweep of the group's list (`AsNow::read`, `crates/viewer/src/group.rs`). There B is another version of box 2 than C, and gives way whole, with what it has beside that box. An add of one body does not do this (`AsNow::read_as_shown`).

**Done when** no add of a whole feature takes out a body whose material nothing else in the product has, unless the button says so, and both scenes are rows.
