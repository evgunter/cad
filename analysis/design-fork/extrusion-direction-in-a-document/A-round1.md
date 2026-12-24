# Round 1, designer A

**I move on the ratified text and hold on what is built first.** The text should say that a slant is a family of forms with one reading. The first form built is the far end's two slides, where `0, 0` is upright. The angle and the read line are named in the text and built when someone authors one. (likely)

## What moved me, and what did not

- **Moved, by B's two facts.**
  - Ev kept `toward(dx, dy)` as "another case of a family of different representations with a shared api, like the arcs" (PR 6346; I checked the comment). A 2-D ray can be written as a formula over an angle, and it was still kept as a form. So "the angle is a formula over slides" does not show that the angle is no form of its own.
  - An unnamed variable has one reader (VR2). So `d * tan(lean)` makes the author name the depth first, and a slant toward 30° takes two formulas that must be kept in step by hand. My first report called the formula plain sugar. That was too strong.
- **Moved, by C:** the angle form needs no range. Tilt and tilt plus a half turn are one line, so the one refusal is "this line lies in the sketch's plane", shared with the read line. This beats B's ±¼ turn, which adds a second rule. C is also right that a read line has no sense: the depth's sign picks the side.
- **Not answered:** neither B nor C disputes that slides have no illegal value and nothing singular at upright. B makes them the default for that reason. C agrees that they have no singular value, and that lily wall 3 reads more naturally as a shift.
- **Conceded to B:** the lily is evidence about form and not about need. A leaf tilted out of its plane is a placement's spin.

## 1. Are they different intents?

Yes. All three give the same body today and differ under an edit of the depth or of the thing read.

- **Slides**: the far end's place is kept. Written over an angle they need `atan2`, which has no answer at zero.
- **Angle**: the slope is kept. A formula over slides keeps the author's number and its meaning, but not the form they wrote, at the costs above.
- **Read line**: following the geometry is kept. It is not derivable at all, since a formula reads no pose and a construction reads no measurement.

C's objection, that slides do not say "which way", takes the kernel's question for the author's. The author has to fix two freedoms, and "it ends over there" fixes both.

## 2. Is upright `0, 0` or an absence?

**`0, 0`** (sure).

- An absent slant makes upright a second kind of extrude, though it is one value of the general one. An edit from upright to slanted would then change the node's shape and not a number.
- It cannot be toleranced. "Square to within 0.1 mm at the far end" is `0 ± 0.1` on each slide, and an absence has no slot to hold that.
- The constant `0` is already how the document says that nobody named a freedom (`[placement.placement]`). It mints no variable and draws no offer, so nothing is spent.
- C's reason for absence is that a straight extrude should hold no unobservable number. That is true of its angle form, whose heading means nothing at tilt 0, and not of slides. It is an argument against the angle as the default.

## 3. What is ratified, and what is built now?

The clauses do not conflict once each is asked its own question.

- **`[recipe.forms]` governs the text**, because it says when several forms are right: each is how someone authors the value. All three pass.
- **`[one-way]` is met** by the single reading: the far end's sideways offset, beside the depth. It does not limit the number of forms.
- **"Don't build for an imagined case" governs the build.** One form has to exist for a slant to exist at all, and it should be the one with no illegal value, whose vocabulary the loft already has. The others wait for a person, a document or a gesture that writes one. Adding one later changes no saved meaning.

Proposed text, principle first:

> An extrude reads a signed depth, the distance between its end planes along the profile's normal, and a slant, which is where its far end stands sideways. A slant is kept in the form its author wrote (`[recipe.forms]`), and every form is read as that offset. *Today's form* is two slides along the profile's axes, both `0` for an upright extrude. A tilt toward a direction of the profile, and a line of its frame's space that the sweep runs parallel to, are forms too, each built when someone writes one.

It needs a *Not yet* with a tracker row until the slides are built. While there is one form the field is the two slides, and it becomes an enum when the second lands.

C's `direction` output should wait as well: nothing reads it yet. Where the profile has a corner, that corner's swept edge already gives an `Axis` along the slant.

## 4. The angle form's heading

**A direction of the profile, a `Direction2`** (likely). A typed angle is one of that kind's forms, so nothing is lost, and a slant toward a drawn side follows that side. A bare angle would repeat the defect already filed on the path sweep (`work/selfref/a-path-sweeps-heading-is-a-bare-angle.md`). B would type it as an angle today and move both later. Since `Direction2` is not on main, I take that as a reason to build the angle form after the kind exists, and not to build it twice.

## Position now

- `Node::Extrude { profile, distance, slant }`, with the slant first built as two slides, `0, 0` by default.
- The text ratifies the family; the angle form (after `Direction2`) and the read line are built on demand.
- I agree with B that the kernel should be handed the depth and the offset in sketch coordinates, not a vector it must take apart again.
- **For Ev**, two questions: is the depth the distance between the end planes, and is the slant a family in place of "a heading and a tilt"? Say in the body that slides are built first.
- **Confidence**: `0, 0` for upright, sure; the family in the text, likely; slides first, likely; the angle form waiting, unsure. If Ev expects people to type angles from drawings, build it as soon as `Direction2` lands.
