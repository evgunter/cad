# What a sketch offers for an ellipse (designer C)

## Recommendation

**Add one thing, the whole loop `ellipse(c, along, a, b)` beside `circle(c, r)`, and
build nothing else new** (likely). The smooth joint into an ellipse arc needs no new
leg, because the ratified vocabulary already has it: `.tangent().ellipse_to(Stretched
{ … })` is a declared joint whose departure is *checked*, by the rule PATHS-DESIGN §2
gives every leg whose data fix its own departure. That rule is ruled and not built,
and `ellipse_to`'s unit was specified before it was ruled. So:

1. **`ellipse(c, along, a, b)`** is a whole loop with no tip and no step after it: the
   ellipse about `c` with semi-axis `a` along the direction `along` and `b` across it.
   It is one full turn at one vertex, at `c + a·along`, and nobody wrote its seam.
2. **`ellipse_to` keeps its data exactly as approved on PR 7289.** What changes is
   where it may be written: it is admitted at a tip with a bound bearing too, and
   there its derived departure is checked against the bearing (`DepartureOffDirection`,
   `JunctionCusp`), as PATHS-DESIGN says of `Center`. **This does change the verb's
   unit**: the unit says a smooth joint into the leg refuses, and it gains a row.
3. **No ellipse leg that takes its departure from the tip** (an analogue of `End`), and
   no `ellipse_split`. Neither is needed by any outline I could name, and each can be
   added later without touching what is here.

## The premise, checked

The row's list of what cannot be drawn is true of the code today and false of the
ratified page, apart from its first item.

- **True: no whole ellipse in one step** (sure). A leg that closes on the entry it
  left spans a zero chord and refuses (`order::a_closing_arc_leaves_its_entry`). The
  same holds for a circle, which is why `circle(c, r)` exists. The stored format
  already holds a full-turn ellipse as one segment at one vertex (PR 10355).
- **Not a gap in the vocabulary: the smooth joint into an ellipse arc** (likely).
  - PATHS-DESIGN §2, "Legs": a self-aiming leg (one whose data fix its departure)
    "from a `Directed` tip the departure they derive is checked against it … An arc
    checks its start tangent … and refuses `DepartureOffDirection`". The general rule
    is in "The state": "A step that draws, and whose data say again what is known, is
    *checked* against it."
  - Provenance: `[ev]` PR 8631 (session of 2026-12-08, merged). Its body says
    "`Bulge`, `Via` and `Center` arcs, `arc_onto`, and a fillet's fused incoming arc
    are checked rows at a bound bearing". The principle is Ev's from that session.
    The list of arcs is agent text in a body that Ev signed off. Ev's remark on PR
    7251, "i am a little surprised that only line_to has/needs a checked version",
    points the same way.
  - The code is behind: `arc_to`'s `Center` has rows at point tips only, and
    `DepartureOffDirection` exists in no source file. The page's own *Not yet* table
    says so, and the build is parked in
    `work/repeat/the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to.md`.
  - `ellipse_to`'s unit is dated 2026-11-22 and cites the page as PR 7251 left it.
    Its "Check first" (no smooth joint into an ellipse can be authored) was right
    then. PR 7451's question 3 is from the same week.
- **So the row's other two items go when that rule is built for this leg.** With the
  checked row, each of these is drawable, and in one way:
  - wall then head: `….line_to((r, h)).tangent().ellipse_to(Stretched { c: (0, h),
    along: y, factor: 0.5, winding, p: (0, h + r/2) })`. The derived departure is
    exactly the wall's bearing (`design/probe.py`, item 2);
  - a slot with elliptic ends, and a hollow vessel's half section with a head at each
    end: every joint into an ellipse arc is `.tangent()` before the leg, and the
    seam is `p: Start.arrives_tangent()`.
- **What the issue is evidence of.** Two things, neither of them a missing kind of leg.
  One: a whole closed curve has no tip, so a leg cannot say it, and the ellipse lacks
  the form the circle has. Two: a unit was specified against a page that has since
  moved, and nothing made that visible.

## Why the whole loop, and why these four data

**The rule.** A closed carrier that nobody starts or ends is written as a whole loop,
stating each of its degrees of freedom once (PATHS-DESIGN §2a item 1). This is
`[one-way]`: the only other spelling of a whole ellipse is two half arcs, which writes
`c`, `along` and `factor` twice, keeps them in step by hand, and authors two vertices
and a seam that the person did not mean. That chain stays legal, as two `Center` arcs
are for a circle, for a loop whose vertices matter.

**An ellipse has five degrees of freedom, and `(c, along, a, b)` is exactly five**: a
point, a direction and two lengths. Nothing is redundant, so nothing is checked and
there is no refusal beyond a size that is not positive and a zero direction.

- It is the leg's relation to the loop that the circle already has. `Center { c,
  winding, p }` writes no radius, because the tip fixes it. `circle(c, r)` has no tip
  and writes it. `Stretched` writes the shape (`along`, `factor`) and takes the size
  from the tip. `ellipse` has no tip and writes both sizes.
- The semi-axes are stored as written (§2a: "A written value is stored as written"),
  so a drawn ellipse and a table one agree bit for bit. `Ellipse2` holds two
  semi-axes.
- `a` and `b` are not ordered. Requiring `a ≥ b` would make a slider that crosses
  `a = b` change the loop's structure or refuse.
- `along`'s sense only places the vertex, as the circle's `+x` does.
- Where `a` and `b` are within tolerance, it follows whatever Ev answers on PR 10422.
  On a yes it stores a circle, and `ellipse(c, along, r, r)` and `circle(c, r)` are
  two spellings under one reading, which `[one-way]` allows. On a no it refuses and
  names `circle`. The design does not depend on the answer.

**Consequences.** One row in `transition_table!` (entry → closed) beside `Circle`, so
`Step::Ellipse`, `Verb::Ellipse`, the replay arm and the tag come from it;
`LoopProgram::Ellipse` in `editor-core/src/program.rs`; `ellipse(...)` in `pncad.pyi`;
a form in the viewer's `sketch.rs`. It lowers to the one full-turn segment that PR
10355 validates. An elliptic prism or hole can then be drawn; whether it extrudes is
SPLINEWALL's and LATHE's, unchanged.

## Why the checked joint is enough

**The rule** is PATHS-DESIGN §4 item 2: no tangency without a declaration, and "what
declares it also constructs or checks it". `.tangent()` declares; `ellipse_to`'s own
data fix its departure; so the step checks. The joint is then a declared tangent
joint, and validation reads it again on the lowered loop (`TangencyContradicted`).

**Is a constructed joint needed as well?** I asked what breaks without one. A leg that
took the bearing would be `Stretched` without `c`: pull the tip, the bearing and `p`
back through the stretch, draw the one circular arc that `End { p }` draws there, and
push it forward. It is well defined, and the centre is derived. It would serve someone
who knows an ellipse's axis direction and ratio and its two ends but not its centre.
Every outline in the row (vessel heads, slots, half ellipses, a quarter ellipse between
two perpendicular sides) is drawn from a known centre on known axes, and there the
check passes exactly, since the centre and the wall's end share a coordinate. So I
would not build it. `ellipse_to` already takes a spec, so a second mode is an addition.

## The alternatives, and why each lost

- **Leave it: the leg at point tips only.** Coherent only if the page's checked rows
  were withdrawn for arcs as well. Otherwise `ellipse_to` would be the one self-aiming
  leg that a bound bearing does not admit, with no reason to give.
- **A bearing-taking ellipse mode in place of the checked row.** It constructs where
  the check only verifies, which §1 prefers ("an intended tangency is exact, because a
  verb constructs it"). It lost because it cannot replace `Stretched` from a point tip
  (the bud's own leg), so there would be two modes, and the common joints are then
  spelled two ways: with the centre and checked, or without it and constructed.
- **A stretch as a wrapper over every arc spec**, `Stretched { along, factor, arc }`.
  It is the general form, and `Center` inside it is today's verb. It lost on
  `[unrepresentable]`'s test of one sentence per admitted type: `Sweep`, `ArcLen` and
  `Bulge` would mean an angle or a length in the unstretched picture, which is no
  quantity of the ellipse that a person sees. Only the point-based modes survive,
  and of those only `Center` is needed.
- **The whole loop as a stretched circle**, `ellipse(c, r, along, factor)`. It keeps
  one shape datum, `factor`, across the leg and the loop. It lost because the
  semi-axis `r·factor` is then derived, and does not reproduce a written one bit for
  bit (937 of 10000 draws in the probe), and because drawings give an ellipse by its
  two axes. This is the closest call (unsure), and it is cheap to reverse.
- **The whole loop through a written point**, or `start(p).ellipse_to(… p: Start)`
  made legal. Both put a vertex where a point was written. The second makes one verb
  mean an open leg or a whole loop by whether two values coincide, which is the
  comparison of coordinates that `Start` exists to avoid.
- **The leg by its centre, an axis direction and its two ends, with no factor.**
  Nothing in it is redundant, which is attractive. It is singular whenever the two
  ends are mirror images in an axis, and a half ellipse is that case.

## Ratified text this changes

- `docs/PATHS-DESIGN.md`: §2a item 1 and §3's table gain `ellipse`. §2 "Legs" gains
  `ellipse_to` among the self-aiming legs (the unit already owes this). No existing
  rule changes, so I think only the whole loop needs Ev.
- `work/ovoid/ellipse-to-…md`: "Check first" and the lattice it cites are restated
  against today's page. A tracker file, and yours.

## Confidence

- The whole loop is wanted, as a loop form and not a leg: **sure**.
- Its data are `(c, along, a, b)` and not `(c, r, along, factor)`: **likely**, close.
- The page already admits the checked joint, and `ellipse_to` falls under it:
  **likely**. I read the rule and its PR; I did not find Ev's own words naming arcs.
- No bearing-taking mode now: **likely**. It rests on my list of outlines, and one
  counter-example with an unknown centre would move it.

## For the orchestrator

- **Sequencing, not design:** the checked row can be built with `ellipse_to` now, on
  the tip states the code has, or wait for REPEAT's walk unit. Until one of them,
  the page's *Not yet* table owes a row for it, and vessels drawn wall-first refuse.
- **The row's title** names two things. Only the first is a design question.
- **Off the question, not filed:** `circle_kernel` (`crates/profile/src/path.rs`)
  lowers a circle to two semicircles, where PATHS-DESIGN §2a says "one full turn at
  one vertex". The *Not yet* table does not list it. It belongs to PROFILE, and
  `ellipse` should follow the page.
- **Not checked:** I ran no kernel code. That `.tangent()` then `Center` refuses today
  is from the transition table's rows and the row's own report. `design/probe.py` is
  plain arithmetic: the stretch's reading does not depend on where it is centred, and
  the head's and the half ellipses' derived departures equal the bearings they meet.
- I read PRs 7289, 7251, 7260, 7451, 8631, 10337, 10355 and 10422 with their comments,
  and no other designer's branch.
