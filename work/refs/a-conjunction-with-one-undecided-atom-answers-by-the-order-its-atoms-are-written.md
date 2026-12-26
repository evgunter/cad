---
id: a-conjunction-with-one-undecided-atom-answers-by-the-order-its-atoms-are-written
kind: issue
title: A select_where conjunction with one undecided atom and one false one refuses or leaves the candidate out by the order they are written
status: open
opened: 2026-12-26
priority: P2
cost: E
---


`candidate_matches` (`crates/editor-core/src/names/geompred.rs`) asks a
candidate the atoms of a conjunction in the order written. The first that
is false settles it, and the first that is undecided refuses. Where one
atom is undecided of a candidate and another is false of it, the
conjunction is false whatever the undecided one would have said, and only
one of the two orders says so.

**A case.** On a 1 m cube standing on `floor`, ask the corners for
`Offset { from: floor, is: At(δ) }`, with `δ` between ε and K·ε, and
`Offset { from: floor, is: At(-0.5) }`. No corner is half way up, so the
answer is none. Written in that order the query refuses `InBand` at a floor
corner. Written the other way round it answers.

`docs/SELECT-DESIGN.md` §2 uses the order on purpose for one thing: a
surface kind put ahead of a lean leaves out the faces whose lean cannot be
read. That use survives if every atom is asked and a false one wins over a
refusal wherever it stands, since the kind atom is false of those faces.

`work/hone/boolean-conjunctions-of-two-readings-escalate-on-the-first-where-the-second-decides-false.md`
is the same shape in the booleans.

## Owed

A conjunction is false as soon as one of its atoms is, and refuses only
where none is false and one is undecided, with a test in both orders. §2's
sentence on the order then goes, which is a ratified text and is Ev's to
change. The recourses that say "put a kind ahead" (`LOOSE_OFFSET` and
`LOOSE_LEAN` in `crates/editor-core/src/decision.rs`, and the
`OffsetUnread` and `LeanUnread` sentences) become "add a kind".
