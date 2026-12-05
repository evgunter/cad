## For Ev

**Recommendation.** A direction that is not a bound gets its extent from
the face sector it lies in: how far that sector reaches along it. Inside
a wedge between bounds `a` and `b`, that is the wedge's far side along
the direction, the chord joining the two bounds' far ends. Every decision
of a direction against a sector (its plane, its rays, its place in it) is
levered at the lesser of two things: the direction's own extent, and the
sector's far side at that direction. The code holds this by construction:
a drawn direction is minted only by the wedge or sector it is drawn in,
which computes its unit and its extent together. Nothing is minted as
"the lesser of its two parents". Confidence: **likely**.

**Premise check (correction).** The question treats extent as something
a direction owns and asks what each kind of direction should own. It is
not the direction's. It belongs to the geometry the verdict is about: the
face the direction lies in, read along it. The approved text already says
so ("a verdict on it reads the extent it is used over: that same part,
or the face the direction lies in"). The build departs from that text
rather than the text failing. `Dir::drawn` takes "lesser of what it was
drawn between", which ignores where in the wedge the direction lies.
Near the long bound it reads the far bound's short arm. That is the
whole R1 class. (**likely**; the lane's trace of the refusing decision
is not in yet.)

**Terms.** *Arm / extent*: the length a quantity of unit vectors is
multiplied by to become metres, read from below (to claim a sign) and
from above (to act on a Zero). *Bound*: a sector's edge ray, whose arm is
its edge's reach. *Far side* of a wedge `(a, b)` along a unit `u` inside
it: write `u = α·â + β·b̂` with α, β ≥ 0. The far side is
`ρ(u) = 1 / (α/l_a + β/l_b)`, the distance along `u` to the chord from
`l_a·â` to `l_b·b̂`. A disc-shaped fan (a point inside an edge or a face)
has its reach as its far side in every direction.

**Why this is sound, and why 11:52Z stays answered (sure).** `ρ` grows
with each of `l_a` and `l_b`, so it is read at all-below and all-above
and bounds every length in between. The direction itself is a unit sum,
and its sign against any plane does not depend on any arm. The arms move
only a positive scalar. In the 11:52Z example, the mid direction
`unit(u0 + u1)` reads `+` at every pair of lengths. The −0.15 came from a
point whose direction moved with the lengths, and no such point is
formed here.

**Agreement with the base (sure, for exact arms).** The base's cut,
midpoint and meet were real points on exactly this chord, so their
distances equal `ρ`. Where every arm is exact, this answer reads the base's
lever at every direction drawn within a wedge. The head's minimum instead
over-reads deep in a wide wedge, where the chord dips toward the point.
Row R3 is that case: the mid of a near-half-turn wedge is decided off
its own plane. Under this answer it reads in band, as the base did.

**Each use (from the code).**
- *A cut* (`pieces`: a ray `r` of one face lying inside another face's
  wedge `W`): the end of a piece of `W`, at `W`'s far side along `r`.
  `r`'s own reach does not enter, because the piece is `W`'s; the base
  agrees.
- *A wedge's middle, a probe along a piece, a meet inside a piece*
  (`mid`, `between`, `meet` in `sectors_material`, `crosses`): the far
  side of the wedge they lie in. A sub-wedge of the chord has the same
  chord, so cutting and drawing again compose with no drift.
- *A parity arc's reference* (`references`): the far side of its wedge
  at the centroid or bisector.
- *A parity arc's point on a foreign plane* (the meet in
  `Cone::crossing`): it lies in no face, so it has no extent of its own.
  It is read at the sector whose plane it lies on, which is the only
  thing it is read against (its place in that sector).
- *A sector's plane as an operand* (`side`, the reader probe P1): the
  sector's far side at the direction's foot. If the foot lies outside the
  sector, that is the nearest bound's reach. The plane's reading and the
  place reading then use the same extent, so the two cannot split.
- *A whole nappe's centre*: the same question. The centre is a direction
  drawn inside the nappe, and the nappe's far side along its axis is the
  disc that closes the rulings' circle, at `l·cos α`. That was the base's
  depth, and the `1/cos α` growth in `material_round` goes away.

**Worked.**
- *R1 (post of height h).* My reading of the refusing decision: in
  `crosses`, the wall's piece from the arc tangent `t` (long arm) to the
  vertical `z` (arm `h`) straddles the box face `F1`, which holds the box
  edge `r`. `t` is barely in front of `F1` and `z` is behind it, so the
  meet `x` is almost exactly `t`. "Is `x` inside `F1`?" then reads
  `turn(r, x)`, which is the tilt `d`.
  - The head: `x` is drawn between `t` and `z`, so its arm is `h`, and
    the window grows as `escalate·0.3/h`.
  - Here: `x` lies at `β ∝ d` beside `t`, so `ρ_wall(x) ≈ l_t`. `F1`'s far
    side at `x` is about 0.3. The turn reads at 0.3 for every `h`: a
    window constant in `h`, like the base's 1.7e-8.

  All 60/450 and 59/15,552 rows of that sweep rest, if the trace confirms
  the reading.
- *Corner#135.* Its "second lesser arm" is not identified. The chord pulls
  `ρ` down by the short bound only in proportion to how far `x` turns from
  the long bound. It may still refuse where the base also refused at
  these readings. **unsure** until the trace is in.
- *Probe P1* (bounds at arm 1, probe at arm 1e3, tilted 1e-11, at 45°):
  `F`'s far side there is `1/√2`. Its side reads Zero and its place reads
  Inside, so the result is `Material::On`.
  - Head and base both say Out (side Positive), and the head's place read
    Inside at the same time.
  - At 1e-9, an edge lying within 7e-12 of a face over all of that face
    is on it. Out came from the plane beyond where the face is.

**What this newly does.**
- *Against the head:* it decides the R1 class. It refuses directions deep
  in near-half-turn wedges that the head decided (R3), as the base did.
- *Against the base:* it differs in three places.
  - Curved bounds with inexact arms, which the base never had.
  - References read at the chord, where the base's outer reading
    (`ArcReach::Out`) took the shorter ray.
  - **A new class, reported per PR 7140.** A bound longer than a face it
    lies across, within band of that face over the face's whole far side
    but off it beyond. The base read it off the face. This answer reads it
    on the face: Degenerate or coincident in `sectors_material`, On in a
    material reading. I hold this to be the right reading at the band,
    but it is a class the base decided and this refuses. **likely**.

**Alternatives.**
- *(B) Keep "lesser of the two parents" and make a cut keep `r`'s arm.*
  This is a patch. R1's meet is still drawn between `t` and `z` at `h`,
  so the class stays. It also leaves P1's split between side and place.
- *(C) One least arm for the whole cone.* Already rejected, and strictly
  worse.
- *(D) Side of a plane at the direction's own extent, as now.* It keeps
  the base's verdict on the new class above, at the cost of P1's split.
  I lean against it. The plane is a stand-in for a face, and the parity
  only counts crossings inside the face.

**What the type holds (§3).** `Dir { u, arm }` stays, with one sentence
per maker:
- A bound: its edge's reach.
- A direction drawn within a wedge: that wedge's far side along it, minted
  by the wedge (replacing `Dir::drawn`, which admits a unit outside its
  parents and a lesser arm that means no geometry).
- A disc fan's direction: the fan's reach.

Each sector holds its far side: per wedge, from its bounds' arms, or a
disc reach. `Sector::far_side(u)` is the one reader every decision takes
its second extent from. A parity arc's point on a plane is minted by that
plane's sector, so it never holds an arm of its own. A reader never forms
a lesser itself, except "own ∧ sector's far side" in one place.
Reversible: yes, since the far side is one function.

**Approved text.** The sentence stands; the build should meet it. As a
clarification only, since "the face the direction lies in" does not say
what a face's extent is along an interior direction, I propose the
following.
- Before: "A direction drawn between them has no extent of its own, and
  a verdict on it reads the extent it is used over: that same part, or
  the face the direction lies in."
- After: "A direction drawn between them has no extent of its own, and
  a verdict on it reads the extent it is used over: that same part, or
  the face the direction lies in, read along it as far as that face's
  sector runs (between two bounds, the chord joining their far ends). A
  verdict between a direction and a face's plane is levered at the lesser
  of the direction's extent and that face's, read along it."

Provenance: 82762ba6bc ([ev] PR, sector bound) and 6fa1b30ede (re-said
in quantifiers as Ev asked on PR 7948). Ev approved it on 2026-11-24 as
"go ahead and we'll see", not sure it is sound.

**Boolean's cones (next unit).** They inherit `Sector::far_side` and the
wedge-minted drawn directions. Their bound-side readings at each bound's
own reach become the bound case of the same rule. Against a face's
plane, that is own reach ∧ the face's far side there. That is a change
to its row as written.

## For the orchestrator

- **Assumed mechanism.** The lane's trace was not available. I inferred
  that R1's refusing decision is `crosses`: the meet `x` of a wall piece
  `(t, z)` on box face `F1`, then `Sector::place` → `turn(r, x)` at
  `min(0.3, h)`. This fits `escalate·0.3/h` and the "cut" note in the
  brief, but the brief blames `cut` and I blame `meet`/`drawn`. Both are
  `Dir::drawn`, so the recommendation holds either way. Check against the
  trace, then re-work the R1 paragraph.
- **Not checked.**
  - Corner#135 (`class.rs`, not read in depth).
  - How Edge/Inside fans are split into wedges. If they are quarter-turn
    wedges at one reach, the chord would under-read them, so the sector
    must say "disc".
  - Whether the base's `FaceSector::of_face` wedge points sit exactly at
    the edges' far ends. The "equals the base" claim rests on it.
- **The far-side extent rests on a premise, not a proof.** A face does
  not literally reach the chord along every interior direction (a notched
  face may not). The chord is the claim the base's real-point wedges
  already made. Neither the head's minimum nor the chord is a geometric
  guarantee. The doc text should say "as far as the sector runs" and not
  claim more.
- **Defects off the question.**
  - `Dir::side`'s doc ("at its own arm") is the P1 split. File it with the
    unit if (D) is not chosen.
  - `Picture::references` for `Dir` returns `[c, c]`, so the bisector
    fallback is dead in this picture. That is harmless, but it means one
    reference is tried twice.
- **Approved text: I propose changing it.** The change is a
  clarification, with no change of decision.
