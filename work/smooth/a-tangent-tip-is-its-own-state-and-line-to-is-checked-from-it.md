---
id: a-tangent-tip-is-its-own-state-and-line-to-is-checked-from-it
kind: unit
title: line_to is checked from every Directed tip, against the bound direction (continue_to's kernel), at every door
status: closed
opened: 2026-11-22
priority: P1
cost: M
parent: tangent-arc-to-needs-an-explicit-tangent-where-line-takes-the-directed-point
pr: 10810
branch: smooth/line-to-checked
closed: 2026-12-25
---

**Re-cut 2026-12-24 to `docs/PATHS-DESIGN.md` as PR 8631 leaves it** (Ev,
merged 2026-12-09), which changes what PR 7251 had this unit build. The
row's id keeps its old name. There is **no authored-against-inherited
flavour**: a straight leg is checked against whatever direction is bound,
so nothing tells the two apart. The ruled text:

- §2 Legs: `line_to(q)` is self-aiming, and from a `Directed` tip "checks
  that `q` lies on the bound ray, by its distance from it, and refuses
  `ContinuationTargetOffRay`. The vertex is the written `q`, never its
  projection";
- §2 The state: a step that draws, and whose data say again what is known,
  is *checked* against it;
- §3: `line_to(q)` is "Point or Directed → leg end", and a target that may
  be `Start` or the token closes;
- §4 "What the remedies say".

The precedent is `ellipse_to`, which has both rows already
(`verb EllipseTo` in `crates/profile/src/path/program.rs`).

## What is true when it is done

- **One new row on `verb LineTo`**, at `HasPos<F>, HasAng`, with arms for
  `DirectedPlain` and `DirectedIncoming`. It takes a `Point`, `Start` or
  `StartArriving` target.
- **One kernel, `continue_to`'s** (`continue_to_point_kernel`,
  `continue_to_start_kernel`, `Incoming::lands_on_ray` in `path.rs`),
  reading the bound direction and the run it rides where it reads the
  incoming one today (`line_kernel` shows how a leg takes its run from the
  bound direction).
  - A target off the ray refuses `ContinuationTargetOffRay`, and one
    behind the departure refuses `NonpositiveLeg`.
  - The vertex is the written target bit for bit.
  - `Start` refuses `SeamTurnWithinTolerance` where the seam is
    undeclared and turns by nothing. `Start.arrives_tangent()` closes it.
  - A corner bound by `.angle`, `.toward` or `.turn` still has its
    junction classified, over the leg that is drawn, exactly as
    `line(len)` from the same tip has.
- **`verb ContinueTo` stays and calls the same kernel.** A differential
  test asserts `continue_to(t)` ≡ `.tangent().line_to(t)` bit for bit, on
  vertices, carriers, constructed joints and refusal kinds.
  `continue-to-and-the-bare-leg-end-rows-retire` deletes it.
- **Rows that a bug could break**: `.angle(θ).line_to(p)` on the ray and
  off it, from the entry and at a corner; `.cusp().line_to(p)`, which
  refuses `CuspDoublesBackOverLeg` after a straight leg and builds after
  an arc; `line_to` from a tip that a fillet's bound arrival left; and
  `start(p).angle(θ).line_to(Start)`, which has drawn nothing and must
  refuse typed.
- **The doors.**
  - *editor-core*: `ProgramStep::LineTo` with a point or closing target
    resolves and replays after any director. With a trace target
    (`OnTrace`, `AtX`, `AtY`) it keeps lowering to `Line(len)` along the
    bound heading, and `trace.rs` does so after `Tangent` too.
  - *pncad's `Chain`* (`crates/pncad/src/trace.rs`) and Python's gain
    `tangent()`.
  - *Python*: `PathDirected.line_to(...)`, bound in `surface_census.rs`,
    `py/path.rs` and `pncad.pyi`. No new class.
  - *The viewer* follows the transition table. The drive below is what it
    must let build.
- **The page's *Not yet* row** for a self-aiming leg from a `Directed` tip
  no longer names the straight leg.

## Check first

**That the respelling the last unit makes is bit-identical**, by local
differentials over random chains, after a line and after an arc:
`line(len)` against `.tangent().line(len)`, bare `fillet(r)` against
`.tangent().fillet(r)`, and `fillet_arc` likewise. Compare vertices,
carriers, constructed joints and lowered segments. If a pair differs, say
so in the report and carry on with this unit, which does not rest on it:
the last unit does.

## Left for other units

- `arc_to`'s self-aiming modes from a `Directed` tip:
  `arc-tos-self-aiming-modes-are-checked-from-a-directed-tip`.
- `arc_onto` from one, the five tip shapes, and the arm each joint is read
  over: REPEAT's
  `the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to`.
- Every deletion: `continue-to-and-the-bare-leg-end-rows-retire`.

## Ground crossed

PYDOOR and BIND (`crates/pncad/src/trace.rs`, `crates/pncad-py/*`), TRACE
(`crates/editor-core/src/trace.rs`), CHROME and DOORS (the viewer). No
schema change.

## Review

Tier **single (FULL)**: a new checked row at four doors, whose refusals and
differentials have to be run.

## Met again in an exploratory drive (2026-12-23)

A person in the viewer reaches this by following a refusal (`drive.rs`, main at `0561d22df`). A `line
to` that leaves an arc along its tangent is refused with "declare it:
.tangent()"; with `continue smoothly` put before it the same `line to` is
refused with "the LineTo verb is not a legal continuation of tip state
DirectedIncoming, at loop 0 step 5. Recourse: continue with Line, ArcTo,
TangentArcTo, …". The script is in `path-recourses-spell-the-builders-methods`.

## Closed

PR 10810. `line_to` from any bound direction is one checked row, and a
target off the ray refuses. A leg aimed at written data lies along its
direction by today's values alone, so its wall reads `Unproven` in the
document's coincidence proofs, and one drawn along the heading is
structural (`departs_along_its_heading`).
