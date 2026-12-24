# How a document states an extrusion that does not run along its sketch's normal

## Recommendation

**An extrusion's depth stays what it is, the signed distance between its two end planes along the sketch's normal. A second value, its *slant*, says where the far end stands sideways, and is kept in whichever form its author wrote.** `sure` on the depth, `likely` on the slant.

    Node::Extrude { profile, distance, slant }

    Slant = Slid   { x: Length, y: Length }        the far end is slid by x, y in the profile's own axes
          | Tilted { heading: Angle, tilt: Angle } the sweep tips from the normal by `tilt`, toward `heading`
          | Along  { line: Axis or Direction read } the sweep runs parallel to a line of the space the profile is drawn in

All three lower to one reading: `s`, the far end's sideways offset in profile coordinates. The sweep carries the profile by `(s, d)`, where `d` is the depth.

| Form | `s` | When the depth is edited | Refuses |
|---|---|---|---|
| `Slid` | `(x, y)` | the far end keeps its sideways place, the angle changes | never |
| `Tilted` | `d·tan(tilt)·(cos heading, sin heading)` | the angle is kept | unless −¼ turn < tilt < ¼ turn |
| `Along` | `d·(l_x, l_y)/l_z`, `l` the line's direction | still parallel to the line | a line lying in the sketch's plane |

An upright extrusion is `Slid { 0, 0 }`, the exact constant `0` twice. It is the default at every door, not a fourth form or an absent field. `Slid` and `Tilted` are built first. `Along` is part of the design, and is built last or when a gesture asks (`unsure` whether that is now).

The middle column is why this is a family and not a convenience: the forms agree on today's body and differ on what an edit means, so storing one in place of another loses what was written.

## Corrections to the premise

1. **Ratified text already answers the question, in part.** DESIGN `[variables.kinds]` says a sweep reads a profile "with a heading and a tilt in its own axes (an extrude's signed depth and slant)". `docs/INTENT-STAGE3-SPEC.md` §1 adds `tilt` in `[0, turn/4)`, to be built "when a corpus document or a façade gesture writes one". The question is whether that answer is right, and I would change it. `sure`
2. **A document can probably reach the shape already, as a loft.** A loft's later sections carry a *station*, slides and spins along the first section's axes. So a loft of P to P, slid `d` along z and `s` along x, sweeps the same region. Its walls are spline surfaces and it reads the profile twice, so it does not record "one outline, carried". This holds for a free profile only: a loft refuses a later section that is drawn on a frame (`wire_loft`), so not for a sketch on a face. `likely`: read from the code, not run, and I found nothing refusing a repeated profile.
3. **Lily wall 3 does not show that authors need this.** The probe is "tilt a leaf out of its own plane", which is a placement's spin; a slanted extrusion leaves both faces parallel to the sketch. Its vector `(0, 0.3, 0.04)` is still useful evidence about form: as written it is depth 0.04, slid 0.3 along y. As an angle it is a tilt of about 82.4°, which nobody wrote. The need itself rests on ordinary parts (slanted pins, holes and ribs), not on the lily.

## Ratified text to change

**The clause.** "A heading and a tilt" entered DESIGN in commit `2f17c518d9`, PR 5189. It is agent text that both designers of that fork converged on. Ev approved the PR as a whole ("5189 looks good!", per fork-log row 149); I found no comment on the slant. Two later rulings of Ev's bear on it, and I lean on them:

- `[recipe.forms]` (PR 5199), which Ev asked for while reviewing 5189: a value people state in several natural ways may keep each form.
- PR 6346: designers had read 5189's "no slot holds a component" as forbidding `toward(dx, dy)`. Ev kept it, as "another case of a family of different representations with a shared api, like the arcs", with `Length` components.

`Slid` does not strain the no-component rule, which today covers 3-D poses. Its numbers are not a direction's components, whose common scale would mean nothing. Each is a displacement along one freedom, as a loft station's slides and a placement's slides are.

**Proposed sentence**, replacing the parenthesis: "an extrude's signed depth, which is the distance between its end planes along the profile's normal, and its slant, which is where the far end stands sideways. The slant is a family of forms (`[recipe.forms]`): today two slides in the profile's axes, a heading and a tilt, or a line of the space it is drawn in that the sweep runs parallel to." With a *Not yet* linking the tracker row.

**The stage-3 spec's `[0, turn/4)` should become signed.** A negative depth and a negative revolve angle already mean the other way. A half-open range puts the upright case on its edge, so a tilt of 0 ± 0.5° would leave the range on half its samples.

## Why depth is measured along the normal

This is the choice with most consequence. The other reading is length travelled along the slant.

- **One word, one meaning.** `distance` already means this. Slanting an existing extrusion then moves neither end plane and leaves the volume at area × depth, which is the kernel row's own acceptance test.
- **End planes stay structurally equal.** Two extrusions from one plane that read one depth variable end in one plane, whatever their slants. `[coincidence]` can prove that from the variables, because the cap is a function of frame and depth alone. With length along the slant, the cap sits at `L·cos(tilt)`, and flushness holds only by value.
- **A picked line needs no sense.** `Along` uses the line and not an arrow; the depth's sign picks the side. Which way an edge happens to run is contingent (`[intrinsic.contingent]`), and never reaches the body.
- **What it costs:** "a strut 100 mm long at 30°" is written `100 mm * cos(30 deg)`. The formula language has `cos` and `tan`.

**A negative depth** follows the same table. `Tilted` and `Along` run back down the same line, so a pocket's tool at −d is the boss's sweep continued below the sketch. `Slid` keeps the far end at `(x, y)`, now below the plane. Each is what its words say.

## Why the default form is the slides

- **The upright case is ordinary.** At `(0, 0)` nothing is singular. At tilt 0 the heading means nothing, a derivative with respect to it is zero, and a first-order tolerance study cannot see which way an out-of-square extrusion leans. Two slides with tolerances state exactly that study.
- **It adds no vocabulary.** A loft already says "this section stands so far up and so far across" in the first section's axes (`[one-way]`).
- **It cannot be wrong.** Any two lengths are a valid slant, so the only refusal left is the depth's own.

`Tilted` still earns its place. Drawings give angles, and `Slid { x: d * tan(30 deg) }` works only once the depth has a name, because an unnamed variable has one reader (VARIABLES VR2). `Along` earns its place because "parallel to that edge" is a construction. Copied into numbers it is a coincidence by value, which the kernel then has to report (`[intent.checked]`).

## Worked example

A 10 mm square, depth 20 mm, whose far end should stand 5 mm over in x.

- Today: refused through `extrude`, or written as a two-section loft with spline walls.
- Proposed: `distance = 20 mm`, `slant = Slid { 5 mm, 0 }`. Volume 2000 mm³, end planes at 0 and 20 mm.
- Depth edited to 40 mm: the far end still stands 5 mm over, and the tilt falls from 14.0° to 7.1°. Had the author written `Tilted { 0, 14 deg }`, it would now stand about 10 mm over.

## What the author sees

- **Viewer.** The **Extrude** button is unchanged and makes an upright extrusion. Properties shows `depth`, then a `slant` row reading `upright` whose menu offers *slid*, *tilted* and, where the profile is drawn on a face, *along a line…*. The last is a pick, on the pattern PR 10292 sets for a revolve's axis: usable lines are offered, and an unusable one says why on hover. While the extrude is selected, the picture draws the segment from the profile's origin to its place at the far end, beside the normal. The pane may show tilt and slanted length as read-outs, never stored.
- **Changing form** is an edit: the pane fills the new form with numbers that keep the body, and they are then the author's.
- **Python.** `Node.extrude(profile, distance, slant=Slant.slid(x, y))`, also `Slant.tilted(heading, tilt)` and `Slant.along(read)`. Omitted means upright. Each number is a named slot, so `DocEdit.set_param` drives it.
- **Refusals** depend on values, so evaluation makes them, not the edit door (`[recipe.doors]`). `Along` on a profile drawn on no frame is refused at the door, since such a profile shares no space with any line.

## Alternatives, and why each lost

1. **Heading and tilt alone** (the ratified text). Coherent, two numbers for two freedoms. It cannot keep a displacement as written, and is singular at the commonest value.
2. **Slides alone.** The smallest answer, and my fallback if Ev wants one form. It loses the angle whenever the depth changes.
3. **One 3-D vector**, as the kernel's `Extrusion::Vector` takes. Depth becomes a component, so the end plane has no variable of its own; the vector can lie in the plane; and its axes need a space that a free profile does not have.
4. **A 3-D direction plus a length along it.** Same loss of the end plane. As a ray it holds three numbers for two freedoms, and it needs the 3-D ray form that `[variables.poses]` says does not exist yet.
5. **No slant: write it as a loft.** One mechanism fewer. But a loft's surface is defined as the skin through its sections, so a slanted slab has no plane walls and a slanted pin no cylinder, and one outline is read twice.
6. **A path sweep whose path starts at an angle.** A path's start tangent is the profile's normal by definition. Changing that breaks "a line leg is an extrude, an arc leg a revolve".
7. **Reuse the loft's list of moves as the slant.** It admits spins, and an end that is spun or tipped is not an extrusion.

**Reversible?** Adding or dropping a form is local, since every reader sees only the lowered offset. The meaning of depth is not: changing it later changes saved bodies silently. If Ev answers one thing, it should be that.

## What the orchestrator needs

**Questions for Ev:** (1) Does depth stay the distance along the normal when an extrusion slants? (2) Is the slant a family (slides, heading and tilt, a line), replacing "a heading and a tilt"? `Along`'s timing and the viewer's rows are ours to decide and log.

**What follows without a question**
- **The kernel should be handed depth and offset in sketch coordinates**, not a world vector from which `extrude` recovers the depth by a dot product and the slant by a band verdict. Otherwise the written depth and the cap's plane part company in the symbolic and interval runs. One input, `{ depth, side, offset }`, would replace both arms of `Extrusion`. `likely`
- **A slant within the band is not refused**, which agrees with what PR 10337 proposes for the wall; that PR is still unanswered. The document side does not depend on its answer.
- **`Tilted`'s heading should be typed as a path sweep's `heading` is**: an `Angle` today, a `Direction2` (angle, ray, or read off a drawn side) once that kind exists. Main's `VarKind` has none. Move both together.
- **Use the word "slant", not "lean".** DESIGN and PR 10337 say slant, and PR 10206 gives `lean` another meaning (a face against a pull).
- **The draft verb is separate.** Its pull is a direction that walls are judged against; nothing is swept along it.

**Not checked or left open**
- Nothing was built or run. The loft claim is the one worth a quick probe.
- The margin and lever for "tilt is short of a quarter turn" and "the line crosses the plane" are left to the build. `unsure`
- PR 10337 cites `work/lathe/a-document-cannot-extrude-along-a-tilted-direction.md`; I got a 404 for it on that PR's branch. Check that the row exists before linking it.

**Error in the brief:** "cannot author a leaning extrusion at all" is too strong (premise 2, for a free profile), and the brief does not mention the ratified slant clause (premise 1). I filed no defects.
