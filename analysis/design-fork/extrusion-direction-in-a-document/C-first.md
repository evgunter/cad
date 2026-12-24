# Fork 3: which way an extrusion runs — designer report

## Recommendation (likely)

**An extrude's lean is a line through the profile's plane, stated as one direction value in a family of forms; the depth stays the signed distance between the two cap planes, whatever the lean.** Concretely, as a final state:

    Node::Extrude { profile, distance, lean: Option<Lean> }
    Lean::Tilted { toward: <2-D direction of the profile>, tilt: Angle }
    Lean::Along(<read of a 3-D Direction or Axis pose>)   // framed profile only

- `None` is today's extrude, unchanged, with nothing stored for the lean.
- `Tilted`: the wall's line is the profile's normal turned by `tilt` toward the in-plane direction `toward`. `toward` is a `Direction2` of the profile, in whichever forms that kind has (an angle from x; a ray of two lengths; and, once PR 10323's `Pose2Def` lands, along a straight piece of the profile, so it can be picked and follows the piece).
- `Along`: the wall's line is a pose of the space the profile's frame is in (a body's edge, an axis, a face's normal, or one of those spun: the existing `PoseDef` vocabulary, held exactly as `PoseDef::Slide`'s `along` and the draft's `pull` are). A profile drawn on no frame has no such pose to read, so the edit and load doors refuse this form there, structurally.
- All forms lower through one reading: a line `u` in the profile's axes with `u·z` decided nonzero, and the sweep vector `w = d · u / (u·z)`, handed to `sweep::Extrusion::Vector`. The only refusals are the depth's (zero, as now) and "the lean lies in the profile's plane" (in band or definite), one typed kind for every form.
- The extrude gains a `direction` output port (the lean lifted to 3-D), as a revolve defines its `axis` (`[operations]`), so a later draft's pull, slide or pattern row can read "the way this extrusion runs" instead of restating it.

The rule behind it, for Ev: **a sweep's second input is stated the way the thing it is gets stated everywhere else.** An extrude's is a direction (a line) and a depth; a direction is "one value, written in a family of forms" (`[variables.poses]`, `[recipe.forms]`); a 3-D direction "is read off a role or spun from one"; a 2-D one is scoped to its profile. Nothing new is invented: the lean is the same value a slide's `along`, a draft's pull and a mate's direction already are.

## Premise check (report first)

1. **The question is not open from zero; it is ratified and unbuilt.** FORK-MOVE (fork log row 149, `[ev]` PR 5189, merged, Ev: "5189 looks good!") decided "a slanted extrude is `heading: Angle` and `tilt: Angle`, tilt in `[0, turn/4)`, built only when something needs it" (`docs/INTENT-STAGE3-SPEC.md` unit D and its Q1). DESIGN `[variables.kinds]` says today, in the present tense: "A sweep reads it with a heading and a tilt in its own axes (an extrude's signed depth and slant)". Provenance: the words are the two designers' agreed text, approved by Ev in passing; Ev's own words on that PR concern the default zero, not the slant. Ev's one comment on the shape of the answer was that slide + spin might be "one form of a family" (PR 5199, now `[recipe.forms]`). So the statement "a document cannot say" is a *Not yet*, and my recommendation is a revision of ratified (agent-written) text, not a first answer.
2. **What the ratified sentence leaves undecided is the real fork**: (a) what the depth means once the extrude leans; (b) whether `heading` is a bare angle or a `Direction2` (PR 10323 has just moved the revolve from "a point and a heading typed as numbers" to "a line of the profile"; the same defect, a direction with no tie to what is drawn, would be built anew here); (c) whether a lean can follow geometry at all. A node with two angle slots cannot say "along that edge": an observed value may not feed a construction (`[operations]`, observed values), so that intent would be unstatable, against `[intent.stored]`.
3. **What the issue is evidence of**: the extrude treats its direction as no input ("always its own z"). The part to design is "an extrude has a direction", not "where do two more numbers go".

## Ratified text I would change

- `[variables.kinds]`, Profile: "a heading and a tilt in its own axes (an extrude's signed depth and slant)" → an extrude reads a signed depth between its cap planes and, where it leans, a direction: a tilt toward a direction of the profile, or a 3-D direction of the frame's space. Mark it *Not yet* with the tracker row (`work/lathe/an-extrusion-along-a-tilted-direction-refuses` or a document-side row); today it has no marker, which CLAUDE.md asks for.
- INTENT-STAGE3-SPEC unit D: drop "tilt in `[0, turn/4)`" and "at tilt `0` the heading is reported unobservable" as rules; see below.
- Nothing in `[variables.poses]` changes; it is what the answer follows from.

## Why, as properties of the final state

**Depth is the distance between the cap planes (not the length of travel).**
- `Node::Extrude`'s own promise, "its material lies between the profile's plane and `d` along `z`", stays true for every lean. Depth and lean are then independent statements: editing the lean never moves a cap, editing the depth never changes the angle.
- The far cap's plane is the profile's plane slid by `d`, a function of `d` alone (`[intent.stored]`: "a swept cap's plane is the sketch plane moved by the sweep"). So a leaning rib of depth `t` on a plate of thickness `t` has its cap coplanar with the plate's top *structurally* (zero as a polynomial, `[coincidence.structural]`). Under travel-length the author writes `t / cos(tilt)` and the coincidence holds only at the current values.
- The lean is an unoriented line: `w = d·u/(u·z)` is the same for `u` and `−u`. The side has one home, the depth's sign, as today; a read edge's arbitrary sense cannot flip a boss into a pocket, and no "sense" needs holding (contrast `[placement.mates]`, where a sense must be stored).
- Worked example: a 20 × 10 rectangle, depth 5, tilt 30° toward +x. Height semantics: caps at z = 0 and z = 5, far cap shifted 5·tan 30° = 2.89 in x, volume 20·10·5 = 1000 exactly, independent of tilt. Travel-length semantics: far cap at z = 4.33, shift 2.5, volume 866; raise the tilt and the part gets shorter. Depth −5 with the same lean: material between z = −5 and z = 0, on the same line (the pocket's tool continues the boss's walls straight through the plane).

**The tilt needs no range.** With `w = d(z + tan(tilt)·toward)`, every tilt whose cosine is decided nonzero names a line; `tilt + turn/2` is the same line, and a negative tilt is the lean the other way. There is no sign decision at tilt 0 (the spec's `[0, turn/4)` would put a band decision exactly at the most common value). A tilt that evaluates to 0 builds the straight extrude; its `toward` then bears on nothing and is reported, not refused (FORK-MOVE's admit-and-report for an ineffective number). A straight extrude stores `None`, so the common case holds no unobservable number at all.

**Why a checked 3-D direction is right here though wrong for a revolve.** `Node::Revolve`'s doc argues that a 3-D axis would make "lies in the plane" a coincidence checked in the band, so the axis is written where it cannot leave the plane. That argument is about a *closed* condition. An extrude's condition is *open* (not in the plane): generic directions satisfy it, and the refusal is a degenerate one of the same standing as a zero depth. So reading a 3-D direction costs no coincidence, and the revolve's argument, read for its principle, supports rather than forbids it.

**Why two forms and not one.** Each exists because the other cannot say it: `Along` is impossible for a free profile (its construction's space holds no pose before the body exists; PATHS-DESIGN §1b: a free profile's 2-D poses "lift nowhere"), and `Tilted` cannot follow a body's edge. On a framed profile a numeric lean could be written either way (`Tilted`, or `Along` of the frame's normal spun); that is one value in two forms through one reading, which `[recipe.forms]` admits, and each keeps what was written.

## What the author states and sees

- GUI (sketch of intent, the viewer lane's to design): Extrude makes a straight one as now. Its properties gain a `lean` row reading "straight", "15 deg toward step 2 of Profile 1" or "along edge … of Body 1", with a pick on the model of PR 10292's axis pick: the lines on offer are the profile's straight pieces and axes (→ `Tilted`, tilt typed) and, for a profile on a face, the body's straight edges, axes and planar normals (→ `Along`, nothing typed). A direction in the profile's plane says so on hover before the press. The lean is drawn as the revolve's axis line is.

## Alternatives, each as a final state, and why it lost

1. **Leave ratified text as is: two `Angle` slots (`heading`, `tilt`), tilt in `[0, turn/4)`.** Coherent and smallest. Lost: cannot follow geometry (premise 2c); heading is a number tied to nothing drawn, the defect 10323 removes from revolve; a band decision at tilt 0; depth's meaning unstated.
2. **Depth as length of travel along the lean** (`w = d·u`). The reading "extrude 10 along this edge". Lost: caps move with the lean, structural coplanarity is lost, and the side depends on the sense of a read direction. An author who means travel length sketches on a plane normal to the direction, where the two coincide. Least sure of this one: it is how I recall some CAD tools measure a directed extrude (unchecked).
3. **Three lengths in the profile's axes** (far cap slid by `(a, b)` in-plane and `d` up). Not what FORK-MOVE forbade (a displacement has three freedoms and three meaningful lengths, nothing normalised), has no singular value, and suits dragging the far cap. It states *where the cap lands*, so the angle changes with depth; it answers a different intent than "which way". Not lost so much as not asked for: a third form that may join the family when someone authors it. I would not build it now.
4. **Only `Along`** (always a 3-D pose). One form, most like the draft's pull. Lost: a free profile, the default part, could not lean at all.
5. **A tilt on the path sweep's start frame**, the extrude staying normal. Lost: under a tilt an arc leg is no longer a revolve of the section, so the slot would be valid only for all-line paths, a refusal that earns nothing.
6. **A second node** (`ObliqueExtrude`), or a shear verb on bodies. Lost to `[one-way]` (two types with the same fields) and to "a body moves only by a rigid motion".

Reversibility: `Tilted` alone can land first and `Along` join later without touching a stored document; the depth's meaning is the choice that is costly to reverse, since every leaning document's shape depends on it. That is the question worth Ev's word.

## Suggested questions for Ev

1. Under a lean, is the depth the distance between the cap planes (recommended) or the length of travel?
2. Is the lean a direction value in a family of forms (a tilt toward a direction of the profile; a 3-D direction read off the frame's space), replacing "heading and tilt" as two bare angles in `[variables.kinds]`? The port, the absent tilt range and which form is built first follow and are the orchestrator's.

## Confidence

- Recommendation overall: likely. Depth as cap distance: likely. Lean as a direction slot with forms: likely. `Along` being a real need now rather than an imagined one: likely (it is the draft's pull and the sketch-on-a-face case; no corpus document asks for it yet). Output port: likely. No tilt range: sure (it is arithmetic).
- Provenance of the ratified slant text (agent-written, approved in passing): sure, from the fork log row, PR 5189's body and comments, and `git log -S`.

## For the orchestrator

- Not checked: PR 10323's `Pose2Def` beyond its PR body (it is not on main); the viewer's extrude tool beyond `pane/create.rs`'s names; `pncad-py`'s extrude door; other CAD tools' depth conventions (from memory only).
- Kernel seam: `Extrusion::Vector` is documented "in world meters" while the document's reading is in the profile's axes; the lowering in `eval/wire.rs` (`wire_extrude`) composes with the profile's frame. With height semantics the negative-depth lift it does today (sweep `|d|`, lift by `d` along z) becomes a lift along `w`.
- Off the question: DESIGN `[variables.kinds]` states the slant in the present tense with no *Not yet* marker or tracker link; and `work/lathe/an-extrusion-along-a-tilted-direction-refuses.md` covers the kernel only, so the document door has no row. Both belong to LATHE's log.
- Lily wall 3 is a kernel-door probe (`Extrusion::Vector(0, 0.3, 0.04)` on an xy sketch); as a document it is `Tilted`, toward +y, tilt atan(0.3/0.04), depth 0.04, or equally alternative 3's `(0, 0.3)` shift, which is the one real use that reads more naturally as a shift than as an angle.

