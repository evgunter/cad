---
id: a-gap-through-material-does-not-point-at-a-distance
kind: issue
title: a gap picked across a wall reads -2 mm and nothing says that a distance asks for its thickness
status: closed
opened: 2026-12-23
priority: P2
cost: E
branch: ux/measure-faces
pr: 10145
closed: 2026-12-23
---

## Finding

A person who wants a wall at least 2 mm thick can pick its two faces and
choose `gap`. A gap is negative through material, so the requirement
reads `-2 mm >= 0 mm` and is broken, and no bound typed there asks for
the thickness. A `distance` over the same two faces does.

The choice's hover says so (`AssertionMeasure::meaning`,
`crates/viewer/src/combine.rs`), but nothing says it where the negative
number is read. The tool shows no measured value: the measure is a node,
and has no value until the commit.

## Drive

A 60 x 40 x 30 mm box, shelled to 2 mm. `Require`, `Assertion tool…`,
the outer and the inner side of one wall picked, `gap`, `Commit
assertion`. Properties then says `-2 mm >= 0 mm`, and nothing more.

## What is owed

Beside the negative reading, or in the tool once it can read the measure:
why it is negative, which is that the two faces look away from each other
whatever lies between them, and that a distance says how far apart they
are.

## Closed (2026-12-23)

PR 10145. A gap over two faces of one body that look away from each other says so, in the tool and beside its number, and that a distance says how far apart they are. It claims nothing of what is between them, since that can be air.
