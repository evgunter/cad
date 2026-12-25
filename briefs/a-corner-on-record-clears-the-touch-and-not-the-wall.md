# A corner on record clears the touch, and not the whole wall

Common brief: `briefs/implementer-common.md`. Row: `work/scalar/a-vf-record-defers-a-whole-curved-face-pair-at-the-backstop.md` (**P0, a silent wrong answer on main**; moved from CENSUSREAD today, on main now or within minutes). Size H. Single FULL review.

Branch `scalar/a-corner-on-record-clears-the-touch-and-not-the-wall`, from `scalar/a-rest-whose-area-is-not-read-fixes` (PR 11106's fixes, `b4147d3872d` or later). PR 11106 is another lane's (`session_013mPGJ6K5sdzZV31NohDAP2`), is under fixes in the same functions, and merges first: take it by merge when it moves. **You do not wait for it and you do not mend its things.** That lane built the two bodies below; it can send you its probe.

## What is wrong

Arm 1 of the census's backstop (`backstop_face_proximity`, `crates/topo/src/census.rs`) looks at a pair of faces of two solids that no exact sweep reads. Where a vertex-on-face record names the plane and a corner of the wall, the arm passes over the pair (`planar_face_bridged`, `vf_deferred`), and leaves it to "the confirm pass". The confirm pass reads that one vertex. So nothing reads the rest of the wall against the rest of the face. The row has two bodies that overlap by 0.157 and 0.051 and that `validate_pseudomanifold` passes, with no records but those that the census itself asked for.

## The rule to meet

DESIGN `[topology.records]`: touching is always recorded, and a meeting with no record is never blessed. So **a record clears what it names**. A pair with a touch on record is clear only where the two faces are shown to meet along the touches on record *and nowhere else*. Then:

- shown to meet elsewhere: a finding that says so, by the kind it is (they pass through each other, or touch at a place with no record);
- not read: the pair stands as any other in this arm, `MayOverlap`. Loud is right, and a sound everyday body that turns loud is not: that is the work.

The shortcut is on two kinds of pair: a curved wall against the plane, and a *planar* face with an arc in its outline against the plane (the sunk lying cylinder of the row: one rim vertex exactly on the plate's top, its cap and its wall both passed over). Both are yours.

## First, a count, and ten lines to me before you build the reading

Over the fast sets of `topo`, `sweep`, `editor-core` and `step-import`: every pair that this shortcut passes over today, by the wall's kind, how it stands on the plane (square, tilted, tangent), how many of its corners are on record, and whether the body validates. That says which readings the sound bodies need. Then tell me:

1. The table, and what would turn loud with the shortcut simply removed.
2. Which reading you propose for each kind that occurs, and what of it exists. Places to look, none of them a ruling: the closed-form sections of a plane with a carrier (`geom_brep::intersect`, `plane_*_section_read`), of which a cylinder or a cone standing square has one circle and a torus two; the height of a spline wall over the plane, by its control net (a row of the net on the plane and every other row decided above it puts the wall above the plane but for that edge); `face_cover_toward` and `face_support_along`; `in_plane` for the planar pair; `stands.rs`.
3. What of the pair the reading covers: the wall against the *plane* is stronger than against the *face*. Does a sound body need the weaker one (a post at the slab's rim whose wall goes down past its side)?
4. Whether another reader passes a pair over in the same way on one record: a recorded pair of curved faces (`declared.faces`), arm 2, the self-touch gate, `contact_verify`, the Boolean's operand gate. Search the shape, and not the name.
5. Whether `in_plane` and arm 1 read a wall that *touches* the plane a second time and does not pass it (a tube that comes down and just touches): that is a touch with no record, and is not blessed either.

## Then, if the reading carries it

**A round seat with its face pair on record needs no joint.** Its wall meets the plane along the seat's own outline, which the pair's record covers. PR 11106 has the census ask for the joints until this lands, because they are what clears the wall today. Once the reading clears it, the pair alone is enough: the census no longer names those joints, and `seat_meetings` goes or shrinks. Joints with no pair stay what PR 11106 makes them. If this makes the unit much larger, say so, and it is a second PR.

## Rows

- **Two poses that PR 11106 leaves to you** (`review_rest_sunk` on `scalar/review-a-rest-whose-area`): a round post on a stair's tread, let 0.2 or 0.01 into the riser, and one only tangent to it, every touch named and recorded. After PR 11106 both end in four `MayOverlap` with nothing left to record. Main says `TouchInterference` of the sunk one, and that decided answer comes back with your reading of the post's wall against the riser. The tangent one is a sound body: it ends clean, or names a contact that can be recorded.
- The row's two bodies, the sunk lying cylinder, and a post that touches at a corner and again at an interior tangency. Each with nothing recorded, with what the census asks for recorded and asked again until it names no more, and with the pair: never `Ok`. In both orders of the solids, and turned out of the axes.
- Sound ones beside them that stay `Ok` with their records: a round post and a tube of arcs on a slab, a cone, a dome cut flat, a torus segment, a lofted post, a block with rounded corners, a post at the slab's rim.
- A dip below the plane by 1e-6, by a few ε, and by less than ε, at ε 1e-9, 1e-6 and 1.37e-12.
- A mutant for each way of clearing a pair.

**Before the merge**: the four fast sets at the final head, and a table of every body whose verdict changed. A sound body that newly refuses is a finding to bring to me, and not a cost to accept.

Tell me at once if an *operator* builds an overlapping body by this path (a union, a cut, an assembly finish): so far that is excluded by reading only.

## Ruled 2026-12-25 17:15Z, after the count

Fast sets of four crates at `b4147d3872d`: five tests reach the shortcut, 18 passes, and the three that validate all stand wholly above the plane. Two PRs.

1. **The P0.** The shortcut goes, for an edge-on-face record's vertices as well. A wall is clear where every boundary edge and crest is decided on the plane's outward side, except at what is on record; a spline by the coefficients of its split pieces, not of its raw net. Everything else is `MayOverlap`. A round seat's recorded pair needs no joints. Rows: a foot that flares tangent to the plate stays clean; the row's bodies with torus and spline walls; a post with a corner on record and a tangency that is not.
2. **The section, stacked.** For every wall and plane pair that no gap parts: a run of the section inside both faces and not on record is a finding, a pass-through or a touch. It turns `MayOverlap` into a decided answer (the post at a riser). Its cost per pair first.
