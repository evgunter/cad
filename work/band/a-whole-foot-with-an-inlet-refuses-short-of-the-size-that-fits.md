---
id: a-whole-foot-with-an-inlet-refuses-short-of-the-size-that-fits
kind: issue
title: "blend: the whole foot or mouth of an outline with an inlet refuses short of the size that fits, on two sides whose strips do not meet"
status: open
opened: 2026-12-29
priority: P2
cost: M
refs: [12207]
---


The screen of predicate 2 holds two requested sides of a face to the distance
between them, less both setbacks. PR 12207 lets two links of one chain past it
where the whole of one strip lies beyond the other's edge
(`strips::run_apart`). By reading, and not traced on the scenes below: where an
outline has an inlet, two of its sides can stand nearer than both setbacks,
neither strip wholly beyond the other's edge, and the two strips still not meet.

Of 2,800 scenes drawn by the review of PR 12207 (its `slot-draws`, branch
`borders/lost-regions-by-extent-review`), 14 are a whole foot or mouth of a
polygon with rounded corners that the review's own reading calls clear and that
refuses with "the blend sets back" more than there is "between this face's
edges". All 14 build at 12% of the size that fits. 9 of them are drawn at 97% of
it or more, and 5 refuse at 80%. `SAY=1 FROM=<id> COUNT=1 DUMP=1 cargo run`
prints one:

- 409, a mouth that fits to 0.4559, refused at 0.3647;
- 4404, a foot that fits to 0.2849, refused at 0.2279;
- 12311, a mouth that fits to 0.4872, refused at 0.3898.

The refusal says that the screen "is conservative by direction", and nothing
wrong is built. The recourse, a smaller size, works.

**What would close it**: the two strips read against each other as bounded
regions, in the manner of `surgery::ChordStrip`, where neither lies wholly
beyond the other's edge.
