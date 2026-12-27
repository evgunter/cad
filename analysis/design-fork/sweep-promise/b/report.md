# What a sweep along a path promises (designer B)

## Recommendation (likely)

**A sweep along a path is the solid that the section sweeps when it is carried along the path by
parallel transport. The kernel holds each wall exactly where that surface has a kind, and otherwise
as a fit certified to lie within ε of it, which stores the path, the first frame and the section as
what it approximates. How many stations a fit takes, and its degree, are the kernel's means and
never a caller's argument. So the door promises the path to within ε, at the ends and between them,
and has nothing further to tell the caller.** A surface through `n` placed copies of a section, with
no claim about a path, is a loft, and is reached and named as one.

The reason: `stations` and `v_degree` are not things a person means. Today they decide the body, as
does how the path's curve happens to be parameterised. Everything else in the kernel is "within ε of
what it describes" (`[intrinsic.absolute]`); this door describes nothing for its result to be near.

## The premise, corrected

1. **The brief asks what a station sweep "promises about its path". Today it promises nothing, on
   purpose and in writing.** `crates/sweep/src/skin.rs`'s module docs: "The produced NURBS *is* the
   definition ... There is no residual obligation to some 'true' swept locus"; `sweep_geometry`'s
   docs: "not an approximation of a swept locus — it IS the sweep". `crates/geom-brep/README.md`
   (NURBS scope, C11) carries it: "A loft or a sweep defines its surface." So the stray is not an
   unreported error of a fit. By the text there is nothing to be off from. **The thing to decide is
   that definition, not a number to report.**
2. **That definition contradicts later texts.**
   - DESIGN `[variables.kinds]`, of `Path`: "A path sweep is the exact solid the section sweeps,
     carried rigidly along the path without turning about it".
   - `[sweep.screw]` (PR 10203, Ev agreed question 1): "A sweep carries a section by a motion, and
     the motion can be stated in more than one form. One form is a path." Of the screw's wall: "a
     fit certified within ε ..., so it cannot stray from its helix and say nothing".
   - For lofts Ev replaced it on PR 10406: the wall is fixed by the sections' points, held exactly
     where it can be read and as a certified fit past that.
3. **There are two doors for one meaning** (`[one-way]`). `path_sweep` and `sweep_body` both carry a
   section along a path without turning about it. Given two arcs, one returns pieces of torus and
   the other a spline 18 mm away. The Klein bottle was an author taking the wrong one of two doors
   that say the same thing. That is the part of the code the issue is evidence of.
4. **Nobody can write a station sweep in a document.** `Node::Sweep` takes a `Path` (planar lines
   and arcs, built by `path_sweep`) or a screw. `sweep_body` is not bound in Python
   (`test_binding_census.py`, gap G2: "sweep along a NURBS spine, which no document path carries").
   Its callers are an example, the STEP elbow fixture (an arc), two tour scenes (the spring, which
   `[sweep.screw]` supersedes, and a duct along a twisted cubic) and tests wanting a spline wall.
5. **The table holds, and shows more than the row says.** I recomputed the centre line independently
   (`chk.py` beside this report): all six rows agree. The kernel's surface is still unmeasured.
   - *Spelling moves the body.* The same two arcs sampled by arc length, and not by the rational
     curve's parameter, give 20.9 mm and 1.15° at 13 stations degree 2, and at degree 3 a lean of
     1.26° where the row has 6.3°. The body depends on "how a value was spelled"
     (`[intrinsic.contingent]`). `[sweep.frame]`'s last bullet admits it ("the skin's fit pays for
     that a little").
   - *More stations is not a remedy on this path.* At degree 3 the stray falls only as the square of
     the spacing (1.80 mm at 33, 0.45 mm at 65), because the path's curvature jumps where the arcs
     join and one smooth wall runs across the jump. At that rate 1e-9 m needs about a million
     stations. A wall has to be cut where the path's legs join.

## The design

**Meaning.** With `c` the path, `F(s)` the frame carried from the author's first frame by parallel
transport, and `P(u)` the section, the wall is `S(u, s) = c(s) + F(s)·P(u)`. It depends on the path
as a directed set of points, on the first frame and on the section, and on nothing else.

**How it is held**, by the same rule as a loft's wall and a screw's:
- *A line leg* is a translation: extrude's walls. *An arc leg* is a rotation about the arc's axis,
  since parallel transport along a circle is that rotation: revolve's walls. Both are exact, and
  neither needs the chain to be planar; `path_sweep`'s planar limit is today's means.
- *Any other leg* (a spline) has no kind, since its frame solves a differential equation. Its walls
  are `Approx` surfaces whose description is the leg, the frame at its start and the section's
  segment, with a certificate under ε on the slot, as an offset's and a screw's are (`[surfaces]`,
  OFFSET-DESIGN O2). The kernel chooses the pieces. An error `δ` in the roll is charged as `r·δ` at
  the section's reach `r`, since there is no angular tolerance (`[tolerance]`).
- *Walls are cut at the path's joints* where the surface is not smooth by construction, as
  `path_sweep` does. *A leg is written as what it is*: an arc is an arc leg, never found inside a
  NURBS by a search (`[sweep.screw]`: "What is known ... is used, and not searched for").

**The ends.** The caps are the first and last frames, exact. The described wall leaves each cap
square to it, so it continues a cylinder on the same axis tangentially all round the rim. A fitted
wall is within ε of that in position. Its direction is not separately promised, because ε is a
pointwise length (`[intrinsic.epsilon]`). Matching the end tangent in the fit is a means that the
implementer should take, since the joint to the next wall is stated as G1.

**One door.** The path form of a sweep is one function over a chain of legs. `sweep_body(path:
NurbsCurve3, stations, v_degree)` goes. What it computes stays reachable as what it is:
`sweep_places` gives `n` frames on a curve, and a loft through copies of a section at those frames
is a loft, whose wall Ev's rule on PR 10406 defines and which says nothing of a path. The fixtures
that need a spline wall are that.

**What the caller is told.** A body, or a typed refusal: a leg kind that is not built, a fold, or a
cap on work reached while certifying (`[tolerance.recourse]`). No stray is returned.

**Worked example**: the Klein loop, an annulus along a 270° and a 90° arc of radius 1.2 m.
- *Today, by `sweep_body` at 13 stations, degree 2:* spline walls 18 mm off the arcs near the
  reversal, leaving the neck 1.24° off its axis. At 17 stations it is a different body.
- *Under this:* two arc legs, so two slabs of torus walls, tangent to the neck all round: the body
  `path_sweep` gives now. A spline leg put between the arcs has walls fitted within ε, joined G1.

## The alternatives, as final states

- **A. Keep the fit and return how far it strays.** Coherent only if a body may be off what it
  describes by an amount that it carries. `[tolerance]` rules that out: "there is one, and no entity
  carries its own". A caller can do nothing with 18 mm but ask for more stations. And a *certified*
  stray needs the description and the bound of the recommendation, without making the body right.
- **B. Refine until within a bound, but store a plain NURBS.** The body is right at this ε and then
  forgets what it stood for: a run at a tighter ε cannot derive it again, and no reader can use what
  is known of the motion. `[surfaces]` has `Approx` for this, and `[sweep.screw]` calls an operation
  that drops what is known a defect.
- **C. Keep "the fit is the definition", and fix the ends** (clamp the end tangents to the path's).
  The lean goes and the stray stays, and the body still depends on `n`, the degree and the
  parameterisation. It is coherent as a loft through stations, where the recommendation keeps it,
  and not under the name sweep, beside DESIGN's "the exact solid".
- **D. No sweep along a spline at all.** Only legs with an exact wall sweep, and the station
  construction is a loft. Coherent today, since no document path holds a spline leg. It is the
  recommendation with its `Approx` leg left as *Not yet*: its first stage, and easy to reverse.

## Ratified text I would change

- **`crates/geom-brep/README.md`, C11**: "A loft or a sweep defines its surface." For a sweep the
  surface is defined by the motion and the section, and a NURBS holds it exactly only where one can.
  *Provenance:* the sentence is an agent's rewording (`a94b23380e8`, 2026-12-23, "principles first,
  a third of the length") of CURVED-DESIGN C11, "Lofts and sweeps are *definitional* surfaces: the
  produced NURBS is the definition". I found no words of Ev's for it, and did not trace it past that
  commit. Ev's answers on PRs 10406 and 10203 point the other way and are the later redesign, so
  C11 gives way.
- **`crates/sweep/README.md` `[sweep.frame]`**: "station sweep (`sweep_body`)" becomes the path form
  of the sweep; the last bullet (a section sits at its path parameter) goes; "more stations cure a
  smooth fold" has no caller who sets them. And "the roll is chosen at `f64` ... and is a choice":
  under this the roll is part of what the wall is within ε of, so it is bounded and not chosen. I
  do not see why it may be a choice, and would have that principle stated rather than guess it.
- **Same page, the opening**: it lists "station sweep" as a sweep, and says "Nothing is sampled or
  approximated", which is already untrue of the screw's wall.
- **DESIGN `[variables.kinds]`, `Path`**: no change; it already says "the exact solid".

## Confidence
- The meaning (the locus; stations are not authored): **sure**. One door for the path form, and the
  station construction named a loft: **likely**.
- An arc or line leg out of the plane is exact by the existing walls: **sure** of the geometry,
  **likely** that `path_sweep`'s construction extends without a new idea.
- A spline leg's wall can be certified within ε, the roll included: **likely**, unproved. The screw's
  certificate rests on every span being the first one turned, which a spline leg lacks.
- Its cost in Booleans: **unsure**. On PR 10406 a general fit was up to three times slower.

## For the orchestrator
- **This needs Ev**: it changes C11 and `[sweep.frame]`. One question serves: *is a sweep along a
  path the solid its section sweeps, held exactly or as a fit certified within ε, so that a station
  count is never an argument and a surface through placed copies is called a loft?* On no, I would
  build C, and say on the page that a station sweep is a loft.
- **Assumed, not checked**: that the tests calling `sweep_body` need only a spline wall (I read the
  calling lines, not the tests); that Ev never ratified C11 in Ev's own words.
- **Errors in the brief**: none of fact; its framing is corrected in "The premise", 1.
- **Off the question, not filed** (I may change no tracked file): `demos/tour/src/skinned.rs` and
  the STEP elbow fixture (`crates/step-export/tests/m7_swept_elbow.rs`) sweep along an arc by the
  fit, as the Klein bottle did; the tour's spring fits stations through an interpolant of a helix.
