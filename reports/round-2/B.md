# Designer B, round 2

**Answer: a drawing for each stretch.** I leave "one drawing", which was my report's form. Confidence: likely.

## The fact that decides it

`Node::Path(P)` "holds the profile's payload" (`crates/editor-core/src/node.rs`), so a path is written in the whole PATHS program, §1b included: named `Point2` and `Direction2` variables, and reads of an earlier piece (`Centre`, `Vertex`, `Heading`, `Along`). §1b promises what sharing means: "two circles about one named point are concentric". In one drawing that promise is kept on paper and broken in the part, and nothing refuses. My own ground for the fold was that no written state is wrong; by it, one drawing loses.

## The four points

1. **Reads across the turn.**
   - *One drawing:* each read is well defined in the flat figure and false in space. `line_to(Vertex{entry})` after a turn does not end at the entry; two arcs about one named point are not concentric; `Heading` of an earlier piece is not parallel to it. Only reads of things on the fold's own line stay true, and `tangent` and `turn` already say those.
   - *A drawing each:* a 2-D pose belongs to one drawing (`[variables.poses]`: "in one profile's coordinates"), so a step cannot name another stretch's point or piece. §1b holds whole inside a stretch, and the false statement has no spelling. Lengths and angles are not poses and are still shared by name across stretches, which is what a route wants (one bend radius).
   - *Today:* the node's doc gives a path the profile's payload, so I take §1b as writable in a path. Read, not run.
2. **Axes and what the words say.** A later stretch begins at the last leg's end, with +x along the arriving direction and +y to the left in the new bend plane. Nothing else is intrinsic there, so this is not a choice. `.angle(0)` then says "straight on" and `line_to((a, b))` "a ahead, b to the left", both true of the part. In one drawing `.angle(0)` is the first stretch's x, a direction that exists nowhere in the part after a turn, and `line_to(p)` names a place in a development.
3. **An edit before the turn.** In one drawing a later absolute point stays put on paper, so lengthening an early leg reshapes a leg in another plane; in a plane that is meaningful because the point is a place, and after a turn it is not. With a drawing each, everything after the turn moves rigidly and every later number keeps its meaning.
4. **A check on the whole flat figure.** I found none: no test of an open chain for crossing itself in `crates/profile/src/path.rs`, `gate.rs`, `wire.rs` or `path_sweep.rs` (the simplicity checks are of loops). So this point decides nothing today.

## What is lost

- The single flat figure: the viewer cannot show the route as one development, and a bender's flat length is a sum over stretches instead of one drawing.
- A new scope inside one node: poses per stretch, lengths shared. A profile's loops share coordinates, so this is new structure, not a reuse.

## For Ev

1. Is a path in space flat stretches end to end, one value, each drawn in coordinates that begin where the last arrived and along its direction, with the plane turned there by a written angle?
2. Is a screw's flat outline a kind of its own?
