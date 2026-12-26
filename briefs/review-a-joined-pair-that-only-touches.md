# Review: a face that passes a point more than once is read there

A single review, **full**: falsify the claims below, and run what a reading does not settle. Read `briefs/reviewer-common.md` first, then the lane's brief, `briefs/a-joined-pair-that-only-touches.md`. The PR number, the frozen head and the merge base are in your prompt.

Row: `work/scalar/a-union-that-built-refuses-joined-rest-unread-at-a-touching-boundary.md` (P1).

## What changed

`census::face_cone` (`crates/topo/src/census.rs`) reads a face's material about a point of its closure. At a vertex that the boundary passes more than once it used to answer `Unbuilt`, so an op whose pieces share only a stretch of rim there refused `JoinedRestUnread`. Now it answers one corner for each pass (`Cone::Passes`), and `Cone::some_sector` reads them: from each leaving edge, a question that is true of every sector holding one it is true of is asked of the sector to **each** arriving edge, and holds where it holds of all. Which arriving edge comes first is never decided.

**Where the danger is.** A refusal has become a reading. A pair that is now read as "no shared area" and does share some is joined with a crack inside it, and nothing says so: the volume is right, and tier 3′ passes. Only the surface area tells. Weigh that side first. A sound union that still refuses is the lesser fault.

## Claims to falsify

1. **The rule itself.** Write an oracle of your own, from the angles alone: a face's material at the point as a set of stretches of angle, from random loops that pass it one to five times, with struts, with notches a hair wide, and with two loops of the face through it. Compare `cones_meet` and `in_overlap_closure` over many pairs, in both orders and both facings. Report every wrong `Ok(false)` at once.
2. **It is asked only of questions that grow with the sector.** Three readers pass a closure (`corners_meet` through two levels, `Ray::holds` for one ray, and any other). Is each truly monotone when it reads by *touch* and not by angle, where two edges leave along one direction (`RayReader::of`)? A thin sector and the turn less that sector are the pair to try.
3. **A leaving and an arriving edge along one direction, of different passes.** An arc tangent to a line at the pinch, two arcs of slightly different radius, two straight edges a fraction of ε apart at their far ends. "Undecided" may not come out as "shares nothing" by way of another end that answers `Ok(false)`: is it sound where it does?
4. **The point, and its copies.** `corners` collects by `Geo::same_point`. Two vertices of one face that stand at one place under two `PointKey`s, within ε, joined by a contact on record: is one pass read, and the other left out? What does an op's own result hold there? A corner that sweeps over what the pass left out reads material that is not there; one that misses a pass misses material.
5. **What the old refusal caught by accident.** Faces that pass a vertex twice because of their *surface* and not of a pinch: a seamed cylinder's face at the seam's end, a cone's at its apex, a sphere's at its pole (one lune, two lunes), a torus's at the meeting of its two seams, a wrap edge's tip that other passes share. Is there a tangent plane at each, and is the material right at each? Say what the previous answer was.
6. **Every asker.** The gate of a union (`rests_over_area`), `Declared::confine`, the flush and the aligned searches, the arcs' reading, `shared_middles`. For each: what does it do now that it did not, and which *accepts* or *drops a finding* that it refused? `Declared::confine` absorbs a touch at a pinch where it used to refuse it. Build a body where the seat on record covers one of the passes' sectors and the touch is at another.
7. **`some_sector`'s comment on `Cone::Passes`**: "never one at a time". `shared_middles` takes the corners one at a time. Is that only a proposal that something later checks?
8. **The escalations.** `cones_meet` now pushes a cause only where the question stays unread. Does any caller count on a cause that is no longer pushed (`InteriorsUnread::Undecided` against `Unbuilt`, a finding's text, a recorder of margins)?
9. **The rows.** `a_touch_at_a_pinch_of_a_confirmed_pair_is_refused_undecidable` is gone and two stand in its place. Does each new row go red under its mutant? Try your own: the first arriving edge alone; `any` for `all`; the filter of `is_one_ray` dropped, and applied always; the mirrored facing not read.

Then the scenes: plain solids that stand on one another by a corner or an edge while a third lies along the same rim, in every order of the union, straight and round, at the default ε, 1e-6 and 1.37e-12. Read volume **and** surface area of each.

The style half: is `Cone`'s doc plain and true, are the comments no longer than they need be, and is the doc of `InteriorsUnread::Unbuilt` wrapped?
