---
id: the-lift-lists-no-walk-of-a-ringed-face-so-a-plane-vertex-passed-more-than-once-refuses
kind: issue
title: A plane vertex the rim passes more than once is read only on a ringless face's two visits: a ring or a third visit refuses Structural
status: closed
closed: 2026-12-23
pr: 10014
opened: 2026-12-23
priority: P1
cost: M
branch: embedgate/rim-visits
---


## Finding

`injective::present_plane`'s sectors read a plane vertex the face's rim passes more than once as one two-line corner a visit, but only for exactly two visits, off the outer loop's walk of a face with no ring (`Boundary::outer`). The lift kept no walk once a ring had edges, and a cell with more than four line edges at the vertex never reached the sectors. Each such vertex was `Structural` at every depth, so the question refused a valid body `Uncertified { Departure }`:

- **on a ring:** a plate with two wedges meeting at a vertex of its top, whose ring passes the vertex twice;
- **at a third visit:** the same with three or four wedges, and a plate notched by four holes that meet at a vertex of its rim.

Traced on the at-rest gate's merge (`embedgate/plane-vertex-many-edges`), where six tests of main's refuse this way.

## What it does

The lift keeps every loop's walk (`Walk`), and the sectors read each visit of any loop. The visits are read off the walks, never off the edges' angles, and each is the two-line corner it was. Every other reader of the walk asks for the outer loop alone, as before, and gets none where the face has a ring.
