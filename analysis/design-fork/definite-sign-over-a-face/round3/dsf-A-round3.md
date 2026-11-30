# Round 3

## Signature

I sign `candidate2.md` with two amendments, three sentences in all. Everything else I sign as it stands, including choices 2 to 7 of the prompt.

**Why I do not sign it whole: two of its sentences forbid something sound.** The tree has a definite sign that speaks of every point of an extent, and it is proved over the cover with a lever read from above. `geom_core::k_stats::decide_across` takes the datum where its site reads it and a swing (a tilt levered at the row's reach), and decides on each side of `datum ± swing`: the far side a Zero "at every point", the floor `|datum| − swing` past the band "a definite sign holds at every point". It is in production: `geom-brep/src/intersect.rs` (`pc_parallel_gap`), `locus.rs`, `topo/src/boolean/join.rs`, and `extent.rs`'s module doc lists eight rows that read it. It is sound: every point's reading lies within the tilt times its distance of what the datum reads at the site.

The candidate says "A definite sign says a point of it stands past the band, and is read at a point known to lie on it" and "it proves a Zero and no definite sign". Read on the page, both make `decide_across`'s floor unlawful. Report B's round-2 scoping note saw the gap ("a side that a whole extent takes is a claim about every point, read over the cover like a Zero") and found no such verdict on the tree. This door is one.

The defect under repair is narrower than "a definite sign from a lever". It is a tilt times a lever, with nothing taken from a datum, minting the claim that some point parts. The amendments say that.

## Amendment 1: the lever bullet

From:

> A Zero over an extent says every point of it stands within the band, and is read over the cover: the cover's stand-off, or a bound on it from above. A definite sign says a point of it stands past the band, and is read at a point known to lie on it, as that point's own stand-off: a margin, with no arm.

To:

> A Zero over an extent says every point of it stands within the band, and is read over the cover: the cover's stand-off, or a bound on it from above. A definite sign says one of two things. That every point of the extent stands past the band on one side is read over the cover too, as a bound from below. That some point of it does, so that the extent is not within the band, is read at a point known to lie on it, as that point's own stand-off: a margin, with no arm.

## Amendment 2: the consumed-extent bullet

From:

> So a tilt levered from a site, added to what the datum reads there, bounds every point's stand-off from above: it proves a Zero and no definite sign.

To:

> So a tilt levered from a site bounds how far any point's stand-off lies from what the datum reads there: added to that reading it proves a Zero; taken from it, it proves that every point stands past the band; alone, the tilt times the lever proves no definite sign.

Checked against the two mints. Rule (a) reads its datum at a vertex On the plane, so the reading there is within the band, the floor is not past it, and no `Oblique` is proved over the cover. The plane ladder's tilt rung takes nothing from a datum, so it is "alone" and proves no `Apart`. Both then need a known point, as intended. (sure for the arithmetic; by reading for the callers)

## On the prompt's point 2 (which single sentence for a datum's sign)

Keep the one in the lever bullet. Report C's clause in the other place says "over the extent only a Zero carries across". That is not true of one datum: a datum's Zero carries across only in the sum with the others (`coincident_over_extent`; `extent.rs`: "decides that SUM, never the two terms one at a time"). As text it would license deciding the data one at a time.

## The `## Open` item

It changes. Under the candidate its first half is no longer a choice between two sites. A definite sign is levered from a line only for a point of a plane face against a plane, from the line the two planes meet along. Along a curved edge the planes that meet in a line are the two faces' tangent planes at a station, and they meet along the station's tangent line. So the station's tangent line is the only line that can lever anything, and only for a plane face's points against the other face's tangent plane there. The edge's carrier is not a line and levers no definite sign. What stays open is what the faces are held against, which the candidate's "the other carrier" does not settle for a dihedral. The pole half stands. Text:

> - What a dihedral along a curved edge holds each face against (the other face's tangent plane at a station, or its carrier), which fixes the site its Zero is levered from and the points its definite sign is read at; and the site and region of the joint turn at a pole. Both are levered from the span's middle, which serves their Zero only.

The last clause is a statement about the code PR 7619's unit builds. If that unit keeps a definite sign levered from the span's middle on a curved edge, the page no longer gives it one, and the unit has to follow or the clause has to be dropped as untrue.

## Is anything a new decision none of the first reports recommended?

Yes, one: the two-directions sentence now denies a lever from below on a curved edge (choice 5). All three first reports kept that sentence whole, and it changes what PR 7942's corner arm may hold for an arc. Without my amendments there would be a second: no definite sign read over a cover, which removes `decide_across`'s floor. No report recommended that either, and the amendments take it out.
