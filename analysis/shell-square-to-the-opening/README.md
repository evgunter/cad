# Building *square* as square to the opening

Notes for whoever builds the end that PR 12367 describes: a wall's inner side
ends as in *flat*, or goes straight out along the opened face's normals from
where the moved face lies `t` below the opened one, whichever leaves the
narrower rim. Written 2026-12-30 from PR 10930's code
(`crates/topo/src/shell/square.rs`, `crates/topo/src/square_end.rs`), which
ends a wall square to itself.

**Nothing here was built.** What a script measured is said to be measured, and
the rest is reasoning.

## "Narrower rim" is the rule, and not "less wall"

They differ where the kept face rises from the opened one. At 30° and `t` 0.2
flat's rim is `t / sin 30°` = 2.00 `t` wide, and the straight side's is
`t · tan 15°` = 0.27 `t`. The straight side leaves the narrower rim and more
wall: the hollow's section is 12.836417 in flat (measured) and 12.801776 with
the straight side (the kernel's closed hollow and the strip added by hand).
Flat's rim grows without limit as the two faces come level, and the straight
side's goes to nothing.

The straight side is the narrower where the two outward normals have a positive
product, whichever way the wall leans. `square::read` takes that sign today.

## The two hollows it can be cut from

- **The closed one.** Its opened face lies `t` down, and its corners are the
  feet of the straight sides. That face is carried straight out by `t`, and a
  wall that leans out keeps its moved face and is extended. No foot is found,
  no depth is chosen, and no corner has a step.
- **The flat one**, its walls cut `t` down, where the closed one does not
  stand: a hole or a void between `t` and `2t` under the opening.

Every point of the closed hollow is `t` or more from the boundary, so the
straight piece from it to the opened face stays in the body and cannot run
into the wall across from it. That is no proof for the walls that lean out
beside it, so the cavity gate is still asked.

Over a flat opened face the straight sides are planes, cylinders, elliptic
cylinders or splines swept straight, and two of them meet in a straight line.
Over a cylinder, a sphere or a cone they are planes and cones, along edges that
run along the face or turn with it.

## What of PR 10930's code it needs

- **Stays:** `read`'s sign, the two ways and `first_to_stand`, the cutting of
  the strips, the mouth that goes all the way round, `finish`, the names, the
  readings after the cut, the gate, and the advice of the other mode.
- **Goes:** `lowest_foot`, the steps at corners and `DeeperEnd`, `Thinned`,
  `Deep`, `Corner`, and most of `Round`.
- **Changes:** `square_end.rs` asks what the opened face's normals sweep along
  the hollow's edge, and no longer what the wall's own sweep along the
  operand's.

## What refuses

- **A round of radius `t` or less**, at the opening or elsewhere, and an opening
  at such a round: neither hollow stands.
- **A chamfer whose leg is under 0.586 `t`**, away from the opening. Measured at
  `t` 0.2: the closed shell refuses legs of 0.03, 0.08 and 0.11 and shells 0.12.
  At the opening it need not wait: flat opens every one of those, and from its
  hollow the chamfer's inner face is taken out and the wall behind carried up.
- **A wall or a floor that is used up within the last `t`**: trays and webs
  under about `2t` whose walls lean in.
- **An edge along which the wall turns from leaning in to leaning out**, as at a
  tube cut on a slant and opened there. The straight side is a crescent with
  two tips.
- **A wall beside two opened faces that share an edge.** The rule defines it:
  both straight sides hold, and meet in a line at the corner. The closed hollow
  alone does not give that line.

## Counts

A model: the kernel was asked whether the closed hollow and the flat one stand,
and for the polyhedra it was worked out by clipping polygons whether the mouth
keeps its sides over the last `t`.

- **The 1,884 random openings that open today** (`prisms`): 1,880 have a closed
  hollow, and the other 4 open flat. The 18 that refuse have neither. All are
  prisms, so they try the rule weakly.
- **Random convex bodies, one face opened** (`polyhedra 1 60 general`,
  `1 60 frustum`, `1 10 many`):

| kind | openings | square to itself | flat | square to the opening |
|---|---|---|---|---|
| general | 1,972 | 1,566 | 1,480 | 1,623 |
| frustum | 1,768 | 1,410 | 1,401 | 1,418 |
| 16 to 31 sides | 996 | 486 | 223 | 531 |

Against the square end of PR 10930 the rule gains 144 openings and loses 34.
Three of those are the model's fault: no wall leans in there, so flat's answer
stands. 136 open flat and not by this rule, for a wall or a floor used up.

## A trap for the rows

Along one straight edge this end and the end square to its wall leave **one
volume**. From the line between the edge and the straight side's foot, each adds
a right triangle on that line with one leg `t`, and the two are congruent. A row
that checks a volume alone cannot tell which end was built. It
has to read that the rim lies in the opened face.

## Running the scripts

`cargo run --release --bin <prisms|polyhedra|rises|small>` in this directory,
with `crates/` at PR 10930's branch, `shell/tangent-rim`: main does not build
a square end.
