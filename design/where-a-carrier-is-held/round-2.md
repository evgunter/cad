# Where a carrier is held: round 2 (designer B)

Written by a continuation of designer B that had the first report and not the first session. Code read at main `2fbbdaef7a`.
The settled points stand: I found no reason against any of them.

## 1. A cone's radius: its domain follows PR 10985, and the text need not say which (*likely*)

The form is one under both answers: the radius at the held point, with radius `r + k·h` at height `h` along the axis and `k > 0`.
- **Ev says yes (one nappe).** The radius is a length that is never negative, zero at the apex, and typed so. The axis runs from the
  apex into the nappe, so a narrowing wall turns its axis at the revolve. A negative radius would then be a second way to write the
  mirror nappe, which is what that PR rejects ("each could then be written in two ways"). A point beside the piece is on the nappe's
  own ray of the axis, so the principle never asks for a negative one.
- **Ev says no (double cone).** The radius is any finite number, and its sign says on which side of the apex the held circle stands.
- **The reason all three of us gave for the sign does not hold by itself.** "A revolve gives every wall one axis direction" is the
  revolve's convenience and no need of the form: turning the axis serves the same wall. So the sign is owed only under "no".
- **An offset past the apex.** It is the cone's case of a cylinder offset past its axis, which O1 refuses (`RadiusFloor`: "never
  returned as a surface that crosses itself"). Under "yes" a piece whose every radius would turn negative has no offset on its
  surface, and the door refuses on the number that would be stored, as a cylinder's does. Where only the held circle passes the
  moved apex and the piece does not (a file's point behind the piece), the offset, being a construction, holds the new cone at the
  image of a point of the piece. Under "no" the sign turns, the surface always has an offset (O1's sentence today), and whether the
  face passes the moved apex stays the face holder's question (`ReplaceFaceRead::ApexWindow`).
- The draft says "its radius there", neither signed nor a length, so it holds under both. Keep it so.

## 2. Import: the carrier's point nearest the world's origin, of those the box holds. I hold (*likely*)

- **One rule at the door.** `anchored_by_its_surfaces` is this rule for lines. A keeps it for lines and gives surfaces another.
- **A record that several faces wear has no one piece.** "The face's first vertex" reads the file's order of faces, and is beside one
  wearer and up to a diagonal from another. The carrier-alone rule reads nothing that a reordered file changes.
- **A vertex is file data, trusted to ε_in and open to healing**; the carrier is what is restated. The function's own doc gives this
  reason ("never where … its vertices stand").
- **Against the principle it costs what the kept arm already costs.** A file's own point is kept anywhere in the box, up to a
  diagonal from its piece. The restated arm is no farther, and it is the rarer arm (past 731 km at ε = 1e-9).
- What A's point buys is real and small: no left-over refusal after a trim and a long move below ε = 6.1e-12, for this arm only. It
  would move me if the kept arm changed too, and nobody proposes that. The world's origin is sound here for C's reason: a file has
  one, and nothing has moved yet. The draft names no rule, which is right: the rule is today's means.

## 3. A stated point is the user's; a split plane has none, so there I move to A (*likely*)

- **Split plane: A is right, on a fact I had not checked.** The editor's plane is `PoseValue::Plane { normal, offset }`, and
  `verbs/split.rs` lowers it at `plane_foot`, the point nearest the world's origin. `plane_through(point, normal)` discards its
  point. So nobody states that point: the lowering is the construction, and it chooses beside the body it cuts. Today's point is
  chosen from the world, the filed rule's defect in small. This removes A's first refusing body.
- **A sketch's plane and its caps: I hold, with C.** `profile::SketchPlane` is a frame with an origin, and the profile's coordinates
  are measured from it. A cap held there has the sketch's own numbers as its chart, with no subtraction. Held at a profile vertex,
  every pcurve is the user's number less a vertex, rounded, and which vertex is one more choice. A's second body refuses because
  its author stated the profile 900 m from the sketch's origin, in 900 m numbers. The recourse is the author's, at the least ε only.
  A's own open note (does a cap at a vertex lose an exact zero that a row reads) was not answered.
- So the principle has an order: a point that the author states, where there is one; otherwise one beside the piece.

## 4. No sentence in "Re-posing" (*sure*)

Its lever clause covers a quotient past `R`, and the draft's cone paragraph already says who asks for the apex. A's sentence would
say that a second time, in a section that names no carrier kind today.

## 5. The text: signed with three changes

1. First paragraph. The bold sentence says "at or beside the piece it serves", which the next paragraph (a file's point, kept
   anywhere in the box) and a sketch's origin both contradict. Write: "**A carrier is held at a point that its construction fixes,
   and that point is part of the carrier from then on.** Where the geometry has a point of its own, as a sphere's centre, it is that
   one. Any point of a plane, a line or an axis would serve, so there it is a choice: the point that the carrier's author states,
   where one is stated, and otherwise one at or beside the piece that the carrier is made for. It is made once, because …" (the
   rest as drafted).
2. "and at its apex where its piece reaches it" → "and at its apex where the piece that it is made for reaches it". The point is
   chosen once, so a later trim that leaves the apex behind does not unseat it, and the sentence should not read as if it did.
3. "asked for only by a reading of a piece that reaches it" → "asked for only by a reading over a region that reaches it". A reading
   has a region (PR 10986's unit, and "The consumed extent" today), and under PR 10985 a point behind the apex is measured to the
   apex itself, which is a reading and no piece. The sentence holds whichever way either PR is answered.

Optional: "restates the carrier about a point that the box holds, before …", which is what makes a second import change nothing.
The two deletions named under the draft are right.

## What I think is wrong in the reports

- **The offset, in A's report and in my own.** "The radius grows by `d·√(1 + k²)`" at a fixed point shifts every `v` by `d·k`. C's
  form (the held circle moves along the normal: `c − axis·d sin α`, `r + d cos α`) keeps every (u, v). I withdraw mine for C's.
- **A's "which nappe: the sign of the radius at the point"** is a reader that PR 10985 removes. It should not be planned before Ev
  answers.
- **C's "the choice is a gauge"** is true only until something is stored in the chart. C's reversal note (1 ↔ 2 "without moving
  geometry") holds for new mints alone. The draft does not use the word, rightly.
- **Was my own argument answered?** Nothing in A or C argues against round 1. Both confirm its premise checks (equal bits are not
  delivered, the left-over class below 6.1e-12, the reader classes). What moved me: the editor's plane has no point (3), C's
  offset (above), and PR 10985 on the radius (1). Each is a fact or an argument named there.
- **Not checked:** which point of the body the split's lowering should take; whether turning a narrowing wall's axis disturbs a
  revolve's shared seam direction (the cone unit's, under "yes").
