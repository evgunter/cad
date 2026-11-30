# Round 4: candidate 3

## Signature

**I sign `candidate3.md` as it stands.**

**Amendment 1 is needed. I checked it by reading.**
- `geom_core::k_stats::decide_across_reported` decides the far row on `|datum| + swing`.
- Where that row is past the band, it decides the floor `near = (datum − swing)⁺ + (datum + swing)⁻`
  through `decide_nonzero`. Its doc says that floor's sign "holds at every point".
- The swing is a tilt levered at the row's reach, a lever read from above. `extent.rs`'s module
  doc and `intersect.rs` (`pc_parallel_gap`) say so.
- The door is reached in production from `geom-brep/src/locus.rs`, `intersect.rs` (several rows)
  and the boolean's join.

So the floor is a definite sign at every point, proved over the cover from a datum less a lever
read from above. It is sound, and candidate 2's "a definite sign says a point of it stands past
the band" together with "proves … no definite sign" forbade it.

**Amendment 2 is correct, with "alone" as the operative word.** It is the tilt times a far
distance, with nothing taken from a datum, that is the defect. Report A's check against the two
mints holds. Rule (a)'s datum at a vertex On the plane is within the band, so no floor is past it.
The plane ladder's tilt rung takes nothing from a datum.

**My amendment is in, as I wrote it.**

**The `## Open` item (report A's text) is acceptable.** The planes that can lever a definite sign
along a curved edge are the two faces' tangent planes at a station. So what is still undecided is
what each face is held against. "Serves their Zero only" states what the span's middle can carry.

## The datum sentence beside the two kinds

The sentence still reads true (sure). "A datum of two carriers past the band … says the carriers
part somewhere, not that the extent holds a point where they do" speaks of the datum on its own:
- past the band at its site, the carriers do part somewhere (at the site, or within the tilt's arm);
- it does not place a point of the extent there.

The every-point kind does not come from the datum on its own. It comes from the datum less the
swing, as the consumed-extent bullet says ("taken from it …; alone, … proves no definite sign").
So the two sentences do not conflict. A reader could still take the datum sentence to forbid
`decide_across`'s floor, so I would accept "on its own" after "past the band" as a gloss. I do not
require it: the next bullet makes the distinction explicit.

## Which kind each faulty mint is

- **`face_alignment`'s `Oblique`** is the some-point kind only. The datum is read at a vertex On
  the plane, so no floor can be past the band and the every-point kind never applies. It is read
  at a known point of the face, or along the contact on a curved face.
- **The pair door's `Apart`** is the some-point kind: a known point of one face standing past the
  band from the other face's carrier, as `torus_pair_witnessed` already reads it. It is the
  every-point kind only where a datum less a swing is read. For two planes that is the offset at
  the site less the tilt levered over the cover. The tilt rung on its own, which is the
  far-distance reading, is neither kind. The text's "alone" names it, so no reader can take it for
  the every-point kind.
