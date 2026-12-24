# B, round 1: how a document states a slanted extrusion

**Position now: I move to A on what is built and to C on the angle form's shape. I hold that the ratified text states a family.** The document records where the far end stands: the signed depth and two slides. That is the one form built now. A tilt toward a direction of the profile, and a line read off geometry, are admitted by the text and built when someone authors one. (`likely`)

    Node::Extrude { profile, distance, slide: [Length; 2] }    -- built now

## 1. Different intents, or derivable?

Three cases, and neither my report nor the others separated them cleanly.

- **An angle at a fixed heading is derivable.** A is right. `slide x = depth * tan(lean)` keeps the angle as a named, editable variable at every value, 0 included. My "the forms differ in what a depth edit means" is true of a slide typed as a number, not of one written as that formula. What a form would add is ergonomic: depth and tilt need not be named, and a skew heading needs one formula and not two.
- **A tilt toward a drawn side is not derivable.** A formula reads numbers, and a side's direction is not one, so the slides cannot follow the side.
- **A read line is not derivable**, for C's reason: a construction may not read a measurement. One more fact: `swept_tangent` (`crates/editor-core/src/coincide.rs`) proves a wall tangent to a traced face from the sweep running along that face's generators. For a slanted sweep, only a read line could state that by construction.

In the other direction, slides are not derivable from a tilt at zero, where the heading has no value. So C is right that slides answer "where" and the other two "which way", but the slides are the base: total, and able to carry a fixed "which way" by formula. C calls them "not asked for", yet C's last line grants that the tree's one real use reads more naturally as a shift.

## 2. Straight is 0, 0

Not an absence. C needs `None` because `Tilted` holds a meaningless heading when straight. With slides nothing is meaningless at zero, so `None` would be a second spelling of `0, 0`. It would also take away the two numbers that a squareness tolerance on a straight extrusion attaches to. If the other forms join, `0, 0` stays the only straight default.

## 3. What the text says, and what is built

The three principles govern different things, so they do not conflict:

- **`[recipe.forms]` governs the text.** The slant is one value with one reading, the far end's sideways offset at the depth. The text should say so, and say that a form joins when someone authors it that way. Otherwise the next lane reads "two slides" as forbidding an angle, as PR 5189's sentence was read as forbidding `toward` until Ev corrected it on PR 6346.
- **"Don't build for an imagined case" governs the build.** I withdraw "`Slid` and `Tilted` first". No document, scene or request states an angle, and the formula covers it meanwhile.
- **`[one-way]` governs the reading**, and is met by the single lowering.

There is also a fact about order. `Tilted` built today would hold a bare angle for its heading, since main has no `Direction2` kind. That repeats the defect filed as `work/selfref/a-path-sweeps-heading-is-a-bare-angle.md` (P2), and it would be rebuilt at once. The form is worth having from the day its heading can follow a side, which is also the day it stops being derivable.

**Proposed sentence:** "an extrude's signed depth, the distance between its end planes along the profile's normal, and its slant, where the far end stands sideways. The slant is one value and may have a family of forms (`[recipe.forms]`); today's is two slides along the profile's axes, both `0` when it runs straight." With a *Not yet* until the slides are built. The other two forms go in a tracker row and not in DESIGN.

A plain `[Length; 2]` field is right for now. An enum with one arm claims a choice that does not exist, and making the field an arm later loses nothing.

## 4. The heading, if the angle form exists

A direction of the profile that can follow a drawn side: a `Direction2`, never a bare angle. C and A's alternative 2 are right. My report allowed an `Angle` today to match the path sweep, and I withdraw that: matching a filed defect is no reason.

I also take C's range. With depth as height, `tilt` and `tilt + turn/2` are the same line, so the form's one refusal is "the line lies in the profile's plane", the same as a read line's. My open quarter-turn range was a second rule for the same fact.

## Did the others answer me?

- **A answered my main argument** with the formula. That and the order fact move me on the build. A did not answer the drawn side or the read line, and says so, which is why the text should leave room for them.
- **C answered me on the heading and the range**, but not on straight as a value. C's case for a direction slot shows that `Tilted` and `Along` have uses, not that either is asked for.
- **I would not add C's `direction` output port now.** Nothing reads it; two extrusions run parallel by sharing variables, and a straight wall edge already reads as an axis. It suits the same later row.
- **A found a defect that I missed**, and I confirmed it by reading: `swept_tangent` takes the sketch frame's z as the sweep's direction, so under a slant it could call a wall structurally tangent when it is not. It must land with the slides.

## For Ev

1. Does depth stay the distance between the end planes? (All three: yes.)
2. Is the slant recorded as the far end's two slides, in place of "a heading and a tilt", with other forms joining when someone authors them?

**What would change my answer:** a gesture or document that wants "toward this side" or "along that edge" now. Then that form is built beside the slides, not in place of them.

**Confidence:** straight as `0, 0`, sure; heading as a direction, sure; slides alone for now, likely; the family in the text, likely. Nothing was run.
