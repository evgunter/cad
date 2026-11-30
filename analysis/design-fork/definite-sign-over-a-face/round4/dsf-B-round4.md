# Round 4: candidate 3

## Signature

I sign `candidate3.md` with two phrase amendments, both in the lever bullet. Everything else I
sign as it stands: amendment 2, report C's one-sum amendment, and report A's `## Open` text.

## Amendment 1 is needed

I checked report A's claim against the code; it holds (sure).
- `geom_core::k_stats::decide_across` decides `far = |datum| + swing` as the Zero, and the floor
  `|datum| − swing` as "a definite sign holds at every point".
- Its `swing` is "the most a term the caller admitted (a tilt levered at the row's own reach …)
  moves that reading": a bound on the tilt's motion, read from above.
- It is reached in production from `intersect.rs`, `locus.rs` and five `pair_section` arms.

So candidate 2 forbade a sound door. Report A was right; my round-3 signature missed it.

## The two amendments, with reasons

**(i) The every-point kind.** In "That every point of the extent stands past the band on one
side is read over the cover too, as a bound from below", change "as a bound from below" to
"as a bound from below on its stand-off".

Reason: bare, it can be read as a *lever* from below. The text this replaces said "reads the
extent from below", and that reading is the defect. The consumed-extent bullet's "taken from it"
already puts the lever above; this phrase stops the lever bullet from saying otherwise.

**(ii) The datum sentence beside the two kinds.** As it stands it is false beside the every-point
kind. A datum past the band by more than the levered tilt does say the extent holds such a point,
and every point is one; `decide_across`'s floor says exactly that. Replace it with:

> A datum of two carriers past the band (a tilt at an arm, an offset, a centre's separation) says
> by itself that the carriers part somewhere, not that the extent holds a point where they do.

"By itself" is what makes it true. The datum less the tilt's bound is the consumed-extent
bullet's "taken from it", and that bullet already says what it proves.

## Which kind each faulty mint is

**`face_alignment`'s `Oblique` is the some-point kind only** (likely, by reading). Its datum is
read at a vertex that is On the plane, so `|datum| − swing` is never past the band. It needs a
known point of the face (or of the contact).

**The pair door's `Apart` is either kind, by how it is minted:**
- An offset rung less the tilt's bound over the cover is the every-point kind, and sound
  (parallel planes 10ε apart).
- The tilt rung alone is neither kind. It needs a witness, which makes it the some-point kind.

**Why no reader can take the far-distance reading for the every-point kind.** That kind is the
datum *less* the tilt levered from above. The far-distance reading is the tilt *alone*, which the
consumed-extent bullet says "proves no definite sign".
