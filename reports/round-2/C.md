# Round 2, designer C

**A drawing for each stretch.** After the plane turns, the next legs are read in new coordinates: the origin is where the last stretch ended, and +x is the direction it arrived along. Confidence: likely.

**The deciding fact: PATHS gives a shared point a spatial meaning, and one drawing breaks it.** §1b says two circles about one named point are concentric. Ev's ruling on PR 11422 adds that a step ending at its chain's own entry *closes* it. Across a turn, one drawing makes both false.

## 1. Reads across the turn

| | One drawing | A drawing each |
|---|---|---|
| A named point, or `Centre` | one place on paper, two in space | cannot be written: a 2-D pose is scoped to its drawing (`[variables.poses]`) |
| `Heading` | not parallel in space | cannot be written |
| `line_to` the entry | refuses as closed, though the part's ends stand apart | cannot be written |

**Today** a `Path` can write little of this: a point is two lengths (`ProgramTarget::Point([S; 2])`), and `Start` is the only reference. But named points are dispatched, and the unit for `Centre` and `Vertex` names `Node::Path` (`work/selfref/a-profile-point-reads-an-earlier-pieces-centre-or-vertex.md`, P1).

## 2. What the numbers say

With its own axes, `line_to((50, 20))` means 50 ahead and 20 to the left, in the plane the leg lies in. `.angle(0)` is straight on.

With one drawing, `.angle(0)` is the flat figure's x axis, which after a turn is no direction to point to in the part.

## 3. An edit before the turn

Take `line(100)`, a turn of the plane, then a leg to a written point. Change 100 to 120.

- **One drawing:** the point stays put on paper, so that leg changes length and direction. After `.tangent()` it can refuse as off its ray.
- **A drawing each:** everything after the turn moves rigidly, and its numbers keep their meaning.

Legs written by length and angle behave alike in both.

## 4. Checks on the flat figure

None. `path/prefix.rs` says that whether an open chain's sides cross is not asked, and `replay_open` validates no loop. So this does not decide.

## What is lost

**Putting a turn into the middle of an existing path.** With one drawing it is one step and no number changes. With a drawing each, later written points must be rewritten in the new coordinates. An edit can do that, but it changes numbers the author wrote.

I hold my answer because that loss falls once, at a visible edit. The other leaves false statements that nothing reports.

## What moved me

Nothing reversed my answer; PR 11422 strengthened it. I accept A's first amendment: an arc leaving a sharp corner out of the corner's plane cannot be written, so the text must not claim every chain of lines and arcs.

## For Ev

1. **May a path leave its plane by turning it, at a leg's end, about the direction the path arrives along, with what follows drawn afresh from there?** One drawing is the closest alternative. Its gain: a turn goes in without touching a number. Its cost: a shared point is not one place.
2. **Is the flat outline that a screw closes a kind of its own?**

Text: *a path is flat stretches end to end; each is drawn from where the last one ended, along the way it arrived, in a plane turned about that direction by a written angle.* For a path, PATHS §2's "the profile's own coordinates" then reads "its stretch's".
