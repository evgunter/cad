---
id: a-grid-of-holes-in-one-profile-has-no-block-of-two-indices
kind: issue
title: A grid of holes in one profile is written as one index and two remainders, since a block inside a block is refused
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Found writing the `soapdish` stop. `each k { loop }` repeats a loop over one index, and a block whose body is a block refuses `ProgramRefusal::NestedBlock`, because what such a block's members are keyed by is not settled (`a-profiles-loop-list-repeats-a-loop-with-each`, *Not admitted in this unit*). That row is closed, and no live row holds the question.

A perforated plate, a grille or a pegboard is a grid of holes in one sketch. The refusal's recourse is to write the inner loops out, and then the inner count is no parameter. There is a spelling that keeps both counts, and it builds (3 × 4 holes, genus 12):

    h = index(rows * cols)
    each h { circle((pitch * scalar(h mod cols), pitch * scalar(h - h mod cols) / scalar(cols)), r) }

It is not one that a person would think of, the refusal does not mention it, and it names a hole by one running number. So when `cols` is edited, the name of the hole at row 1, column 0 denotes another hole, where a name keyed `(row, col)`, as `pncad::pattern::grid` keys a body, would stay.

**Wanted**: a block over two indices of one binder, its members keyed by both. `a-block-over-an-outer-index-keeps-its-inner-index` is the neighbour: it asks whether a block over a binder's outer index takes the inner one too, and the two want one answer. Until then the refusal's recourse could give the spelling above.
