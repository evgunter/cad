# How a document says which way an extrusion runs

## Recommendation

**An extrude carries its profile along one straight translation, and the document records that translation as three lengths along the profile's own axes: the signed depth along z, as today, and a slide along x and a slide along y.** The slides are the constant `0` unless the author writes them. (likely)

    Node::Extrude { profile, distance: Length, slide: [Length; 2] }

The body is everything the profile passes through on its way from where it is drawn to where it stands moved by `(slide x, slide y, distance)`. The author states where the far end stands: "0.04 up and 0.3 over".

Why, in one paragraph: a translation has exactly three freedoms, and this is one length for each. Every pair of slides is meaningful, so leaning adds no refusal to the document's own rules, and the one bad value is still a depth of zero. An upright extrude is the case `0, 0` and not a second kind. A loft already states where a later section stands with the same slides along the same axes.

**This changes a ratified form**, which says heading and tilt (next section). If Ev prefers to keep an angle as a stored form, the coherent answer is alternative 2 below. The two share everything except the two extra numbers.

## Corrections to the premise

1. **The question is partly ruled already** (sure). DESIGN `[variables.kinds]`: "A sweep reads it with a heading and a tilt in its own axes (an extrude's signed depth and slant)". `docs/INTENT-STAGE3-SPEC.md` §1 spells it: `heading: Angle` about the profile's normal, `tilt: Angle` from it in `[0, turn/4)`, heading reported unobservable at tilt 0. It is unbuilt by choice: "built when a corpus document or a façade gesture writes one" (Q1). The DESIGN clause carries no *Not yet*, which it should.
   - *Provenance*: agent text. Ev approved it with the whole of PR 5189 ("5189 looks good!", fork-log row 149). That PR's subject was that no slot holds a component of a direction. The slant was one line of it, and I found no far-end slide weighed there. The principle Ev approved is kept here: each slide is a length along one freedom, not a direction's component.
2. **"Cannot author a leaning extrusion at all" is too strong** (likely; read in the code, not run). A two-section loft of a free profile with itself, stationed at slides along x, y and z, is the same solid: `StationMove::Slide` takes any axis and the edit door does not refuse a repeated profile. It is a worse description of it: the loft's walls are splines even where they are planes (`work/lathe/a-planar-pinned-loft-wall-is-emitted-as-a-spline.md`), and the profile is read twice. A later section drawn on a frame refuses. So the need is a sound one, and it is for the extrude to say what the loft says, with the exact walls.
3. **The revolve's argument does not carry over whole.** `Node::Revolve` writes its axis in the plane because an axis off the plane is illegal, so the restricted form removes a bad state. An extrusion may legally lean any way out of the plane. What carries over is the weaker half: numbers live in the profile's own coordinates, and the form should have no illegal values.
   Ev's "a reference, with no numbers fallback" (PR 8952) also rests on a fact that is absent here. A revolve's axis is a line already in the drawing, so typed numbers were a copy of it. A lean has a natural zero, and an extrude has to state a number (its depth) anyway.

## What each part means

**Depth stays the height along the profile's z**, not the length along the lean (sure). This is the part to hold whichever form wins:
- the slot keeps one meaning whether or not the extrude leans, and today's doc sentence ("its material lies between the profile's plane and `d` along `z`") stays true;
- volume is area times |depth|, and the far cap's plane is `z = depth`. That plane reads no lean variable, so two extrudes of one depth and different leans have caps that are flush by construction (`[coincidence.structural]`). A slant length would put `cos tilt` into the cap's plane.

**The sign.** The translation is one vector, so a negative depth needs no rule: `(0.3, 0, -0.04)` sweeps down and over to +x. The slides say where the far end is and do not flip with the depth. Turning a boss into the pocket that continues it backwards means negating all three; negating the depth alone gives the mirror image in the profile's plane.

**The space.** The slides are in the profile's axes, so a free profile can lean. A profile drawn on a face leans in that face's chart axes, and the body stays in the space it is in today.

**Changing the depth alone changes the angle**, because the far end is what was stated. An author who means the angle writes it: `slide x = depth * tan(lean)`, with `lean` a named variable. `Expr` has `tan`, and the formula is kept as written, so the angle can be edited, shared and toleranced. Two extrudes reading one `lean` stay parallel at any depths.

**Worked example** (lily wall 3). The scene asks the kernel for the vector `(0, 0.3, 0.04)`. Here that is `distance = 0.04, slide y = 0.3`, the numbers as written. As heading and tilt it is 90° and 82.4°, a number nobody chose, which moves the far end if it is rounded.

## What people see

- **Viewer.** The Extrude button does not change and still makes an upright extrude. Properties gains two rows beside `distance`, `slide x` and `slide y`, reading 0. While a leaning extrude is selected, the picture draws the segment from the profile to the far end, as it draws a revolve's axis. There is no new tool and no pick.
- **Python.** `Node.extrude(profile, distance, slide=(dx, dy))`, `slide` defaulting to the constant zeros; `DocEdit.set_param(node, "slide_x", ...)`.
- **Refusals.** The document adds none. What the kernel cannot build yet (an arc leg, until its wall lands) refuses at evaluation as `ExtrudeError` does today.
- An angle helper (Python, or a "lean by angle" action that writes the formula) is sugar over this, to be added when asked for.

## What the build must get right

- **The tangency proof assumes an upright sweep, and would be wrong under a lean** (sure from reading). `swept_tangent` in `crates/editor-core/src/coincide.rs` calls a wall tangent to a traced face when the frame's z lies along that face's generators (`stated::frame_z`). It must read the direction the sweep runs in instead, or answer that it does not know. Left alone, it would quiet a finding falsely. The `on_face` reader beside it uses only which cap or wall a cell is on, and looks unaffected.
- **A negative depth** is built today as `|d|` upward, then lifted by `d` along z (`wire_extrude`, `ProfileValue::lifted`). The lift must be the whole translation.
- **One course from document to kernel**: the wiring hands over the one vector, and does not choose between the kernel's `Distance` and `Vector` doors by looking at whether the slides are zero. Which wall an arc gets is the kernel's decision. If `Vector` is not yet as exact as `Distance` at zero lean for arcs, that is the kernel's to fix.
- Names do not change: the same caps, walls and struts.

## Alternatives

**1. Heading and tilt, as ratified.** `heading` would now be a `Direction2` read (a piece's heading, or the x or y axis turned), as `work/selfref/a-path-sweeps-heading-is-a-bare-angle.md` argues for the path sweep.
- *For*: "leans 15° toward that side" is how louvres, ribs and stair stringers are stated; it holds the angle as the depth changes; the lean can follow a side of the profile, which slides cannot do.
- *Against*: a tilt of a quarter turn or more must be refused; the heading says nothing at tilt 0, so it needs a report; `sin`, `cos` and `tan` enter every wall of an extrusion whose author gave lengths; "the far end lands there" is sayable only by `atan2`, which has no answer at zero lean. The angle can be written over slides at every value, and the slides cannot be written over the angles at zero.

**2. A family of both forms** (`[recipe.forms]`): one enum, far-end slides or heading and tilt, both lowering to the one translation. Coherent, and the right state if Ev holds that an angle is a form people author and a formula is not enough. I leave it out because no document, scene or request yet states a lean by angle, and because the enum can be added later without changing what the slides mean. **This is the closest call** (unsure).

**3. Read a direction off geometry** (an edge, an axis), the form some CAD systems lead with.
- *For*: the only way to say "along that body's slanted edge" and have it follow the edge. Numbers cannot, since a construction may not read a measurement.
- *Against, as the only form*: a free profile, which is what New profile makes, is in no space that has a pose to read (`[variables.poses]`: it "lifts nowhere"), so most extrudes could not lean. Where the direction lies in the sketch plane it refuses at evaluation.
- So it can only be a second form, for profiles drawn on a frame. It is a real gap that this recommendation leaves open. Add it when someone asks; the depth stays the height.

**4. A bare vector `(x, y, z)`.** The same three numbers with the depth's name lost. The named depth is what people edit and what the viewer and Python already address.

**5. No change: use the loft.** Coherent, but it leaves spline walls where planes and exact walls are available, and the profile named twice.

**6. Extrude upright, then shear or tilt the body.** Rejected: every pose is a rigid motion, so no shear exists, and tilting the body tilts its caps.

## Text to change

- DESIGN `[variables.kinds]`, the sweep sentence. Proposed: "A sweep reads it with a translation in its own axes (an extrude's signed depth along z, and its far end's slides along x and y), a line in its plane (…), or a path and a heading." With a *Not yet* linking the document unit until it is built.
- `docs/INTENT-STAGE3-SPEC.md` §1 (the `Extrude` line), its §Kernel line and Q1: the slant's form.
- The docs of `Node::Extrude`, and the Python stub.
- `[variables.poses]` needs no change: the slides are lengths along freedoms, and no 3-D direction form is added.

Principles it follows from: `[unrepresentable]` (no illegal lean), `[one-way]` (one vocabulary with the loft's stations; upright is not a separate kind), `[intent.stored]` (the numbers written are the numbers kept).

## For the orchestrator

- **Suggested questions for Ev**: (1) a lean is recorded as the far end's slides, replacing the ratified heading and tilt: yes, or keep angles as a second stored form (alternative 2)? (2) a direction read off an edge waits until someone asks: yes or no? The depth as height is a consequence worth stating, not asking.
- **Priority of the need.** The one use in the tree is lily wall 3, a probe that calls the kernel directly. The scene builds its leaves another way. The demand is thin, which favours the smallest form.
- **Reversible**: yes. Alternatives 2 and 3 each turn the slides into one arm of an enum.
- **Not checked**: nothing was run (no cargo), so the loft claim and the `swept_tangent` claim are from reading. I did not find a separate Ev remark on the slant, but my history search of DESIGN.md was cut short; the provenance above is from the fork log, PR 5189 and PR 8952. The remarks on other CAD systems are from memory.
- **Seen beside the question**: a commit on a LATHE branch (`f3ecf1e2e3`, "a profile of lines extrudes along any lean") already asks no lean question for all-line profiles, which fits this: there is no smallest lean for a document to refuse.

## Confidence

Depth is the height along z: sure. Numbers in the profile's own axes: sure. Slides over heading and tilt as the one form: likely. Leaving the angle form out for now: unsure. Leaving the read direction out for now: likely.
