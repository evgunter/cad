# Designer A, round 2

**Position: a drawing for each stretch.** After the plane turns, written points are read in fresh coordinates: the origin is where the last stretch ended, +x is the direction in which it arrived, and +y is the left of the newly turned plane. Confidence: likely.

**The fact that decides it.** A written point says where something is, and §1b builds on that: sharing one makes two arcs concentric, and reading a `Heading` makes two legs parallel. In one drawing neither holds in the part across a turn. The document states a coincidence that the part does not have, and nothing refuses it.

**What moved me.** In round 1 I proposed to live with this by a sentence in the text, because my separate stretches could not open with a sharp corner. C's stretch starts at a leg end, which removes that cost.

## The four facts

1. **§1b reads.**
   - *One drawing*: reads across a turn are right on paper and false in space.
   - *Own drawings*: every promise holds within a stretch, and a read across a turn is out of scope. That is not free, as C suggests. `[variables.poses]` scopes a 2-D pose to its profile, and this scope is smaller than a node. It is one structural rule, checked at the edit and never on values.
   - *Today a `Path` can write none of these reads.* A point is two scalars (`ProgramTarget::Point([S; 2])`), and the rows for the reads are unbuilt (`work/selfref/`). Only scalars can be shared, which neither answer prevents.
2. **Axes.** In its own drawing, `line_to((50, 20))` says 50 ahead and 20 to the left, in the plane where the legs really lie. `.angle(0)` says straight on, so PATHS refuses it and offers `.tangent()`. In one drawing, `.angle(0)` is parallel to nothing in the part.
3. **An edit before the turn**, say the first bend from 90° to 80°.
   - *Own drawings*: everything after the turn moves rigidly, and every number keeps its meaning.
   - *One drawing*: relative steps move rigidly too. Written points stay put on paper, so the next leg changes shape, or refuses `ContinuationTargetOffRay`. In a planar path that is right, because the point is a place. After a turn it is not.
4. **Checks on the flat figure.** I found none: `replay_open` returns the chain with no test for crossing itself. B's worry does not arise, and this favours neither side.

## What would be lost

- **One flat picture of the whole path.** The editor shows a stretch at a time, or the path in space.
- **Adding or removing a turn mid-path** re-expresses the written points after it. Relative steps are untouched.
- **PATHS §2 needs a word**: for a path, "the profile's own coordinates" become its stretch's. A chain also gains a second way to begin, at a leg end.

None of these lets the document say something false.

## For Ev

1. **Is a path in space written as flat stretches in one `Path`, each in its own coordinates, beginning where the last ended and turned by a written angle about the direction in which it arrived?** Show beside it one flat drawing that the turns fold. That is simpler to picture, and it loses because a point shared across a turn is not one point in the part.
2. **Is the flat outline that a screw reads a kind of its own?**

The PR should also say that an arc leaving a sharp corner out of that corner's plane is not written by this, and that `path_sweep` without its plane check is untried.
