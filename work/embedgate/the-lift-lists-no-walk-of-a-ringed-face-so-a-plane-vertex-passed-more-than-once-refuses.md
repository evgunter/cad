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

`injective::present_plane`'s sectors read a plane vertex the face's rim passes more than once as one two-line corner a visit, but only for exactly two visits, off the outer loop's walk of a face with no ring. The lift kept no walk once a ring had edges, and a cell with more than four line edges at the vertex never reached the sectors. Each such cell was `Structural` at every depth, and a pair no other arm decides there refused `Uncertified { Departure }`.

**Where that refuses a body.** Finishing a body on main does not ask the question. Its callers are the shell verb, of its cavity, and whoever calls `clearance::embedded`.

- **At a third visit, on main:** a plate joined with four holes' prisms that meet at a vertex of its rim (`a_plate_notched_by_four_holes_at_one_vertex_is_embedded`). `clearance::embedded` refused it. Of 100 questions over sampled four-hole plates, 10 refused this way and are now `Embedded`; the other 90 answer as before.
- **On a ring, on the at-rest gate only:** the bodies there are the line bodies of `three_solids_on_one_line` whose top passes a vertex twice on a ring. On main they stop earlier, at edges that lie on each other and that only the gate's tie record admits (`Crosses`, or `Sliver` at the vertex). No body was found on main that needs a ring's visits: about 9,000 face pairs, over plates cut and joined with wedges, notches and pyramids at one vertex and over those line bodies, answer alike with the ring's walk and without it. The lift's half is pinned directly, by `a_ringed_faces_walks_are_its_loops_as_the_body_runs_them`.

Traced on the at-rest gate's merge (`embedgate/plane-vertex-many-edges`), where six tests of main's refuse this way.

## What it does

The lift keeps every loop's walk (`Walk`), and the sectors read each visit of any loop. The visits are read off the walks, never off the edges' angles, and each is the two-line corner it was. Every other reader of the walk asks for the outer loop alone, as before, and gets none where the face has a ring.
