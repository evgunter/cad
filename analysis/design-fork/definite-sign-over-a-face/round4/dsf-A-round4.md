# Round 4

## Signature

I sign `candidate3.md` as it stands, including report C's amendment and the `## Open` text.

**Report C's amendment is true and needed.** In both square cases a known point's signed stand-off is exactly what the datum reads at the line plus the tilt times the point's distance from it. With the line On only to within the band, the tilt times the distance alone over-reads by up to one band. At a corner the datum reads zero and nothing changes.

**The check asked for in point 1, by reading.** Yes on all three.

- The floor is an every-point claim. `geom_core::k_stats::decide_across`'s doc: "Across the region the reading stands inside `datum ± swing`"; "`floor` … a definite sign holds at every point".
- The swing is a tilt levered from above. `geom-brep/src/intersect.rs` `ruled_gap` calls `decide_across_reported(PC_PARALLEL_GAP, pc.r − |gap|, Margin::levered(frame.c, frame.lever), band)`: the datum is the wall's stand-off from the plane at the foot, and the swing is the axis's tilt levered at the reach's lever from the hinge. Its doc: "a definite sign here is a crossing or a clearance no tilt within the swing closes".
- It is reached in production. `ruled_gap` is the plane×cylinder section's gap row, not test code. `parallel_swing`, the cone's `pn_apex_section` and `coc_coaxial` in the same file read the same door, as does `topo/src/boolean/join.rs`.

So candidate 2 did forbid it, and the amendment is needed.

## The datum sentence beside the two-kinds sentence

It reads true. "A datum of two carriers past the band … says the carriers part somewhere, not that the extent holds a point where they do" is a statement about the datum's sign alone. The every-point kind is never the datum's sign: it is the datum's reading less the levered tilt, decided as one number, which the consumed-extent bullet states ("taken from it"). The two do not conflict:

- a tilt at an arm, alone: the bullet says "alone, the tilt times the lever proves no definite sign";
- an offset or a centre's separation, alone: it says nothing of the extent until the tilt's lever is taken from it;
- report B's spheres: the centres' separation is past the band, the levered swing is as large, the floor is not past the band, and the cap agrees. Both sentences give that.

One reading I can construct against it: where the swing is nothing (two planes parallel by structure), an offset past the band does put every point past it, and a reader holding only the lever bullet could take the sentence to forbid that. Inserting "by itself" after "says" removes it. I do not make this a condition of signing: the sentence is not false without it, and the next bullet licenses the case in terms.

## The two faulty mints under the two kinds

Both are the some-point kind, plainly.

- `face_alignment`'s `Oblique` says the face is not in the plane. It cannot be the every-point kind: the datum is read at a vertex that is On, so the face holds a point within the band, and the floor (that reading less the levered tilt) is never past it.
- The pair door's `Apart` says a face is not on the other's carrier, which is what PR 7926 routes on. The plane ladder's tilt rung is a tilt times the ball's radius with nothing taken from a datum, so it is "alone" and is neither kind.

A reader cannot take the far-distance reading for the every-point kind, for two reasons the text gives: the every-point kind is "a bound from below" on the cover's stand-off and a tilt times a far distance is a bound from above; and the consumed-extent bullet names the product alone as proving no definite sign.

The every-point reading can still prove an `Apart` soundly (two parallel planes whose offset less the levered tilt is past the band stand apart at every point, so at some point). That is the ladder's offset rung decided as one sum with its tilt rung, which is the repair report C's first report asked a row for.
