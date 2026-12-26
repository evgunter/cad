# Review: a wall's lowest point a hair from a corner on record

A single review, **full**: falsify the claims below, and run what a reading does not settle. Read `briefs/reviewer-common.md` first, then `briefs/a-corner-on-record-clears-the-touch-and-not-the-wall.md`, the brief of the unit that this one mends (PR 11219). The PR number, the frozen head and the merge base are in your prompt.

## What changed

`topo::census::stands_on` reads a wall that meets another face's plane where a touch is on record, and clears it when every touch is a recorded one. Since PR 11219 it refused sound bodies: a tilted disc, a ball or a torus whose lowest point is a few ε to 0.6·√ε past the corner that the census asks to have on record. With that corner on record nothing more was asked for, and the body was refused all the same. The PR's body has the table.

Two rules are new:

- **The trough of an edge** is the recorded corner's by `census::point::touch_end`, the rule that the carry goes by.
- **The lowest point inside a wall** (a crest of the carrier) is a recorded touch's where the carrier is a sphere, or a ring torus whose axis is decided to lean. The part of such a carrier that is at or below a height is connected, so a way leads from the crest to a boundary touch and never rises above it.

**Where the danger is.** Each rule clears what was refused. The P0 that PR 11219 closed was a wall that leaves a recorded corner, goes through the plate and comes up again, and passed in silence. So: **a body with a touch or a crossing that is on nobody's record, and `Ok`.** Send one at once. A sound body still refused is the lesser fault.

## Claims to falsify

1. **What the module says is shown**: a point of the wall within one zero of the plane is joined to a touch on record by a way on the wall that stays within three zeros of it. Check it against both new rules, with the numbers: the crest at `−z`, the touch at `+z`, the corner on record at the far end of its band, the edge's rounding.
2. **Connected.** By your own argument or sampling: the part of a sphere, and of a ring torus, at or below a height. At which lean, and at which ratio of the radii, does the torus's hold? A torus nearly level, whose ring rises by 0.5 to 100 ε all the way round. A ratio of 1 and a hair, where the hole closes.
3. **The way leaves the wall.** It then crosses the wall's boundary at a height in the band, and the edges' step has asked for a record there. Is that so of every edge of every loop: one on record as a seat, one whose trough is on record, a spline, an edge that `touch_end` does not read, a wall with an inner loop, a lone vertex? Two walls of one sphere or torus: can the way cross into the other, whose touch is with this face and on no record?
4. **Whose record.** The touch on record is with this face, `F`. Try a corner on record with another face of the slab, with the slab's edge, and with a second solid.
5. **`touch_end` with a carrier in place of a face.** Its other caller is the carry's `restated`: is every answer of that one as it was? What do the two take for the distance at which a touch is an end's, and is it the same one?
6. **The dangerous bodies.** At ε 1e-9, 1e-6 and 1.37e-12, each a real body through the public doors: a ball and a leaning torus pushed 2, 5, 20 and 1000 ε into the slab with the corner on record; a wall that touches at the recorded corner and again on the far side; a torus that touches by its outer circle at two places; a ball on the edge of a hole; PR 11219's own rows. All refused, each by a finding that names the touch.
7. **The table.** Take ten poses of each shape at random and build them your own way, not by the lane's generator. The same answers? Then three shapes that are not in it: an ellipsoid of a spline, a cone lying on its side, a cylinder's end tilted both ways.
8. **The rows.** Each mutant red under the row meant for it. Your own: the crest cleared whenever anything is on record; `leans` dropped; `touch_end` read of the wrong end; the ring torus's ratio not asked.
9. **The rows that dropped a finding.** `point_touch_records`' helper used to discard every `CensusUndecidable`, which is how this got to main. What does it print now, and does any other helper in the census's rows do the same?

The style half as always, with this besides: does `stands_on`'s module page still say what the code does, in the present tense, and is it no longer than it was?
