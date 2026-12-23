# What a moved direction holds: round 6, designer A

**Take B's means: a direction stores its vector as made, and the read divides. *(Likely, by a small margin.)*** I would sign the same rule with the mint dividing as today's means. The two are close, and either can be changed later inside the one type, so this is not a split to put to Ev.

**What moved me.** In round 5 I left B's side for one reason: it seemed to need two types. B's round 5 gives it one, over all the directions, and point 1 below finds that holds up. Without that reason my round-4 ground stands: the code is simpler (a motion stores `M·v`, with no rule for when to correct and no exception), and the cost I measured is small.

## 1. One type: B's answer is complete

I looked for a function that has a unit vector, passes it on as one, and holds no `Direction`. There are some:
- `Frame::radial` computes `u_ref·cos u + v_ref·sin u` and returns a bare `Vec3` documented as unit.
- `slope_along(normal, tangent)` takes a bare `Vec3` documented as a unit normal.

Neither needs a second type. The first returns a `Direction` made from its sum, and the second takes one. The price is a division at the next read where the numbers were already unit, and the same for an axis read off a frame. The mint side has to give these two functions the same signatures, so they do not separate the states. *(Likely: I read these, and did not sort every `Vec3` argument.)*

## 2. What is written down: no difference

- **A saved document holds no computed direction.** It holds what the person wrote, `(3, 4, 0)` as three slots, and bodies are computed from it. The clauses are `[intent.stored]` and "Persisted floats round-trip bit-exactly", and both states meet them. *(Likely: I found no direction type in the persistence code.)*
- **A STEP file gets the unit vector in both.** The writer reads the line's direction through its one way out and writes a `VECTOR` of magnitude 1, so that the parameter is arc length. Writing the stored numbers would need a second way out, which the rule forbids.

So the one thing B said Ev could see is not there.

## 3. Which is easier to leave: neither

I withdraw my claim for the mint, and B's for as made falls with point 2. Both changes are inside the type, no file differs, and a computed body is rebuilt from its document.

## 4. `Interval`: one rule in both

The rule is "the read returns the unit vector along the stored numbers, as that scalar holds it". At `Interval` that is a box containing it. Where the mint divides, the box kept is the image of a box that held the unit vector, so it still holds it. Where the read divides, each component's range is computed. Both boxes also hold vectors that are not unit, which is what an enclosure is. The mint needs its exception to say this, and the read does not.

## What as made still has to show

- **I ran lines only.** The forty other directions were not converted. The build should run the `Interval` and `Sym` rows over them, the mate values above all, because they are built from one another and each read-then-make step widens a box (about 1.2 times with the two-corner read).
- **It needs two things with it:** the two-corner read at `Interval`, without which one verdict was lost, and the inlined square, without which a union costs 8% and not 4%.
- **If a verdict is lost there and cannot be recovered, take the mint.** The rule does not change.

**What the other offered,** for the PR: reads that cost nothing, and a direction held the way PR 9007 holds a frame.

**The section:** B's round-5 text, with B's own change to "A frame is not three directions".
