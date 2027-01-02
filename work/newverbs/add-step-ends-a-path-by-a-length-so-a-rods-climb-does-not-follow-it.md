---
id: add-step-ends-a-path-by-a-length-so-a-rods-climb-does-not-follow-it
kind: issue
title: Add step ends a path by a length, so a rod made of it has a climb that does not follow
status: open
opened: 2027-01-02
priority: P3
cost: E
---

**Add step**, the nearest button under a path's steps, adds a step that goes
a length, and not one that ends at a point. A rod made of an outline that
ends so has a climb that is a number (`crates/viewer/src/climb.rs`,
`written_rise`, which reads the last step's target alone). The hover says so
before the click. To have a climb that follows, the last step has to be
written again as one that ends at a point.

Two ways through: the rise of a path whose steps are all along its axes or
by lengths can be summed as it is written, or the step that Add step gives
a path ends at a point.

P3: the rod builds, and the hover says what it does not do.
