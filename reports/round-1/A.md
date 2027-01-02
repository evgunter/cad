# Designer A, round 1

**Position now: a fold step inside `Path`, with the flat outline a kind of its own. That is C's design, with two amendments.** I withdraw the separate space-path value. Confidence: likely.

## What moved me

1. **The coordinate rule survives a fold.** I rejected the fold because "every later written point would be in a plane that an earlier step turned". That was wrong for the fold as B and C define it. The steps draw one flat figure in one 2-D chart, and the folds then act on the finished figure. No written number is read in a turned frame, and no step's function changes.
2. **A mitred route is written whole.** C places the fold at a leg's end, before the step that says how the next leg leaves. So `line(100).fold(90°).turn(90°).line(50)` puts a sharp corner exactly where the plane changes. My form must cut that 100 mm side in two, because a `Path` cannot open with a corner. Then no value in the document is the side's length, which fails `[intent.stored]`. My cure, a joint written on each stretch, would copy the joint words of PATHS into a second place.
3. **My own best argument does not tell between us.** It was that a route is one value, which a pipe and its channel share. That defeats only a list on the sweep. A folded `Path` is one value too.
4. **The flat-only reader has a cure by type**, at no more kinds than mine: {`Outline`, `Path`} against {`Path`, space path}. Mine also leaves `Path` meaning both a curve to travel along and a boundary of material.

## The coordinator's questions

**Does a flat-only reader need a run-time check?** With one kind, yes. The readers I found of a `Path` value:

| Reader | Needs it flat? |
|---|---|
| `ScrewStance::Around` (`OperandSlot::Outline`) | **Yes.** It is the only one whose meaning fails. The slot takes `VarKind::Path`, so evaluation would have to refuse. The kernel's `ScrewSection::Around` takes a `PlanarChain` and is flat by type already |
| `path_legs` (`wire.rs`) | No. The constant `heading` becomes one that each fold turns |
| The viewer's test of whether a section reaches inside a corner (`sketch.rs`) | No, but it reads the sweep's `heading` alone. It must add the folds before the corner, or it is silently wrong |
| The viewer's picture of a path and its box (`sketch.rs`, `display.rs`) | No. They show the flat figure, and must say so |

A `Path` is drawn on no frame (`path_fault`), so no 2-D pose of it lifts into space.

**Is an `Outline` kind the right cure?** Yes. B names neither it nor a refusal. An open chain in a screw has material on one side, and a chain that is travelled along has no sides. Those are two sentences, so two types (`[unrepresentable]`).

**Can each form write a sharp corner at the change of plane?** The fold can, between two straight legs. Mine only by cutting a side. **Neither is complete where an arc meets a sharp corner**: see the first amendment.

## The two amendments

1. **"One angle at a joint" is not quite enough, and the PR should not claim it.** At a sharp corner there are three planes: the one before, the corner's own (which holds both directions), and the one after. A fold about the arriving direction turns into the corner's plane. If the next leg is an arc in yet another plane, a second angle about the *leaving* direction is needed. So an arc that leaves a sharp corner out of the corner's plane cannot be written by C's rule or by B's. The natural extension is a fold about whichever direction the tip holds: the arriving one at a leg's end, and the leaving one after `.turn(δ)`. I would leave it out until asked for, and say "chains whose arcs leave a corner in its plane" in place of "every chain of lines and arcs".
2. **A shared point or a read across a fold is a fact of the drawing alone.** PATHS §1b lets a later step reuse a named `Point2`, or read an earlier piece's `Centre`, `Vertex` or `Heading`, and says what that gives: "two circles about one named point are concentric". Across a fold they are concentric on paper and not in space, and "the same heading" is not parallel. C sees this for `[sketches]` and not for the reads that exist today. Separate planar paths exclude it by scope, which is the one thing my form still does better. I would state it: *what steps share across a fold is shared in the flat drawing*. I would not refuse it, because the value read is well defined.

## Still disputed

- **With C:** the word "exactly" (first amendment), and the silence on reads (second).
- **With B:** the missing kind. Also "a fold on a path that is only lines after it does nothing" is false where a corner follows: it turns the plane of that corner.
- **For Ev:** C's two questions are the right two. If Ev refuses the second kind, I still prefer the fold, with a named refusal in the screw's slot, to my first form. Point 2 above decides that.

Not run: everything here is read. That `path_sweep` builds once `NotPlanar` goes is still untried.
