# What a sketch offers for an ellipse

## Recommendation

**Two things, and only the first is a question for Ev.**

1. **Add one whole-loop shape, `ellipse(c, along, a, b)`** (*likely*). It is the
   ellipse about `c` whose semi-axis along the direction `along` is `a`, and across
   it `b`. It is to `ellipse_to` what `circle(c, r)` is to `arc_to`: one step, the
   whole loop, nothing before or after it.
2. **Build the ratified rule that already draws the smooth joints** (*sure* that it
   covers them). PATHS-DESIGN §2 says a leg whose own data fix its departure may be
   written after a bound direction, and is then checked against it. So
   `.tangent().ellipse_to(Stretched { .. })` is already legal in the design. It is
   not built for any arc, and `ellipse_to`'s spec was written from the older text.

The reason: the row lists three failures, but they have two causes. A whole ellipse has
no first point and no joint that anyone would name, so no leg can say it. The other
failures are one missing check, which nobody needs a new form for. No ellipse leg that
takes its direction from the tip is needed.

`ellipse_to`'s five data do not change. **Where it may be written does**: also after a
bound direction. That is the one change to make to the unit now being built, or to
follow it with directly.

## Premise check

**Corrected: a smooth joint into an ellipse arc is not a gap in the design** (*sure*).
- The row and the unit's "Check first" rest on PR 7251's text, where a self-aiming leg
  departs a point only. PR 8631 (merged 2026-12-09) replaced it. §2 Legs now reads:
  "From a `Directed` tip the departure they derive is checked against it", and gives
  the arc's check (start tangent, levered by the arc's arm, `DepartureOffDirection`).
- The page's *Not yet* table lists the rule, but its row
  (`a-tangent-tip-is-its-own-state-and-line-to-is-checked-from-it`) covers `line_to`
  only. The arcs' half is one bullet of
  `the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to` (40 points,
  parked behind three units). `DepartureOffDirection` appears nowhere in `crates/`.
- Provenance: the PR body asked sign-off for this by name, and the `evgunter` account
  merged it. I found no words of Ev's about the arcs in particular. Both designers on
  PR 7251 had dropped the same rows because "no case needs them". The ellipse is that
  case, since an arc of a circle has `End` as another way in and an ellipse has none.

**The table is right about today's code** (*sure*). I ran its shapes with circle
`Center` arcs standing in, as the lane did, at `f64` and `Interval`. Then I ran them
again with a throwaway checked row (about 25 lines, `design/probe.patch`):

| Outline | From a point only | With the checked row |
|---|---|---|
| whole, one leg back to `Start` | refused (zero chord) | refused, rightly |
| whole, as two arcs | refused | builds, 2 smooth joints |
| wall, then head | refused | builds |
| head, then wall; half and its chord | builds | builds |
| solid vessel, two heads, drawn from the axis | refused | builds |
| the same, started at a wall-head joint | builds | builds |
| slot with two round ends, started anywhere | refused | builds |
| hollow vessel's half section, 4 smooth joints | refused | builds |
| "smooth", but the centre is off the wall's square | cannot be written | refused, as it should be |

Everything that builds also validates. The stand-ins test joints and not ellipse pairs,
which are not read yet. I did not run the lily bud. Its belly is a `Center` arc
between legs at corners (`lily.rs`), so it needs neither part of this.

## 1. The whole ellipse

**The setting.** `start(p).ellipse_to(.. p: Start)` refuses: the leg's two ends are one
point. With the checked row a whole ellipse could be written as two halves, but that
asks its author for four points that must agree, and leaves two vertices nobody meant.
An elliptic hole would then have two walls and two edges at each rim. The stored form
already holds the ellipse as one full turn at one vertex (PR 10355).

**What it makes true.**
- `c`, `along`, `a` and `b` are free of each other, so there is nothing to check but
  that `a` and `b` are positive.
- **It is one piece at every value.** Where `a` and `b` agree to within ε, the piece is
  stored as a circle's full turn if Ev says yes on PR 10422. The number of pieces and
  their names do not move, so a slider can pass through round. On a no, it refuses and
  names `circle(c, r)`.
- **The one vertex is at `c + a·along`**, as a circle's is at +x. So the two ways to
  write one curve, `(along, a, b)` and `(along turned a quarter, b, a)`, are not two
  spellings of one loop: they start at different points. No rule is needed for which
  axis is the longer.

**Why semi-axes, when `ellipse_to` takes a factor.** PR 7289 rejected semi-axes for the
*leg* because the tip already fixes the size, so they would say it twice. A whole
ellipse has no tip. Then what a person knows is its two sizes ("40 by 20"), and
`[recipe.forms]` keeps the numbers written. The stored segment holds both semi-axes, so
they are stored verbatim and lift back exactly. Through a factor, `a·(b/a)` missed `b`
in about 10 % of random one-decimal pairs. The two forms do differ in vocabulary, and
that is the cost. `(c, r, along, factor)` is the runner-up: coherent, and it reads like
the leg.

**Alternatives that lost.**
- *Let a leg from the entry to `Start` be a full turn.* It is unambiguous, since
  "back to the start" is known without comparing numbers. It lost because it would have
  to hold for `arc_to(Center)` too, which gives a circle two spellings, and because the
  size is then said by a point on the curve.
- *Only the checked row, and draw two halves.* See the setting above.
- *Give `circle` an optional stretch.* It makes one shape mean two, and every reader of
  a circle would have to ask whether it is round.
- *Stretch a whole outline, or a run of legs* ("draw it round, then stretch it"). A
  stretch keeps smooth joints smooth and takes lines and arcs to lines and ellipse
  arcs, so this is the most general form. It lost because a slot's straight sides would
  stretch as well, a fillet inside it would no longer have its written radius, and its
  points would not be in the profile's own coordinates, which §2 requires. It would
  also say everything that `ellipse_to` says.
- *An `ellipse_split`, as `circle_split`.* Not now. An ellipse whose vertices matter,
  say for a loft to a rectangle, is a chain of `ellipse_to` legs once the checked row
  exists. It can be added later at no cost.

## 2. The smooth joint: check it, or take the direction?

**The answer is the ratified check.** The case that people draw is an arc that leaves
from the end of a principal axis: a vessel's head, a slot's end.
- There the tangent is square to that axis *whatever the factor is*. So the direction
  gives no information about the ellipse, and all it can do is be checked.
- A form that worked out the factor from the direction would have no answer in just
  this case.

**The one coherent form that takes the direction** gives `along`, `factor` and the
endpoint, and derives the centre: the arc `End` mode seen through the stretch.
- *For it:* the joint is constructed and nobody writes a centre. It also survives a
  parameter box. With a wall length known to ±1e-8 m or worse, `End` built and the leg
  about a centre was undecided at `Interval`. But what was undecided is `Center`'s test
  that both ends are equally far, which fails the same after a corner. It is a property
  of `Center`, and not of the smooth joint.
- *Against it:* nothing in the table needs it. And a wrong endpoint moves the centre
  silently, so a head's centre leaves the vessel's axis and the revolve no longer mints
  a spheroid, where the check refuses and says which number is off.
- So leave it out (*likely*). `[recipe.forms]` admits it later as a second mode of
  `ellipse_to`, if someone authors that way, and nothing here has to change for it.

**Consequence if it is not built with the verb:** the refusal of a bare smooth joint
tells the author to declare `.tangent()`, and the next step then refuses `ellipse_to`.
That dead end is already recorded for `line_to` (the 2026-12-23 drive, on SMOOTH's row).

## What remains undrawable, on purpose

- a corner between an ellipse and anything, rounded (PR 7289: no closed form);
- an egg, and any curve that is no ellipse (the spline leg);
- an ellipse arc whose centre the author does not know (the mode left out above).

## Text to change

- **PATHS-DESIGN §2a**, a new item beside `circle`: "`ellipse(c, along, a, b)`. A whole
  loop: the ellipse about `c`, its semi-axis `a` along the direction `along` and `b`
  across it. It is one full turn at one vertex, at `c + a·along`." Add it to §3's row
  of whole loops. This is what Ev signs.
- **PATHS-DESIGN §2 Legs and §3**: `ellipse_to` joins the self-aiming legs, from a Point
  or a `Directed` tip. PR 7289 and PR 8631 already decide this. §4 item 1 lists the arm
  of a line and of an arc, and needs the ellipse arc's from PR 10355.
- **`crates/profile/README.md` V4**: `Ellipse` joins the complete forms.
- No DESIGN clause changes.

## For the orchestrator

- **Suggested cut.** (a) The checked row for every self-aiming arc (`Bulge`, `Via`,
  `Center`, `ellipse_to`), taken out of the 40-point unit. In my probe one mode needed
  only a check before the existing kernel, so I expect it to stand alone (*likely*). I
  did not run the existing suite against it, nor try the row beside today's open-fillet
  states. (b) `ellipse`, after Ev's yes: `Step`, `LoopProgram`, the lift, Python and
  the viewer, by `circle`'s pattern.
- **Correct the row**: its second and third bullets are an unbuilt ratified rule. Only
  the first is design. The unit's "heading-taking ellipse mode … not ruled" line, and
  PR 7451's question 3, can point here.
- **Loft wording** (part of b): `LoopForm` in `crates/sweep/src/skin.rs` treats any
  one-vertex loop as a circle, and would tell an ellipse's author to write "a split
  circle". It needs an ellipse arm that says to draw it as arcs.
- **Off the question: PATHS-DESIGN is ahead of the code on `circle`, and its *Not yet*
  table does not say so.** §2a says a circle is one full turn at one vertex. The code
  draws two halves (`CIRCLE_PIECES = 2`). The build is known
  (`lower-profiles-to-carrier-and-interval-not-vertex-and-bulge`, parked); the marker is
  missing. Until it lands, an ellipse has one vertex where a circle has two, so a loft
  from one to the other needs the ellipse drawn as two arcs. I have filed nothing.
- I read no other designer's branch.

**Confidence.** Overall *likely*. *Sure*: PR 8631 covers the smooth joints, the table,
and that a whole ellipse wants a whole-loop shape. *Likely*: semi-axes over a factor,
and leaving out the direction-taking mode.
