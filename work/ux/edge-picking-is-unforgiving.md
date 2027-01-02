---
id: edge-picking-is-unforgiving
kind: issue
title: picking an edge needs pixel accuracy, a miss says no pick and the picked edge is a faint hairline named in kernel words
status: open
opened: 2026-12-11
priority: P3
cost: M
---

## Finding

Driven: blend tool, two clicks on the plate's 5 mm vertical edges gave
"blend tool: no edge under the cursor — no pick taken". The one picked
edge is a faint cream hairline, named "the lateral edge over the start of
piece 1 of loop 0 step 0 of Extrude 1". Wanted: a pick tolerance of a
few px, a hovered/picked edge drawn heavy, and a short name.

## Met again in an exploratory drive (2026-12-23)

One place where the pick is refused with the pointer exactly on the edge
(`drive.rs`, main at `0561d22df`): an extrude's bottom edges, where the green outline of its own profile
is drawn over them. On a 60 × 40 × 30 mm box at 1280×800, blend tool open,
the front bottom edge refuses at (366, 622), on the line, with "no edge under
the cursor — no pick taken", and is taken at (366, 619), 3 px up on the
face. The other front bottom edge is the same at (617, 612) and (612, 612).
A person rounding a box's bottom aims at the line and is told that it is not
there. Not traced: whether the profile's edge takes the pick.

Since PR PRNUM (2027-01-02) an extrude's profile is not drawn, and so not
in the pick's contest, once the extrude has a value: this case no longer
has an outline over the edge. Not driven again.
