# PATHS-DESIGN: the PartialPath authoring algebra (S5)

Status: **RATIFIED** (design-conversation PR #124, signed off and
merged 2026-07-29; the ratified doc was the deliverable of that
conversation). **IMPLEMENTED** as LIB unit U2 (`crates/profile/`);
`docs/LIB-U2-SPEC.md` and LIB's log (recoverable by `docs/doc-ledger/lib-leaves-the-tracker.md`) are the implementation
record. Designed across twelve review rounds with Ev
(2026-07-27/29, #104 + the #124 threads); the round-by-round trail
lives in #124 and the M5 log — this document states only the
resulting design.

Harmonization constraint (ratified context): #101's
declared-tangency discipline (flags verified-never-trusted,
`UndeclaredTangency`/`TangencyContradicted`, fillet fit gating,
same-carrier-is-identity) landed at #109/#112 and is the layer this
algebra lowers to. **End state (the #104 recorded v2 commitment,
affirmed here per Ev's round-13 note): the algebra IS the core
representation of paths** — the program is the profile's definition
and derived segments are caches/provenance, exactly as Q8
definitional surfaces work (the constructing function is the
surface). That representation switch is designed in
`crates/profile/README.md` and shipped in the LIB SWITCH units;
this document specifies the algebra itself, which is what both the
pre-switch generator surface and the stored profile-program speak.

## 1. What this is

A typed authoring algebra for profile loops in which **accidental
tangency is unrepresentable, intended tangency is exact by
construction, and no step changes what another step means**: each
step reads only the state and its own written data, and nothing a
step draws is moved by a later one (§2, §4 item 3). It is a
generator-layer surface (D8); it lowers to
explicit segments carried with the joints it constructs, verified at
build by the same junction predicates. No kernel semantics change; the
document layer's own change — the stored program — is
PROFILES-V2's.

## 2. The core

### The binding lattice

The tip's typestate is what is known so far about its position,
about its incoming bearing and about its outgoing bearing (stated in
full below). The states are grouped by whether the outgoing bearing
is bound. The position is known in every one: a chain begins with
the entry value **`start(p)`**, which yields a plain point at `p`;
once a step has drawn, the tip is a leg end, with its outgoing
bearing bound or not.

- **`Point`** — position known, outgoing bearing unbound. Two
  shapes, distinguished by type: a **plain point** (`start(p)`:
  position only, no incoming bearing) and a **leg end** (position
  plus the incoming bearing, the end tangent of the piece that
  arrived, carried as read-only data). Every step that draws ends
  at a leg end, except the step that closes the loop. A Point
  continues by binding its outgoing bearing, with a director or
  with a self-aiming leg that derives it.
- **`Directed`** — position and outgoing bearing known. It is the
  only state the bearing-taking legs and `fillet(Ahead, …)`
  consume: their data leave their departure free, so they depart
  along the bound bearing. The bearing has two modes, each its own
  type, named for what the bearing depends on (below): **absolute** (`.angle`,
  `.toward`, the entry's director; the incoming bearing does not
  matter) and **relative** (`.tangent()`, `.cusp()`, `.turn(δ)`;
  fixed from the incoming bearing). The self-aiming legs, whose
  data fix their own departure (`line_to`, `arc_onto`, `arc_to` in
  the `Bulge`/`Via`/`Center` modes), depart a Point, where they
  derive the outgoing bearing from their own data, and also a
  Directed tip of either mode, where what their data derive is
  checked against the bound bearing instead (§2 Legs).
- **Closed** — the loop, once a step targets `Start`. Nothing
  follows it.

**The state is what is known so far about the tip's position, about
its incoming bearing and about its outgoing bearing, and nothing
else.** Each of the three says how much the program has fixed so
far, not a property of the tip. The position is known at every tip,
from `start(p)` on. The two bearings are different kinds of
direction:

- **The incoming bearing** is the direction of the curve arriving at
  the tip. It is known at every leg end and absent at the start,
  which is what separates a leg end from a plain point. Only the
  arriving piece sets it. `.tangent()`, `.cusp()`, `.turn(δ)` and the
  junction check read it.
- **The outgoing bearing** is the direction the next piece leaves
  along. Its mode says what it depends on:
  - **unbound**: not known yet. This is the state at `start(p)` and
    at every leg end until a director binds it or a self-aiming leg
    derives it from its own data.
  - **absolute**: known independently of the incoming bearing, from
    `.angle` or `.toward`.
  - **relative**: known from the incoming bearing, from `.tangent()`
    (equal to it), `.cusp()` (its reverse) or `.turn(δ)` (turned from
    it by δ). It needs an incoming bearing, so all three are
    ill-typed at the start.

The **joint** at the tip is part of the outgoing bearing's value, not
its mode and not a type: **smooth** after `.tangent()`, **reversed**
after `.cusp()`, and a **corner** after `.turn(δ)`, or after
`.angle`/`.toward` at a leg end. It decides no admissibility (every
leg is admitted after any bound bearing). Only the junction check at
the leg that leaves the tip reads it (§4 item 1): a corner must turn
beyond tolerance, and a smooth or reversed joint is constructed, so
nothing is checked. A smooth joint is declared by `.tangent()`, never
inferred from a turn that happens to be zero: `.tangent()` is not
`.turn(0)`, and `turn(0)` refuses with `.tangent()` as its recourse,
so a parameter sweeping through 0 never changes the loop's structure
(every zero-turn joint is a declared tangent joint, 2026-09-02). An
absolute bearing at the start makes no joint there; the seam check
examines that joint at the close.

**The walk carries that state and nothing else.** Between two steps
the walk holds what is known so far about position and the two bearings, and no
other fact about the chain: no flag, no remembered point, no
direction waiting for its step, no piece owed to a later step, no
measure of an earlier leg. A step's admissibility, its meaning and
the pieces it draws are each a function of that state, the step's
own written data, and values the program names: `Start` (the entry,
§2 Closure), `Next` in a run (§2 Composition), and a named
definition (§1b). So every step draws all of its pieces itself, at
that step. A state that records something owed is therefore
unrepresentable rather than refused, and an order of steps that
would need one cannot be written. That is why a fillet names both
its sides in one step (`fillet(from, r, to)`, §2 Fillet), and why an
arc known by how it arrives carries that direction in its target
(`arc_onto`, §2a item 6).

**A step states what it wants; anything already known is checked
against it, never re-authored.** The rule is about steps that draw:
a director draws nothing, so it has no arm to lever a check by, and a
second director on a tip whose outgoing bearing is known is
ill-typed. A step whose data restate a bearing or a position the
state already knows does not bind it a second time: the kernel
checks that the two agree. `line_to(q)` from a tip whose outgoing
bearing is known, absolute or relative, draws to `q` and checks that
`q` lies on the bound line (§3); a self-aiming arc leg there has the
departure its data derive checked against the bound bearing (§2
Legs).

**Incoming and outgoing directions are different kinds.** The
outgoing bearing is a binding slot, set at most once at each tip:
every director requires the slot empty, so a second
`.angle`/`.toward`/`.tangent`/`.cusp`/`.turn` on a Directed tip is
ill-typed. A leg whose data restate the bearing is the checked form
(§2 Legs). The incoming bearing is never a slot: it is read-only
data on a leg end, read by `.tangent()`/`.cusp()`/`.turn(δ)` and
the junction check, and set by nothing but the piece that arrived.

**A leg end is its position and incoming bearing and nothing else
(the §2c axiom).** Which leg produced it is unrepresentable
knowledge, so no verb can branch on it, refuse on it, or silently
depend on it. The verbs are pure functions over these bare state
values in a sealed kernel module; the chain threads the values and
applies the pieces the verbs emit. The junction check levers by the
arm of the leg the checking step draws, which is that step's own;
no arm of an earlier leg is stored.

**A leg end is one API over a family of internal
representations.** The API is (position, tangent,
`lands_on_ray(target)`, the on-ray reading of a point target), and it is
the only way a verb can consult a leg end. It has no other
readings (Ev, on PR 5498): no coincidence reading, because positions
compare as stored bits; no same-angle reading, because a point has no
lever (the junction check's arm is the departing leg's own); and no
parallel reading, which nothing asks. No verb can see which
representation a point holds.

**The run line is a representation of the direction value only.** The
bearing `.tangent()` binds is held as the run's line,
opaque — a higher-precision way of writing a direction — so it cannot
drift. It is not a separate fact about the chain: it is how the
direction value is written, and nothing outside the API reads it. A
straight leg off an inherited direction (`.tangent().line(len)`,
`.tangent().line_to(p)`) hands its end point the line it was itself
checked against, so `lands_on_ray` on a run of such legs reads the line
bound where the run's direction was bound, never re-anchored at an
accepted vertex. A fillet whose arrival is `Line::along((p, dir))`
leaves a leg end at its tangent point whose incoming bearing is held
as the arrival line that `(p, dir)` wrote, so `.tangent()` there
binds that line and a checked `line_to` after it reads it. Every
other bearing
(`.angle`, `.toward`, `.turn`, `.cusp`, `line_to`'s chord from a Point,
an arc's end tangent) is held afresh.

### Binders and directors

- **`start(p)`** — the entry: one value, a plain point at `p`
  (position known, no incoming bearing, outgoing bearing unbound).
  There is no directed start: the entry's bearing is written by the
  director that follows, `start(p).angle(θ)` or
  `start(p).toward(dx, dy)`. A pose splits at the call site:
  `start(pose.point).angle(pose.dir)`, and a curve's end
  `start(c.end().point).angle(c.end().dir)` (§1b: a pose's `.point` is a `Point2` and its `.dir` a `Direction2`, and
  a director takes a `Direction2` value as well as a written angle).
- **`.angle(θ)`** — binds a Point's outgoing bearing to the angle θ
  (`Point → Directed`), an absolute bearing. At a leg end it makes
  a corner, which the junction check examines against the incoming
  bearing when the leg leaving it is drawn (§4 item 1); at the
  entry's plain point there is nothing to check here (the entry
  point's joint is checked at the seam).
- **`.toward(dx, dy)`** — `.angle` with the direction written as a
  ray, stored exactly (§2a item 5).
- **`.tangent()`** — consumes a **leg end only**: re-uses the
  incoming bearing as the departure (an inherited direction) and
  emits the declared tangent flag on lowering. It is the one way to
  carry on smoothly from a leg end: every bearing-taking leg after
  it is supplied the inherited direction, and every self-aiming leg
  after it is checked against it — the departure-side counterpart
  of `Start.arrives_tangent()`, which supplies or checks the
  arrival by the same DOF count (§2 Closure). Every verb and mode
  it precedes is equally legal after any director: none is admitted
  only after a relative bearing. Ill-typed on plain points (no
  direction to inherit), which makes it structural, not a rule,
  that a fillet sits between defined geometry.
- **`.cusp()`** — `.tangent()` reversed: consumes a **leg end
  only**, takes the reverse of the incoming bearing as the
  departure (an inherited direction) and emits the declared cusp
  on lowering (§4 item 1). Ill-typed on plain points.
- **`.turn(δ)`** — consumes a **leg end only**: the incoming
  bearing turned by δ, a relative bearing with a corner joint
  (§3). `turn(0)` refuses with `.tangent()` as its recourse (above).
- A fillet's `Line::along(pose)` takes a pose whole
  (a written `(p, dir)`, `Start` or `Next`, §2 Fillet); the entry takes its point
  and its direction in two steps, as above.

### Legs

Every leg is one of two kinds, by whether its own data fix its
departure:

- A **bearing-taking** leg leaves its departure free and takes it
  from the tip. It departs a `Directed` tip only, along the bound
  bearing, absolute or relative.
- A **self-aiming** leg fixes its own departure. From a `Point` it
  binds the unbound outgoing bearing; at a leg end that makes a
  corner, examined by the junction check (§4 item 1). From a
  `Directed` tip it re-authors nothing: what its data derive is
  CHECKED against the bound bearing. `line_to` checks that its target
  lies on the bound ray (§3). An arc leg (`arc_to` in the
  `Bulge`/`Via`/`Center` modes, `arc_onto`) checks the departure
  tangent its data derive, an angle levered by the arc's own arm
  (`radius.min(chord)`) as the declared-arrival check is (§6),
  refusing `DepartureOffDirection` past ε_input and `JunctionCusp`
  when the derived departure reverses the bearing. The joint is then
  the bound bearing's: smooth or reversed after `.tangent()`/`.cusp()`,
  a corner, examined by the junction check at this leg, after
  `.turn`, `.angle` or `.toward`.

A fillet's incoming side is of the same two kinds: `Ahead` is
bearing-taking, and an incoming arc spec is self-aiming or
bearing-taking by its mode (§2 Fillet). Every leg ends at a leg end.

- **`line(len)`** — bearing-taking.
- **`line_to(q)`** — self-aiming: from a Point it aims itself at
  `q`; from a Directed tip it is the checked straight leg (§3).
- **Arc legs** — the sharp arc leg is `arc_to(spec)`, one verb over
  the `ArcData` modes (§2c), admitted by a trait matrix keyed on the
  state:
  - the self-aiming modes, which carry their endpoint (`Bulge{p, b}`,
    `Via{q, p}`, `Center{c, winding, p}`), from a Point tip, and from
    a Directed tip as checked legs (above);
  - the bearing-taking modes, from a Directed tip only: `Sweep{r,
    side, angle}` and `ArcLen{r, side, len}`, the arc analogs of
    `line(len)`, whose endpoint is derived; and `End{p}`, the unique
    arc from the tip to `p` leaving along the bound bearing, whose
    end direction is derived.

  `.tangent().arc_to(End { p })` is the smooth arc to a point;
  `.angle(θ).arc_to(End { p })` the same arc after a corner.
  `arc_onto(target)` is `End`'s mirror, the tangent-ARRIVING form
  (§2a item 6): `End` takes its departure from the bound direction
  and derives its end direction, `arc_onto` takes its end direction
  from its target (`Point(p, dir)`, `Start(dir)` or
  `StartArrivesTangent`) and derives its departure. An arc
  tangent at both ends is not an arc leg: it is a fillet (§2
  Fillet), which takes a radius and fits the arc to both sides at
  their virtual corner.
- **NURBS legs** — specified here, not built: `ProfileLoop` has no
  NURBS segment to lower to, so they wait on the segment vocabulary
  (PROFILES-V2 VQ7). Rigid authored data (clamped, w > 0, the PR 3
  invariants); end positions and end tangents are intrinsic, so a
  NURBS leg's end is a leg end and `.tangent()` chains
  onward. There are two doors, both bearing-taking:
  - **`nurbs_in_place(len1, ctrl, weights, knots)`** on a
    `Directed` tip — inline authoring: `P0` is the tip position
    and `P1` = tip + len1·departure, both IMPLIED (never
    authored); the remaining control points are authored
    **absolute**. Only P0/P1 carry junction constraints, so
    implying them makes the value-matching violations
    unrepresentable while every other control point is free
    world-frame shape data.
  - **`nurbs(curve)`** — rigid placement of a pre-authored curve
    VALUE: translation takes the curve's start to the tip,
    rotation takes its start tangent onto the bound departure
    (2 + 1 placement DOFs = exactly what `Directed` supplies,
    whichever director bound it). No scale, no deformation — the
    algebra places authored curves, never edits them.
    `nurbs_reversed(curve)` / `nurbs_mirrored(curve)` are the
    structural variants (parameterization flip; reflection across
    the departure line — curvature signs flip).
  - Pose-preserving use of a curve value joins through its own
    poses: at the entry,
    `start(c.start().point).angle(c.start().dir)` binds the tip to
    the curve's OWN start pose (position + start tangent, read from
    the curve data by reference); the subsequent `nurbs(curve)`
    placement transform is then the IDENTITY BY CONSTRUCTION —
    the tip's bits ARE the curve's start bits, so the curve lands
    exactly at its authored absolute pose, with nothing re-typed
    and nothing to value-match. Mid-chain, a curve value is placed
    rigidly at the tip.
- **Authoring frames, uniformly**: every authored point — anchors,
  targets, control points — is ABSOLUTE (profile frame); the only
  implied points are those the junction already owns (P0/P1 above,
  fillet corners, trim points). Lengths and `turn` angles are the
  relative quantities.
- **Fillet carriers are line/arc**: a corner fillet tangent to a
  NURBS carrier has no closed form (an iterative solve — and this
  algebra is solver-free), so `nurbs_fillet` is an ABSENT VERB —
  unrepresentable, not refused (§2c).
  `.tangent().fillet(Ahead, r, to)` after a NURBS leg is the uniform
  ray extension: the surviving
  ray piece is a genuine line leg off the curve's end.
- **NURBS legs CAN close** (Ev's observation that trailing DOFs
  can be left off exactly as leading ones are): the
  FULLY-authored form cannot target `Start` (placement consumed
  at departure, the end lands where the data says), but the
  closing variants imply the trailing control points the seam
  owns, mirroring `nurbs_in_place`'s start side: the sharp-seam
  form implies `Pn := Start.pos` (interior points authored,
  seam junction checked as usual); the tangent-seam form
  additionally implies `Pn−1 := Start.pos − len_end·Start.dir`
  (with `len_end` authored, the mirror of `len1`). Both-ends
  forms compose (in-place start + Start-targeting end). Same
  principle throughout: junction-owned control points are
  implied, never authored.

### Fillet: `fillet(from, r, to)`

One verb rounds every corner: **`fillet(from, r, to)`**. `from`
names the incoming side, `to` the arrival, and `r` the radius of the
arc tangent to both. `from` alone decides what the step consumes and
`to` alone decides what it yields. The tip carries no carrier (§2),
so a fillet that rounds off an arc cannot learn that arc from the
tip; it authors it — the arc and the fillet that trims it are one
authoring act. The same holds of the arrival: the side the fillet
arrives on is the fillet's own data, given in full at the step, so
nothing about the corner is left for a later step to bind.

- **Incoming, `from`.**
  - **`Ahead`** is a data-free token: the incoming side is the ray
    along the tip's bound bearing. It is admitted where a
    bearing-taking leg is, at a Directed tip, absolute or relative.
    Under `.tangent()` that ray is the leg end's tangent ray (ray
    extension, the same whether the leg before was a line, an arc
    or a NURBS curve): the ray is a piece of its own, and the leg's
    end stays a vertex with the smooth joint `.tangent()`
    constructs there (or the reversed joint, under `.cusp()`).
    Under `.angle`/`.toward`/`.turn` it is a ray leaving a corner.
  - **An arc spec** — the fused incoming: the step draws that arc
    and fillets off it. It is admitted exactly as `arc_to(spec)` is
    (§2 Legs): the self-aiming modes from a Point, and from a
    Directed tip with their derived departure checked against the
    bound bearing (`DepartureOffDirection`, never re-authored by
    it); the bearing-taking modes `Sweep`/`ArcLen`/`End` from a
    Directed tip. One mode exists only here: `Radius{r, side}`,
    bearing-taking, from any Directed tip. `Center` from `start(p)`
    starts the loop on a carrier; it is the ordinary self-aiming
    mode at a plain point.
  - `fillet(End { p }, r, to)` is the fused form of the arc that
    leaves along the bound bearing toward `p`: `p` is the side's
    on-path anchor, and the arc runs on past it, on the carrier
    `End` derives, to the fillet that trims it. So an `End` arc,
    like every `arc_to` mode, turns from sharp to filleted by an
    edit at the same call site.
  - Under `.tangent()`, `Radius` is **arc extension**, the arc
    analog of ray extension: the centre is derived from the leg
    end's position and incoming bearing, so tangency holds by
    construction; the incoming run extends forward from the tip
    along the derived carrier as a piece of its own, and the joint
    at the tip is a constructed tangency onto that carrier, for
    every authored `r`. No emission asks whether the derived
    carrier is the incoming piece's own (§4 item 4). Where `r`
    equals the incoming radius, the loop holds two arcs on one
    circle with a declared tangent joint between them, and the
    lowering, not the path, makes them one curve. Where `r` lies
    within the band of the incoming radius, the two carriers are
    one circle only to within it, and validation escalates
    `carrier_circles_identity` at the tip pair: whether the run is
    one swept wall or two turns depends on that answer. A run the
    trim leaves within the band of no length is no run
    (`fillet_leg_fit` reads it on the same band validation reads a
    segment's length on), and one in that band escalates at the
    fit.
- **Arrival, `to`**, given in full as data — its own spec type,
  separate from `ArcData`. Every direction in it (`dir`) is one
  direction value, an angle or a `toward(dx, dy)`, never both
  (§1b's `Direction2`).
  - **`Line::along(pose)`** — the arrival is a line, and the step
    stops on it. `pose` is a pose: `(p, dir)`,
    `Start`, or, in a run, `Next`. `p` only fixes the arrival line
    (the line through `p` along `dir`); it need not lie on the
    path, and nothing checks where on the line it falls. The step
    ends at the fillet's tangent point T on that line, an ordinary
    leg end: position known, incoming bearing `dir` (the arc's end
    tangent, which is the line's direction by construction),
    outgoing bearing unbound. It binds nothing outgoing. To carry on
    along the arrival line the next step is `.tangent()`, a smooth
    joint, constructed: then `line(len)` measures from T,
    `line_to(q)` is the checked leg of §3 and reads the arrival
    line, `fillet(Ahead, …)` rounds the side's far corner, and a
    bearing-taking arc leaves T along it. `.angle`, `.toward` and
    `.turn` at T make a corner there, junction-checked as any
    corner; a self-aiming leg aims itself as from any leg end.
    `along(Start)` is the seam fillet (§2
    Closure): its arrival line is the entry's, and instead of
    stopping at T₀ it draws its own straight on to the entry point
    and closes the loop; `along(Next)` closes a rounded ring (§2
    Composition).
  - **`Line::ends_at(p, dir)`** — the arrival is the line through
    `p` along `dir`, and the side ENDS at `p` (§2a item 4). `p` is
    a point only, never `Start`. The step draws the straight from
    T to `p` and leaves a leg end at `p`, incoming `dir`,
    which continues as any leg end does.
  - **`Arc::Center { c, winding, p }`** — complete in its data.
    Interior `p`: the arrival arc's run from T to `p` is drawn at
    the step and the tip is an ORDINARY LEG END at `p` — a
    hard anchor, uniform with `ends_at`. `p: Start` is the close
    that keeps the entry vertex; `p: Start.arrives_tangent()` is
    that close declared tangent.
  - **`Arc::Radius { r, side, at: p, dir }`** — the arc arriving at
    `p` along `dir` with radius `r`, its centre DERIVED from
    `(p, dir)` and `side`, never authored. `p` is a point only. The
    run from T to `p` is drawn at the step and the tip is a
    leg end at `p`.
  - **`Arc::Via { q, end }`** — the arc through `q` that arrives at
    `end`, where `end` is `Point(p, dir)`, `Start(dir)` or
    `StartArrivesTangent`: the direction sits inside the target,
    so it is never authored twice. The carrier is the circle
    through `q` tangent to the target's direction at its point.
    `Point(p, dir)` lands a leg end at `p`; `Start(dir)` is
    the sharp seam, classified as every seam is;
    `StartArrivesTangent` is the `Start.arrives_tangent()` token as
    a target: it carries no direction because the token supplies
    `Start`'s (§2 Closure).
  - `Bulge`, `Sweep` and `ArcLen` are never arrivals (no chord
    exists at an arrival, and the endpoint-free modes have no end
    to arrive at); neither is `End`, whose sites are the sharp leg
    and the fused incoming.
- **Pieces.** A fillet draws every piece it owns at its own step.
  `along(p, dir)` draws RunIn and Arc; `ends_at`, the arc arrivals
  and the seam fillet `along(Start)` draw RunIn, Arc and RunOut,
  where RunOut is the arrival side the step draws (the straight
  from T to `p` or to the entry point, or the arrival arc's run from
  T to its end). Nothing is deferred to a later step, and no step
  moves an earlier step's piece: the side from T to an `ends_at`
  point is the fillet's RunOut, not a piece of whatever step
  follows.
- Once both carriers are fixed — at the step, from `from` and `to`
  — the arc of radius `r` tangent to both is inserted at their
  virtual corner (where the two carriers meet), and both are
  trimmed to it (the derived-corner resolution of
  `path/arc_fillet.rs`).
- **Anchor fit.** A trim that would eat a point the step itself
  authored on the path refuses
  (`CornerReason::AnchorOutsideTrimmedExtent`, an entry of the
  `NoCornerOfPair` envelope): the fused incoming arc's own anchor,
  the endpoint of an `ends_at` or an arc arrival, and the entry
  point the seam fillet's RunOut ends at. `along`'s point is not on
  the path and is not checked.

- **The corner is never authored** — it exists only as the carrier
  intersection; a corner takes `r` (the arcs tangent to two
  carriers form a one-parameter family). Authoring a point and filleting it away
  is unrepresentable: fillet takes no corner point, and a bare
  Point cannot fillet with `Ahead`.
- **Every side's carrier is fixed by authored data**: the incoming
  side by the tip's ray or the incoming spec, the arrival side by
  `to`. A side trimmed at both ends whose carrier no authored datum
  fixes — underdetermined, its offset free — cannot be written:
  between two fillets, `along`'s `(p, dir)` is what fixes it.
- DOF check: an arc has 5 degrees of freedom; `r` fixes 1, and
  tangency to each of the two fixed carriers fixes 2 more — exactly
  determined (#101's `LoopBuilder::fillet` closed form at a virtual
  corner). Tangent/non-intersecting
  carriers, a turn zero at tolerance, or an intersection behind the
  ray start, refuse typed `NoCornerForFillet`.
- **There is no two-point line arrival.** A side through `p` that
  ends at `q` is `Line::ends_at(q, toward(q − p))`, which draws the
  same line.
- **Python** spells the verb positionally, one constructor per
  arrival form, with `Ahead` spelled like `Start`:
  `fillet(Ahead, r, Line.along((p, angle(θ))))`; the constructors
  are `Line.along`, `Line.ends_at`, `Arc.center`, `Arc.radius` and
  `Arc.via`. The entry is `start(p)`, as in Rust.

### Closure: the `Start` token

`Start` is a first-class **pose** value: the entry's position and
direction (both known by the time the loop closes, §1b). It is legal
wherever a target goes, and **targeting it closes — structurally**: the endpoint IS the start point by
reference, authored once; closure never depends on re-typed
coordinates value-matching.

- Sharp seam: `line_to(Start)` / `arc_to(Bulge { p: Start, b })` /
  `arc_onto(Start(dir))` —
  an ordinary leg targeting Start; the seam's junction check runs
  at that leg with both directions known, levered by the arriving
  leg's own arm only (§4 item 1), and an UNDECLARED tangent seam
  refuses (`SeamTurnWithinTolerance`) from every closing verb.
- Declared seam (§6, PQ4, where a seam may sit): the seam's own junction is the
  one declaration that cannot ride a departing leg, because the
  arriving leg is authored last. It rides the TARGET —
  `Start.arrives_tangent()`, the ONE arrival declaration — and
  **every closing verb takes it**: `line_to` (from a Point and from
  any Directed tip), `arc_onto`, `arc_to` in every
  endpoint-full mode (`Bulge`, `Via`, `Center`, `End`), and the
  closing fillet arrivals (`Arc::Center`, `Arc::Via`). Where the
  target carries its own direction (`arc_onto`, the `Via` arrival),
  the token is the target variant `StartArrivesTangent`, written
  in place of `Start(dir)`. Every zero-turn joint is
  a declared tangent joint (Ev, in-chat, 2026-09-02), so there is
  nothing else to declare and no sibling token. What the kernel
  does with it is decided by the arriving leg's degrees of
  freedom. Where the leg's authored data already fix its end
  direction (`line_to`, the `Bulge`/`Via`/`Center`/`End` legs, the
  `Center` arrival), the kernel
  CHECKS the arriving direction against `Start`'s own direction and
  NOTHING else — never whether the two carriers are the same.
  Where the leg's carrier leaves it free and its target carries it
  (`arc_onto`, and the `Via` arrival, whose carrier is then the
  circle through `q` tangent to `Start`'s direction), the token
  SUPPLIES it in place of an authored `dir`: the joint is tangent
  by construction and
  nothing is checked — what `.tangent()` is on the departure side,
  where the same DOF count decides: a bearing-taking leg is
  supplied the inherited direction, and a self-aiming leg is
  checked against it. Either way the token classifies the JOINT;
  checking or supplying is the leg's DOF count, not a second
  meaning.
- Tangent seam: **declared**, per the bullet above. An arc that
  leaves along `.tangent()` and targets plain `Start` refuses
  `SeamTurnWithinTolerance` — its DEPARTURE tangency is declared and its
  ARRIVAL is not, which is the half no departing leg can carry.
  The stadium is exactly that shape, and it closes as
  `.tangent().arc_to(End { p: Start.arrives_tangent() })`.
  A straight closing leg says the same thing the same way:
  `line_to(Start.arrives_tangent())` — what the token classifies is
  the JOINT, not the shape of the leg reaching it. An arc that
  leaves a CORNER and must arrive tangent at the entry is the
  stadium cap's mirror, `arc_onto(StartArrivesTangent)` (§2a
  item 6): `.tangent().arc_to(End { p: Start.arrives_tangent() })`
  constructs the departure and checks the arrival,
  `arc_onto(StartArrivesTangent)` supplies the arrival and
  checks the departure. On the stadium itself, from the leg end
  with no bearing yet, the second would derive a departure tangent
  to the incoming straight and refuse `JunctionTurnWithinTolerance`,
  whose recourse names `.tangent()`; after `.tangent()`,
  `arc_onto(StartArrivesTangent)` is the checked row and closes the
  stadium when its derived departure agrees with the relative
  bearing.
- Straight-run seam: a straight leg CONTINUING its run onto the
  entry is `.tangent().line_to(Start)` (§4). `.tangent()`
  DECLARES the continuation, and the joint it mints is a declared
  TANGENT joint like any other zero-turn joint; nothing is
  inferred, and the kernel then CHECKS that the target lies on the
  inherited ray to within ε_input — authored-data consistency, the
  arc verbs' class, refusing `ContinuationTargetOffRay` past the
  band. The direction is not aimed at the target: it is already
  known, so the target is checked against it and never re-authors
  it (§2, "a step states what it wants"). The same `line_to` after
  an absolute bearing is checked the same way, and its joint is the
  corner that bearing makes.
  Where the seam's own joint is zero-turn too, the arrival token
  says so on the same verb:

  ```text
  start((0, 0)).angle(north)
      .line(2.0)
      .arc_to(Bulge { p: (0, -2), b: 1.0 })
      .line_to((0, -1))
      .tangent().line_to(Start.arrives_tangent())
  ```

  — the D-shape, closing on its own straight side, pinned by
  `the_d_shape_closes_with_the_declared_straight_arrival` in
  `profile`'s `bool12_probes`. Its constructed joints are `[0, 3]`:
  the seam's joint and the one `.tangent()` declares.
- Seam fillet: `fillet(from, r, Line::along(Start))` — the arrival
  line is the entry's line, read off `Start`'s position and
  direction, so both carriers are fixed at the step. The step draws
  RunIn, its arc, and a RunOut: its own straight from the arc's
  tangent point T₀ along the entry's line to the entry point, and
  the loop closes there. It moves no earlier piece: the first
  side's piece stays as the entry step drew it, so the first side
  may be straight or an arc (the closing straight arrives along the
  entry direction, which an arc first side departs along). The
  entry point stays a vertex, and its joint is zero-turn by
  construction — a constructed tangent joint, as `.tangent()`
  constructs one — so it takes no token. The entry point is checked
  against the trim (`AnchorOutsideTrimmedExtent`, §2 Fillet). A
  straight first side therefore meets the seam fillet's RunOut at a
  collinear vertex; whether the lowering merges two straights on one
  line into one edge is not decided here. Elsewhere it is the token
  that constructs a tangent seam joint, wherever the arriving leg
  leaves its end direction to its target (`arc_onto`, the `Via`
  arrival).

There is deliberately no `close()` alias — Start-targeting through
ordinary verbs is the one mechanism.

**Entry rule**: the entry authors the FIRST SIDE (`start(p)`, then a
director or a self-aiming leg); the SEAM is authored once, at the
back, by the verb that targets `Start`. A `fillet(Ahead, …)` at the
entry point before its bearing is written, or a `.tangent()` there,
would be the
seam's content authored from the front — a second spelling of the
same value, and the front cannot elaborate it (neither adjacent
carrier bound there); both are ill-typed, uniformly, because they
need what the entry lacks (`.tangent()` an incoming bearing,
`fillet(Ahead, …)` a bound outgoing one). A fused incoming arc that starts at the
entry point (`Center`, or any self-aiming mode from `start(p)`) is
not the seam's content: it is the first side, authored at the front.
In a fully-filleted loop no side is privileged in what
it binds: the loop is a cycle of units, each a corner and the side
it binds, and the seam fillet binds its side as the interior ones do.
It differs in where it stops: the interior units end at their
tangent points, the seam unit at the entry point, a vertex.

**Composition**: there is no path-concatenation operator. A counted
motif is a run over an index (DESIGN `[repetition]`): `each k { steps }`
inside the one chain, each copy starting where the last ended, and in
the loop list `each k { loop }` is one loop per value.

A run is checked once, with the count unknown. The check walks the
run's steps from the state the chain enters it in, then again from
the state that walk leaves, and admits the run when the two walks
leave states that agree in whether the outgoing bearing is bound. A
walk that succeeds ends in a shape fixed by the run's last drawing
step and the directors after it, not by the state it was entered in,
so the second walk ends where the first did (a run that draws
nothing fails its second walk). Every count from one up then leaves
that same state, so the steps after the run meet the same grammar at
every count. The last copy is the exception: where `Next` lowers to
`Start` it may leave a different state, `Closed` among them (a ring's
last copy closes). The states the two walks start from need not agree
in the incoming bearing or in the outgoing bearing's mode. No step's
admissibility reads the mode; where a step's admissibility reads the
incoming bearing (`.tangent()`, `.cusp()` and `.turn` need a leg
end), walking from both states already decides it; and otherwise the
difference reaches only the junction check at the leg that leaves the
tip. (The sharp ring's copy 0 enters a plain point and every later
copy a leg end; every copy of the rounded ring's run below enters a
leg end.)

The check decides grammar only. The run lowers to its copies at the
count it evaluates to, and that flat program is walked and judged as
any program is: whatever reads values or the copies themselves (where
the pen stands, whether a later `line_to` lands, the profile's
validity) is judged at that count, and the whole-loop lowering reads
which pieces continue one another off that flat program. Each piece
belongs to its drawing step at that copy's member, so a corner
between two copies is the earlier copy's fillet. A count of zero
draws no copy, and what stands outside the braces is judged as
written:
- a block of loops at zero is no loop;
- a run at zero is absent from its chain, judged by a walk with the run
  removed;
- a ring at zero refuses, its read of `P[0]` naming the index.

A **ring**, a loop that is nothing but the copies of a run, is
`start(P[0]); each k { steps …, line_to(Next) }` with `P` a list of
points and `Next` meaning `P[(k + 1) mod N]` (the steps, if any,
leave the tip at a Point, where `line_to` is the chord leg). At the
last copy `Next` is the value the chain starts from, so it lowers to
`Start` and the ring closes with nothing compared. A **rounded ring**
takes its sides as poses: with `P` a list of poses (a point and a
direction each), it is

```text
start(P[0].point).angle(P[0].dir).fillet(Ahead, r, Line::along(P[1]))
    each k in 0..N−1 { .tangent().fillet(Ahead, r, Line::along(Next)) }
```

with `Next` meaning `P[(k + 2) mod N]`. The first fillet stands
outside the run because it is entered at an absolute bearing with no
incoming one, where every copy is entered at the leg end a fillet
leaves; each copy enters a leg end and leaves one, which the rule
above accepts. At the last copy `Next` lowers to `Start` and the step
is the seam fillet, so the last copy differs: it closes, and it draws
one piece more than the others (the seam fillet's RunOut to the
entry point).

The braces mark which steps repeat, because those steps need not
read `k`: a tooth drawn by `turn(a)`, `line(s)`, entered at a leg end
and leaving one, reads nothing, while a fillet's arrival is absolute
data, so a fillet in a run reads `k` or `Next`. A profile whose steps
read `k` with no braces is a definition that reads `k`: one profile
per value inside a binder over `k`, read as containment allows
(DESIGN `[repetition]`). A read of `k` outside the braces, in a
profile that has them, refuses. A motif whose copies differ in
structure is a builder function over the one chain
(`fn motif(p: PartialPath<Directed>) -> PartialPath<Directed>`),
associative at the language level. Either way there is no second
path value and no glue seam to value-match.

### The open end: a path

A chain that does not target `Start` is a **path** (DESIGN
`[variables.kinds]`, `Path`): it ends at its last step, open, and
there is no ending verb to author — no closing step is the
spelling. A path ends at a **leg end** and nowhere else (the state
every step that draws leaves), with nothing bound after it. Every
other state is a step half taken — the entry `start(p)` alone, a
director with no leg after it — and a program that stops there
refuses as an inadmissible transition (the replay driver's Transition
class), reported as the path's. The rule is stated by the type:
the typed surface's `.end(tol)` exists on the leg-end state only,
and the driver's one open arm calls it.

A path lowers through the loop's own lowering, finished at its last
vertex instead of back at its entry: the same stored segments, the
same close-time checks (fillet declarations re-read, arcs read back,
cusps on straight legs), the same structure record. What differs is
the shape. A path is its **entry pose** (the entry vertex and the
direction its first leg leaves along, as the program bound it), its
**legs** in order (a line, or an arc's centre, radius and signed
sweep) and the **joint** between each two: declared tangent, a
declared cusp, or a corner, which carries the turn its junction
check read (how a sweep reads a corner is DESIGN
`[variables.kinds]`'s). A path's two ends join nothing, so it has one joint
fewer than legs, and no seam. It replays as a loop does, plain,
recording, or guided by an `f64` pass's record at a lane scalar.

## 2a. Vocabulary growth (2026-08-08, ratified via PROFILES-V2-DESIGN VQ1(b))

PROFILES-V2-DESIGN §V7's VQ1 ruling is **(b)-direct**: the algebra
grows until the persisted corpus authors fully, BEFORE the schema
switch. Items 1–5 are that growth's cheap set — five constructors,
all closed-form, all lowering to the same v1 form §2 lowers to.
Items 1a and 1b (the rectangle; points and directions as variables)
and item 6 (the arc known by how it arrives) were added later on the
same terms. The evidence is the list of walls LIB-U2 PR-2 hit
migrating the corpus (in LIB's log): directors written as angles are
ulp-dirty (item 5), arc binding modes were missing (items 2 and 3),
and a side could not be anchored at its far end (item 4). Fillets
whose carrier is an arc (the rocker's five) are not here: they are
§2b and §2c.

Items 1–5 revise nothing in §2: the lattice, the entry rule, the seam
rule, the fillet's DOF count and PQ4 stand exactly as ratified. Item 6
adds a leg verb to §2's Legs and a closer to its Closure; the rest
are additions to the surface, and each one states below what it consumes,
what it determines, and what it refuses.

### The two exactness contracts

Every constructor here obeys both, and they are what make the growth
safe to migrate a byte-identical corpus onto:

1. **Authored points are stored verbatim.** A point the author types is
   emitted as itself. Every derived quantity — bulges, rays, corners,
   trim points — is computed at LOWERING, from those authored points.
   Nothing computed is ever re-typed by the author, which is why the
   algebra and a hand-built chain given the same authored points agree
   bit for bit, not merely to tolerance.
2. **Direction-exact rays.** A director may fix an ANGLE (and derive
   its ray) or fix a RAY directly. The second spelling exists because
   the first cannot be exact: `sin_cos` quantizes, so `.angle(PI)`
   yields `(-1, 1.2246e-16)` and carries that ulp into every corner
   downstream. Where a ray is what the author means, the ray is what
   gets stored.

### 1. `circle(center, r)` — a complete-loop program form

**Consumes** a centre and a radius. **Determines** the whole loop: it
IS the profile loop, not a chain step, so there is no tip to continue
from and no verb that follows it.

It authors **no seam**. That is the load-bearing property. PQ4 (§6:
where a closed loop's seam may sit) is a rule about CHAINS, and it is
untouched — a chain still cannot close mid-carrier undeclared. The primitive lowers exactly as
`circle_split(c, r, 1, 0)` does — one kernel — to ONE segment: a full
turn (Δθ = 2π) on its carrier at one vertex, at +x (angle 0 from the
centre). It stays its own verb in the program, so a program reads back
as it was written. That vertex is where a swept wall's seam sits; it is not
a junction anyone said, and nothing is declared tangent — there is no
tangency to declare, it is one circle.

§6's PQ4 entry records the M2 precedent of splitting a closed
carrier by convention as "considered and declined", so the citation
deserves one clause: what was declined is
the CHAIN relaxation — letting an authored loop close mid-carrier,
which would have touched the one-authored-side-one-carrier discipline
germ matching and the merge ladders lean on. Nothing here reopens it.
(PQ4 was later revised to admit a seam at a declared tangent joint,
§6; that revision is about chains too.) This primitive is not a chain
and authors no seam, so the chain rule stands untouched and a chain
closing on its own carrier without the declaration refuses (pinned
by test).

`circle` itself offers no control over the split. A loop whose
downstream naming depends on the seam structure (the tour's boss wants
three 120° arcs so a boolean can cross a three-face rim seam) authors
it with `circle_split(centre, r, n, phase)` instead — the
declared-subdivision closed carrier: `n` arcs of equal sweep, first
vertex at `phase` from +x, `n ≥ 1` or `CircleSplitCount`. Its vertices
are DECLARED TANGENT JOINTS on one carrier (that the arcs share one
carrier is the emission layer's bookkeeping, not a lattice
decision), so it too authors no seam and PQ4 stays untouched; the
count and phase are simply authored data. `n = 1` is `circle` with an
authored phase: one full-turn segment whose vertex sits at `phase`.

**Refusals**: `r` not definitely positive (`NonpositiveCircleRadius`),
through the same funnel as the other sign gates.

**Composition**: a circle is one loop among others — profiles mix
circle loops and chain loops freely. §6's mixed-authoring rule is read
at LOOP granularity, as it always was: no loop is half raw.

### 1a. `rectangle(centre, width, height)` — a complete-loop program form

**Consumes** a centre, a width and a height: the three numbers the
author wrote, stored as written (`[recipe.forms]`). **Determines** the
whole loop, as `circle` does: an axis-aligned rectangle centred on
`centre`, not a chain step. It lowers at replay to four legs,
counter-clockwise from the lower-left corner, and its seam sits at that
corner, a junction, so PQ4 is untouched. Its four sides are the step's
indexed pieces `0..3` in that order, as `circle_split`'s arcs are.
A rotated or rounded rectangle is a chain.

**Refusals**: `width` or `height` not definitely positive, through the
same funnel as the other sign gates.

### 1b. A profile's points and directions are variables

Every point argument of a step (`start`, a target point, `Center` c, `Via`
q, a fillet arrival's or `arc_onto` target's point, a circle's or
rectangle's centre) holds one `Point2` variable, and every director,
and every `dir` a fillet arrival or an `arc_onto` target carries, one
`Direction2`, in the profile's own coordinates
(`[variables.poses]`). A written `(x, y)` mints an anonymous `Point2`
whose `x` and `y` are anonymous `Length`s it owns; naming it lets two
steps share it. A written direction is a family of forms
(`[recipe.forms]`), each kept as written and lowering through one
reading, its unit ray: an angle from the profile's +x (`.angle(θ)`) or
a ray (`.toward(dx, dy)`, §2a item 5). A director also takes a
`Direction2` value in place of a written form (`.angle(pose.dir)`). A
pose — a written `(p, dir)`, a curve's `c.start()`/`c.end()`, `Start` —
exposes its `.point`, a `Point2`, and its `.dir`, a `Direction2`; the
entry splits one this way (`start(pose.point).angle(pose.dir)`, §2
Binders), and `Line::along` takes one whole. Other 2-D
poses are DEFINED by a read off a piece an earlier step drew, addressed
by its piece locator (NAMING-DESIGN N1: step id and role), or moved from one by a slide
along a `Direction2` by a `Length` (`[variables.poses]`):

- `Centre { piece }` — the centre of that piece's arc carrier, written
  or derived;
- `Vertex { piece }` — where that piece starts, as the replay
  constructed it: a role the current values do not draw as its own
  segment (a `Zero` fit's run, a run N1 merges onto its neighbour) still
  has the start its construction gives it, though a name on it
  vanishes;
- `Heading { piece, sense }` — the departure tangent of any drawn
  piece (a straight's ray, an arc's start tangent), with or against
  it; `AlongTrace` is the same read off a traced face's tangent, and
  it names that face (and its crossing) as its own data: it does not
  read the face an earlier trace step ran onto.

An `Axis2` is a **line of the profile**: a directed line in its plane
(`[variables.kinds]`). It is one kind, and a revolve's axis reads one
whole. Every profile has two lines without being asked, its x and y
axes; on a profile drawn on a frame they are that frame's x and y axes.
A line is DEFINED in one of two ways, as every 2-D pose above is, by a
read or by a move:

- `Along { piece }` — the line lying along a straight piece: through
  where the piece starts, along its ray. It is a read, so it follows
  the piece when the profile is edited, and an arc piece refuses (a
  role the verb does not draw);
- the profile's x or y axis moved by a slide along the profile's x by
  a `Length`, a slide along its y by a `Length`, and a spin about
  where it then stands by an `Angle`, each move its own row. With no
  moves it is that axis itself.

A line, like any 2-D pose, may be named. A named line is listed in the
profile's rows and drawn in its sketch, and a node reading the profile
may read it, as a revolve reads its axis.

`Start` is a named value of the same kind. Its position is the entry
vertex. Its direction is the entry's absolute bearing where the entry
writes one; where the entry's plain point (`start(p)`) is left by a
self-aiming first leg instead, it is a read,
`Heading { first piece }`: the departure of the loop's first piece,
as that piece's own data derive it (a straight's ray, an arc's start
tangent, `arc_onto`'s chord-reflected departure). It is defined, not
remembered: a step that reads `Start` reads that definition, after
the first piece in program order, as every read is. So
`start(p).fillet(Center{…}, r, Line::along(Start))` refuses as a
read before the read piece is drawn: its arrival reads the
departure of the very arc the step is drawing.

A read is a definition, not an output: the profile keeps its one
`profile` output, and a definition reading piece `s` may be read only by
a step after `s` in program order (loop order, then step order), so no
cycle is representable. It resolves from the prefix replay, as the
trace steps do. A bore is one named `Point2` read by two circles,
concentric by construction.

**Refusals**, typed at the edit door and at load: a read of a piece not
drawn before the reader (a fillet draws all its pieces at its own step,
so its pieces are drawn exactly when the step is); a role the verb does
not draw (the centre of a line);
a reader outside the variable's coordinates. A read whose step the
program dropped is left unresolved, never re-pointed.

### 2. The arc through a point — `arc_to(Via { q, p })`

**Consumes** the tip, a through-point, and an endpoint.
**Determines** the arc through those three points. A free arc: the
junction semantics are `arc_to`'s exactly — at a leg end the §4
item 1 check runs against the arc's start tangent;
`arc_to(Via { q, p: Start })` is a sharp arc seam. It is a LEG, not an
arrival: the arc arrival through a point is the fillet's
`Arc::Via { q, end }` (§2 Fillet), whose target carries its end
direction.

The through-point is authored but is NOT a chain vertex — it is the
bulge's input, and the bulge is derived at lowering by the existing
inscribed-angle closed form. This is the first constructor where an
authored point is not itself on the emitted chain, and the §4 item 3
invariant survives intact: the through-point keeps the meaning its
step gives it (it lies on the arc), just not at a vertex. (The point
of a fillet's `Line::along` means a line, §4 item 3.)

**Refusals**: a through-point within ε_input of the chord LINE
(`ArcViaCollinear`) — one refusal for the whole collinear class,
on-chord, beyond-the-end and on-endpoint alike, because all three make
the same statement (three collinear points name no arc) and the
recourse is the same (move it off the chord, or author a line);
coincident endpoints (`DegenerateArcChord`).

### 3. The arc about a centre — `arc_to(Center { c, winding, p })`

**Consumes** the tip, a centre, an endpoint, and a winding.
**Determines** the arc from tip to end about that centre, with the
winding selecting which of the two.

The winding is **structural** (`Ccw` | `Cw`), not a number whose sign
the author has to get right. The choice is discrete, so it is spelled
discretely — the same reasoning that makes `.tangent()` a verb rather
than an angle that happens to match.

This is the centre-INTENT spelling: a lantern's belly is *the sphere's
own arc about the globe centre*, and authoring it this way says so,
rather than fitting an arc and hoping its carrier lands on the sphere.

**Equidistance is CHECKED, never repaired.** |tip − centre| and
|end − centre| go through the funnel; a definite mismatch refuses
`ArcCenterNotEquidistant`, naming both radii. Silently re-projecting
the centre onto the endpoints' bisector — or an endpoint onto the
circle — would MOVE AN AUTHORED POINT, which §4 item 3 forbids
outright. Three points that contradict each other are a bug in the
authoring, and the algebra's job is to say which two disagree, not to
pick a winner. An undecidable margin escalates; it is not rounded into
agreement.

**Refusals**: the equidistance mismatch above; a centre within ε_input
of an endpoint (`DegenerateArcCenter` — no radius, so the winding
selects nothing); coincident endpoints (`DegenerateArcChord` — a full
turn is a closed carrier, which is `circle`'s business, not a leg's).

### 4. The far-end anchor — a fillet's `Line::ends_at(p, dir)` arrival

**Consumes** nothing beyond the fillet's own `from`: it is a fillet's
arrival, given as a point and a direction. **Determines** the arrival
line (through `p` along `dir`) AND the side's end: the side runs from
the fillet's tangent point T and STOPS at `p`. The step draws that
straight as its RunOut and leaves a leg end at `p`, incoming
`dir`, so the next verb's junction check runs as after any leg.

The far-end anchor fills a gap in EXPRESSION, not in geometry. `Line::along((p, dir))`
fixes the same arrival line, and the corner is still the carrier
intersection, never authored. What `along` cannot say is where the side
STOPS: it leaves the tip on the line at T and every continuation runs
on along it, so a side whose natural end is its far vertex would need a
length — a number nobody measured. `ends_at(p, dir)` determines the
same carrier as `along((p, dir))`; it adds no geometry, no new DOF,
and no new corner rule, only the side's end, and `p` is on the final
path, authored once.

Consequently the fillet resolution and its corner gates are `along`'s,
unchanged, and the anchor fit check reads `p`, the step's own point: a
trim past it refuses `AnchorOutsideTrimmedExtent`. An exact trim fit —
the arc reaching `p` with no straight run left — emits no degenerate
segment: the side simply IS the arc, mirroring how the incoming side's
exact fit is already handled.

There is no two-point line arrival: a side through `p` ending at `q` is
`ends_at(q, toward(q − p))`, which draws the same line.

**Refusals**: none of its own. `ends_at` is written only inside a
fillet, so there is no order in which it could meet a tip with no
corner to end.

**`Start` is not an `ends_at` point.** An arrival side ending at the
entry vertex is unwritable: it would be a second closing spelling beside
the seam fillet and the closing arc arrivals, and the corpus has no
case for it. If one appears, it is an addition here, not an
improvisation at the call site.

### 5. `toward(dx, dy)` — the exact director

**Consumes** the same angular DOF as `.angle(θ)` — the SAME lattice
slot, set at most once per side, with the same §4 item 1 junction check
at a leg end; it is also the direction form a fillet arrival's
or an `arc_onto` target's `dir` may take in place of an angle.
**Determines** the departure ray directly.

`(dx, dy)` is normalized and the unit ray stored VERBATIM, with no trig
round-trip. Axis-aligned and Pythagorean directions are therefore
exact: `.toward(-1, 0)` gives `(-1, 0)`, where `.angle(PI)` gives
`(-1, 1.2246e-16)`. The components are `Length`s, a displacement, so
a direction can aim along one written in the model's own dimensions
(`.toward(w, h)` runs along a `w`×`h` diagonal and follows `w` and `h`).
Only their RATIO is read — the magnitude binds nothing — so the author
never has to normalize by hand.

This removes the drift of angle-spelled directors at its source. The corpus's one line×line
fillet (the bracket, the #101 showcase) could not move to the algebra
under LIB-U2 PR-2 because its corner is reached through a director, and
an angle-spelled axis ray put both lowered trim vertices 1 ulp off the
hand chain. With `.toward` the corner comes out exactly, and the
bracket lowers bit-identically.

**Refusals**: `(0, 0)`, and any norm within ε_input of zero, refuse
`ZeroDirection`. The sub-ε case is refused rather than normalized
because normalizing such a vector amplifies its own noise into the ray
— and since only the ratio matters, the recourse costs nothing: scale
the components up.

**Representation note**: the outgoing bearing's value widens to
angle-or-direction (both are carried: the ray for every ray
construction, the angle for the arithmetic `.turn(δ)` and arc end
tangents genuinely need). The tip's shapes (§5) are unchanged: the
widening lives inside the outgoing bearing's value.

### 6. The arc known by how it arrives — `arc_onto(target)`

**Consumes** a Point tip (or a Directed tip, where its derived
departure is checked against the bound bearing, §2 Legs) and a
target that carries a direction: `Point(p, dir)`,
`Start(dir)` or `StartArrivesTangent`, the same three forms as the `Via`
arrival's `end`. **Determines** the arc from the tip to the target's
point whose END tangent is the target's direction: it is
`arc_to(End { p })` mirrored. The chord `p − tip` and the end tangent
`t₁` fix the sweep, `θ = 2·∠(chord, t₁)`; the departure tangent is
DERIVED (`t₁` reflected across the chord). Its carrier is the circle
through the tip tangent to `t₁` at `p` — the `Via` arrival's carrier
with the tip as its through-point and no `r` — so the arc is tangent
where it ARRIVES and free where it LEAVES. The direction sits inside
the target, so it is authored once, at the step, and the step completes
there. `ArcData` is untouched: `arc_onto` is not one of its modes.
(History: §2c's 2026-12-08 amendment.)

**Where it starts.**

| tip | result |
|---|---|
| plain point at the entry (`start(p)`) | no junction to check; the derived departure becomes `Start`'s direction, as with `arc_to(Bulge)` |
| leg end | the derived departure is junction-checked when the arc lands: definitely sharp proceeds, a turn zero at tolerance refuses `JunctionTurnWithinTolerance` (recourse `.tangent().arc_to(End { p })`), reversed refuses `JunctionCusp` |
| Directed (absolute or relative bearing) | admitted, checked: the derived departure is checked against the bound bearing, levered by the arc's own arm, refusing `DepartureOffDirection` (§2 Legs); the joint is the bound bearing's |

**What the target says.**

| target | result |
|---|---|
| `Point(p, dir)` | the arc to `p` arriving along `dir`; the tip lands as a leg end at `p`, incoming `dir`, departure free |
| `Start(dir)` | the sharp seam, closing at the step; classified as every seam is — a zero turn refuses `SeamTurnWithinTolerance`, recourse the token |
| `StartArrivesTangent` | the tangent closer: the token supplies `Start`'s direction, as on the `Via` arrival; joint 0 is constructed and nothing is checked at the seam (the departure is still junction-checked) |

**Refusals** are `End`'s, through its own kernel with the
reflected direction: a target at the tip is a degenerate chord
(`DegenerateArcChord`); a direction along the chord ahead is a straight
segment, not an arc; behind it is the full turn (`DegenerateArcChord`).
From a leg end, an arc whose
derived departure is tangent to the incoming curve refuses
`JunctionTurnWithinTolerance` at the departure (recourse
`.tangent()`). After `.tangent()` it is the checked row: on the
stadium, `.tangent().arc_onto(StartArrivesTangent)` checks its
derived departure against the relative bearing and closes when the
data agree, as `.tangent().arc_to(End { p: Start.arrives_tangent() })`
does from the other end.

**What it is not.** Not a fillet verb and not an `ArcData` mode, so it
has no fused form: an arrival direction on a fused arc would be met
mid-arc, at its anchor, not at its end. An `arc_onto` arc filleted at
its own end has no spelling; its mirror `End` is an `ArcData` mode
and has one (`fillet(End { p }, r, to)`). Item 4's far-end `Start`
form is unwritable.

Ev's `B`, its loop entered at the spine's foot, and a `D` whose cap
meets the entry tangentially — every direction a fact the author has,
no departure angle written:

```text
start((0, 0)).toward(0, 1).line(2)              // spine
    .toward(1, 0).arc_to(End { p: (0.25, 1) })  // upper bump: departure known; waist off the spine
    .arc_onto(Start(toward(-1, 0)))             // lower bump: arrives west at the foot; sharp seam

… .line_to(tip).arc_onto(StartArrivesTangent)   // D: corner at the tip, cap tangent at the entry
```

The upper bump ends at the waist with end direction `(−15, −8)/17`; the lower
bump's derived departure there is `(15, −8)/17`, a sharp corner turning
about 124°, and both bumps keep clear of the spine between their ends.
With the loop entered elsewhere, the lower bump is
`.arc_onto(Point((0, 0), toward(-1, 0)))`, which lands a leg end
at the foot with its departure free, so `.toward(0, 1)` turns the sharp
corner up the spine.

## 2b. Arc-carrier fillets: the compound register (history, superseded by §2c)

Moved to Appendix A, *2b. Arc-carrier fillets*; what survives of the register is kept here.

What SURVIVES of it, verbatim: the derived-corner resolution
machinery (the squared-radius rule, the advance/reach gates, the
lifted S8 ladder — `path/arc_fillet.rs`, bit for bit), the
squared-radius design rule (LB4), and, until §2c's 2026-12-08
amendment retired it with the seam retrim, the mid-arc-seam rule
(LB5: `.to(Start)` needs a straight first side because the seam
retrims the entry vertex).

## 2c. The fillet redesign (history and rulings)

Moved to Appendix A, *2c. The fillet redesign*, with its dissolution and 2026-12-08 amendments; the shipped transition table is in §5.

The program Step vocabulary carries the same spelling as the
surface: pre-release, the step set is not a compatibility
surface (LQ7a's clean break).

## 3. Surface vocabulary

| Form | Lattice transition | Notes |
|---|---|---|
| **TIER 0 — CORE** | | |
| `start(p)` | → plain Point | the entry: one value, position known, no incoming bearing, outgoing bearing unbound; the entry's bearing is the director after it (`start(p).angle(θ)`), a pose splits as `start(pose.point).angle(pose.dir)` |
| `.angle(θ)` | Point → Directed | angle binder, an absolute bearing (at a leg end, a corner the junction check examines at the leg that leaves it) |
| `.tangent()` | leg end → Directed (relative, smooth) | inherit + declared: the one way to carry on smoothly from a leg end; every bearing-taking leg after it is supplied the incoming tangent, and every self-aiming leg after it is checked against it; ill-typed on plain points |
| `.turn(δ)` | leg end → Directed (relative bearing, corner joint) | the bearing turned by δ from the incoming one; it gives the same ray as `.angle(incoming + δ)`, not the same mode; `turn(0)` refuses → `.tangent()`; `turn(±π)` hits the reverse class |
| `.cusp()` | leg end → Directed (relative, reversed) | `.tangent()` reversed: the departure is the reverse of the incoming tangent, and the declared cusp is emitted (§4 item 1); ill-typed on plain points |
| `.toward(dx, dy)` | Point → Directed | §2a item 5 — the exact director: same slot as `.angle`, ray stored verbatim |
| `line(len)` | Directed → leg end | the straight bearing-taking leg: it departs along the bound bearing. After `.tangent()` at an `along` fillet's tangent point it measures from that point. After `.tangent()` it continues the incoming leg's run, and the joint `.tangent()` declares is a constructed tangent joint (§4 item 4); chained, it mints the declared tangent joints of a straight run said on more vertices than it has corners — the loft vertex-budget shape. |
| `line_to(target)` from a Directed tip | Directed (absolute or relative bearing) → leg end; `Start` → complete loop | the CHECKED straight leg to a point: the departure is the bound ray (after `.tangent()` at an `along` fillet's tangent point, the arrival line), and the target says where the leg stops. The bearing is already known, so nothing is inferred from the target's position — the kernel CHECKS the target lies on the bound ray (`lands_on_ray`, §2: on a run of such legs it reads the line bound where the run's direction was bound, never re-anchored at an accepted vertex) within ε_input, metered as the target's own lateral displacement from that ray (no lever: the datum is a point), and refuses `ContinuationTargetOffRay` past the band. The emitted vertex IS the authored target (§4 item 3), never its projection. `Start` is the structural CLOSER: it mints no vertex — the entry is already one — and runs the SEAM check unchanged, refusing `SeamTurnWithinTolerance` when the seam is undeclared and zero-turn; `Start.arrives_tangent()` is the target that DECLARES it (§6, PQ4) and inverts that verdict. After `.tangent()` (a smooth joint) the zero-turn joint is the one `.tangent()` CONSTRUCTS (2026-09-02), so it enters the loop's constructed joints (`ConstructedLoop::constructed_joints`); after `.cusp()` it is the declared cusp; after `.angle`/`.toward`/`.turn` the joint is a corner, examined by the junction check at this leg |
| `nurbs_in_place(len1, …)` / `nurbs(curve)` | Directed → leg end | legs; the NURBS pair awaits the segment vocabulary (VQ7) |
| `arc_to(spec)` | Point → leg end (Bulge/Via/Center); Directed → leg end (all modes) | the sharp arc leg over the `ArcData` family; admissibility = the state-keyed trait matrix: the self-aiming modes from a Point, and from a Directed tip checked (derived departure against the bound bearing, `DepartureOffDirection`); the bearing-taking modes from a Directed tip, absolute or relative; `End{p}` is the arc to `p` leaving along the bound bearing; `p: Start` closes |
| `arc_onto(target)` | Point \| Directed → leg end (`Point(p, dir)`); → complete loop (`Start(dir)`, `StartArrivesTangent`) | §2a item 6 — `End`'s mirror: the arc to the target's point whose END tangent is the target's direction; departure derived and junction-checked, and from a Directed tip checked against the bound bearing (`DepartureOffDirection`); `StartArrivesTangent` supplies `Start`'s direction |
| `fillet(from, r, to)` | consumed per `from`, yielded per `to` (rows below) | §2 Fillet — the one fillet verb; every piece it owns (RunIn, Arc, and for `ends_at`, the arc arrivals and `along(Start)` RunOut) is drawn at this step |
| `from`: `Ahead` | consumes Directed (absolute or relative) | line incoming: the ray along the bound bearing (ray extension off a leg end under `.tangent()`) |
| `from`: an incoming arc spec | consumes Point (the self-aiming modes) \| Directed (`Radius`/`Sweep`/`ArcLen`/`End`, and the self-aiming modes checked) | the fused incoming, state-keyed as `arc_to(spec)`; `Radius` is arc extension under `.tangent()` |
| `to`: `Line::along(pose)` | → leg end at the tangent point T; `Start` → complete loop | `pose` is `(p, dir)`, `Start` or, in a run, `Next`; `p` fixes the arrival line only and need not lie on the path; T is an ordinary leg end: `.tangent()` carries on along the arrival line, and a director there makes a corner; `along(Start)` is the seam fillet: it draws on from T₀ to the entry point (RunOut), a vertex with a constructed tangent joint, and moves no earlier piece |
| `to`: `Line::ends_at(p, dir)` | → leg end at `p` | the far-end anchor (§2a item 4): draws the straight from T to `p`; `p` is a point, never `Start` |
| `to`: `Arc::Center{c, winding, p}` | → leg end; `p: Start` / `Start.arrives_tangent()` → complete loop | interior `p` is a HARD anchor (run drawn, ordinary leg end); `Start` keeps the entry vertex |
| `to`: `Arc::Radius{r, side, at: p, dir}` | → leg end at `p` | centre DERIVED from `(p, dir)` and `side`; `p` a point only |
| `to`: `Arc::Via{q, end}` | → leg end (`Point(p, dir)`); → complete loop (`Start(dir)`, `StartArrivesTangent`) | the circle through `q` tangent to the target's direction at its point; the token supplies the end direction |
| `Start` | pose VALUE | targeting it closes, structurally; the seam's junction is classified and, UNDECLARED, a tangent one refuses `SeamTurnWithinTolerance` from every closing verb |
| `Start.arrives_tangent()` | target of EVERY closing verb → complete loop | the seam's joint is a declared **TANGENT joint** — the ONE arrival declaration, because every zero-turn joint is a declared tangent joint (Ev, in-chat, 2026-09-02). `line_to` (from a Point and from any Directed tip), `arc_onto`, `arc_to` in every endpoint-full mode (`Bulge`, `Via`, `Center`, `End`) and the closing `Center` and `Via` arrivals all take it: what it classifies is the JOINT, not the shape of the leg reaching it. Where the leg's target carries its end direction (`arc_onto`, the `Via` arrival) the token, as `StartArrivesTangent`, SUPPLIES it — the joint is constructed and nothing is checked. Everywhere else the kernel CHECKS the arriving direction against `Start`'s own, banded through the funnel, the turn LEVERED by the arriving leg's arm (the datum is an angle; §4 item 1's precedent), refusing `SeamArrivalOffDirection` past ε_input, `JunctionCusp` for a reversed arrival and `SeamArrivalLeverTooShort` when the leg is too short to carry the question. It reads NOTHING about the carriers — identity is a fact about carriers, tangency a fact about directions. Joint 0 is constructed, and validation verifies it. |
| `circle(c, r)` | — → complete loop | §2a item 1 — closed-carrier program form; a whole loop, not a chain step; authors no seam, so PQ4 is untouched |
| `circle_split(c, r, n, phase)` | — → complete loop | §2a item 1 — the declared-split closed carrier: `n` equal arcs from `phase`, its vertices declared tangent joints on one carrier (the carrier fact is emission-layer bookkeeping) — the same no-seam story as `circle`, with the count and phase authored |
| `rectangle(c, w, h)` | — → complete loop | §2a item 1a — the axis-aligned rectangle as written: four legs from the lower-left corner, its seam at that corner (a junction, so PQ4 holds); its sides are pieces `0..3` |
| **TIER 1 — SUGAR** (one call each; stored as written, lowers to core at replay; adds no semantics) | | |
| `line_to(p)` | Point → leg end | `.angle(toward p).line(dist)` — the Point rows only; `line_to` from a Directed tip is TIER 0 above, with a meaning of its own |
| `nurbs_reversed(curve)` / `nurbs_mirrored(curve)` | Directed → leg end | structural variants of rigid placement; VQ7-banked with the legs |

The surface has one spelling per act. Earlier names (`arc_to(p,
bulge)`, `arc_via` and `arc_center` as standalone verbs; §2b's
`at_on`, `to_on` and `at_toward`; the fillet verbs `fillet(r)`,
`fillet_arc`, `arc_fillet` and `arc_fillet_arc` with their arrival
binders) were deleted, not kept as aliases.

All-rounded square (4 points + 4 directions; each `(mᵢ, dᵢ)` fixes a
side's line. `m2`–`m4` may be any point of their lines — a point that
must lie on the path is a vertex, written with `ends_at`; `m1` is the
entry point, the vertex where the seam fillet's RunOut meets the first
side):

```text
start(m1).angle(east)
    .fillet(Ahead, r, Line::along((m2, north)))
    .tangent().fillet(Ahead, r, Line::along((m3, west)))
    .tangent().fillet(Ahead, r, Line::along((m4, south)))
    .tangent().fillet(Ahead, r, Line::along(Start))
```

Mixed sharp + fillet + tangent (`len2` measured from the fillet's
tangent point):

```text
start(a).angle(d)
    .line(len)
    .tangent().arc_to(End { p: b })
    .angle(θ).fillet(Ahead, r, Line::along((m, θ2)))
    .tangent().line(len2)
    .arc_to(Bulge { p: Start, b })
```

**Refusals.**

Compile-time, from the lattice and the `ArcData` trait matrix (§2c):

- a second director on a Directed tip (`.toward` counts exactly as
  `.angle` does);
- `fillet(Ahead, …)` or a bearing-taking leg from a tip whose
  outgoing bearing is unbound, a leg end among them (a leg end
  continues through a director or a self-aiming leg, §2 Legs);
- `.tangent()`, `.cusp()` or `.turn` on a plain point;
- `fillet(Ahead, …)` or `.tangent()` at the entry point before its
  bearing is written (§2 entry rule);
- `ends_at` with `Start`;
- a fully-authored NURBS leg targeting `Start` (the closing variants,
  §2 Legs, are the spelling);
- a bare point as `arc_onto`'s target: it carries a direction
  (`Point(p, dir)`, `Start(dir)`) or is the token;
- any chain verb after `circle`, `circle_split` or `rectangle`, whose
  result is a whole loop;
- every inadmissible (state, mode) pair of the `ArcData` matrix,
  which is a missing impl — unrepresentable, not refused (at the
  wire the same pair is the replay driver's Transition class).

Typed runtime errors, from geometry — the lattice guarantees the
authoring, never the geometry:

- the junction check (§4 item 1) and the seam check (§2 Closure);
- `ContinuationTargetOffRay`: a checked `line_to` target off the
  bound ray (§3's `line_to` row);
- `NoCornerForFillet`: the pair-level conditions that name no corner
  at all (carriers parallel, carriers never meeting);
- `NoCornerOfPair`: the envelope naming every corner that refused at
  the answering stage, each with its own reason and point (a pair
  derives up to two corners, and most refusals list one). The
  reasons: `r` too large; the corner behind the ray or past an
  `ends_at` endpoint; no tangent circle; a trim that would eat an
  anchor the step authored, or the entry point the seam fillet's
  RunOut ends at (`AnchorOutsideTrimmedExtent`, #101's
  `TangentJointOutOfRange` fit gating generalized, carrying the
  side's carrier kind); the permanently refused enclosing class; or a
  fillet circle that is a leg's own carrier (`CoincidesWithLegCarrier`);
- `CuspDoublesBackOverLeg`: a `.cusp()` left on a straight leg whose
  next segment leaves that vertex straight, which can only run back
  over the leg, so the close refuses it at the cusp point;
- `TangencyContradicted`, from the verify layer (§4 item 2).

From §2a and the arc modes: `NonpositiveCircleRadius`;
`ZeroDirection`; `NonFiniteDirection` and `UnderflowedDirection` (a
direction whose length the FORMAT lost, by overflow or underflow:
not a coincidence at any tolerance, so the recourse is scale, not
ε); `ArcViaCollinear`; `DegenerateArcChord`; `DegenerateArcSpec` (a
zero bulge, a non-positive sweep or arc length);
`ArcCenterNotEquidistant`; `DegenerateArcCenter`; `CircleSplitCount`;
`SeamArrivalOffDirection` (a declared seam arrival that definitely
does not continue the entry's outgoing direction: the levered miss,
its lever and the member that declared, in the payload; a reversed
one is `JunctionCusp`); `SeamArrivalLeverTooShort` (a declared
arrival on a closing leg whose arm cannot carry the question);
`DepartureOffDirection` (a self-aiming arc — `arc_to` in the
`Bulge`/`Via`/`Center` modes, `arc_onto`, or a fused incoming in
those modes — leaving a Directed tip, whose derived departure
definitely does not continue the bound bearing: the levered miss and
its lever in the payload; a reversed one is `JunctionCusp`).

Retired refusals, kept because older logs name them:
`ArcCarrierSpelling` and the doctrine-level `FilletCarrierUnsupported`
(with the §2b register: a refusal keyed on the carrier is unwritable
when the tip carries none — contact on a carrier is the fused
incoming, `fillet(Ahead, …)` is ray extension, and `nurbs_fillet` is
an absent verb); `ArcLegOnOpenFillet`, `ArcLegOnBoundArrival` and
`FarEndAnchorWithoutFillet` (§2c's 2026-12-08 amendment: each refused
an order of steps that needs a state recording something owed, and
no such state exists, so the order cannot be written); and
`SeamRetrimsArcFirstSide` (the seam fillet does not retrim the first
side).

**What a refused fillet hands back.** A refusal states what the
fit decided, in that decision's own numbers; it carries no carriers
and no partial loop, and `ReplayError` is the same for every caller.
What the fit was handed, and what it found, is the drawing replay's
construction record (`replay_drawn`, `crates/profile/README.md`):
each side recorded at the step, and the fit's answer after it.
Both come out of one replay, so the editor draws a refused step's
sides beside its refusal and they cannot disagree. The anchor-fit
entry (`AnchorOutsideTrimmedExtent`) carries each overrunning leg's
setback and available extent, and the radius of the fillet that
ends exactly at the anchor, so its recourse values both levers.

## 4. Safety invariants

1. **No junction is silently within the input tolerance of
   tangent.** A corner — a bearing bound at a leg end by
   `.angle(θ)`/`.toward`/`.turn(δ)`, or a self-aiming leg's own
   departure from one — is examined by the step that draws the
   piece leaving it, at that step and no later. It classifies the
   departure against the incoming tangent and its reverse, on the
   turn's margin `sin φ · arm`: the turn's sine levered by the arm
   of the first piece that step actually draws leaving the corner
   (a line's length; an arc's lesser of radius and chord) — the
   leg; for a fillet, its RunIn, or its arc where the RunIn fits
   `Zero` and is not drawn; for a fused incoming arc, its trimmed
   run, or the fillet arc where that run is empty — and nothing
   else. No arm of the incoming leg is stored or read, and nothing
   about the check is deferred to a later step. Outcomes: definitely-sharp proceeds;
   a margin zero at tolerance refuses — ONE refusal, one recourse,
   for any sub-ε_input margin (D4's two-tolerance principle). The
   margin cannot tell a small turn from a short arm, so the refusal
   states the turn and its lever rather than a tangency: "this
   junction's turn, sin φ = … (cos φ = …) over the departing leg's
   arm of … m, is zero at tolerance. Recourse: if the angle is real,
   lengthen the departing leg (or grow an arc's radius); if smooth,
   declare it: .tangent() in place of the director, or, where a leg
   aimed itself, .tangent() and then .line_to(p) for a straight leg
   to a point or .arc_to(End { p }) for an arc to a point;
   otherwise move the geometry". `.tangent()` makes the joint exact
   by construction; an arc that aimed itself by a bulge, a
   through-point, a centre or an end tangent drops that datum for
   `End`'s, or keeps it and is checked (`DepartureOffDirection`),
   and at the seam the declaration is the arrival token or
   the seam fillet. Both factors ride the payload as data; the
   message never forks on exactly-on vs in-band.
   A margin zero at tolerance whose cosine, levered by the same arm,
   is definitely negative refuses as a cusp (the reverse-tangent
   class), and the refusal names the authoring door:
   `.cusp()`, the cusp analogue of `.tangent()`, authors the
   reverse-tangent junction exactly and emits the declaration.
   Declared cusps are legal kernel geometry (D1 tier 3's
   second-order wedge arm: legal at rest iff jet-determinate, the
   intent declared where the tangency is created).
2. **No tangency without declaration**: tangency enters only via
   a written declaration — `.tangent()` (or `.cusp()`) where a leg
   end is departed, `Start.arrives_tangent()` where the seam is
   arrived at — or fillet construction; the lowering emits the
   declared flags — declaration by construction, never inference.
   (`.tangent()` is a construction, not a claim: the direction is
   inherited exactly, so there is nothing for verification to
   contradict. `TangencyContradicted` remains the verify-layer
   door for raw-authored segment chains, where a flag is a claim
   about independently-typed numbers.)
3. **No step changes another step's meaning.** A step reads only
   the state, its own written data and the values the program
   names (§2), each value is authored once, and no later step
   moves a point or a piece an earlier step drew. So an authored
   point keeps the meaning its own step gave it: the entry, a
   target, an `ends_at` or arc arrival's endpoint is a vertex where
   it was written; a fused arc's anchor lies on that arc; a
   fillet's `Line::along((p, dir))` point fixes the arrival line
   and nothing else. Junction-owned points (fillet corners, trim
   points, NURBS P0/P1) are implied, never authored, and the
   anchor fit check refuses a trim that would pass a point the
   step itself placed.
4. **Every zero-turn joint is a declared tangent joint** (Ev,
   in-chat, 2026-09-02). The lattice checks DIRECTIONS and
   never asks whether the two carriers are the same: identity is a
   fact about carriers, tangency is a fact about directions, and
   where the directions agree the joint is tangent whatever the
   carriers do. So `.tangent()` onto the incoming carrier is a
   declared tangent joint and is legal, whatever leg follows it —
   `.tangent().line(len)` and `.tangent().line_to(p)` continuing a
   straight run, `.tangent().arc_to(End { p })` continuing onto a
   new arc: declaration by construction, re-checked by the verify
   layer. A leg end
   departs smoothly only through `.tangent()`: no leg reads the
   incoming tangent unasked (§2 Legs).

   *History (this item's earlier reading, kept because the refusals
   it names appear in older logs).* It read "same-carrier junctions
   refuse when DECLARED — `.tangent()` onto the incoming carrier is
   identity, not tangency (#101's rule)", and the continuations were
   said to mint no junction and declare nothing. `SameCarrierJunction`
   was that reading's refusal, along with `refuse_identical_carriers`
   and `validate`'s `TangencyContradicted { same_carrier: true }`;
   all three are retired. What is NOT retired is the undeclared case:
   an undeclared zero-turn junction still refuses `JunctionTurnWithinTolerance`
   (or `SeamTurnWithinTolerance` at the seam). The rule is "declared", not
   "anything goes".

Moved to Appendix A, *§4: the BOOL record (#433 and the BOOL-8 to BOOL-12 units)*.

The #101 verify layer runs UNCHANGED on the lowered output — the
algebra is upstream insurance; the flags remain the contract of
record.

## 5. Elaboration and implementation

Strictly forward, single pass, seam last; every step local and
closed-form (directors bind departures; legs bind from them; each
fillet is the ray×carrier corner construction with both carriers
fixed when reached; the seam resolves when a verb targets
`Start`). No chain expressible in this surface needs
right-to-left propagation, by induction over the chain: every
binding verb consumes only its own arguments plus already-bound
state (the entry binds its position from its args; a leg consumes
the bound bearing and its args; a fillet binds its arrival from its own
`to`; the seam consumes `Start` plus the closing step's own data), and the one construct that needed a
LATER binding (the anchor-free both-ends-trimmed side) is
unwritable. D9:
elaboration is pure f64 structure selection (C6 boundary — it
decides leg parameters, never topology); the lowered profile runs
the ordinary generic pipeline. `UnderdeterminedLeg`/
`OverdeterminedJunction`/`ScheduleDisagrees` (the replay against its
walk's schedule) remain as elaborator backstops, expected
unreachable from the typed surface; a reachable case is a design
finding to bring back here, not a silent fix.

Representation: the tip is three slots of what is known so far, each
a type-level marker over private fields — about the position (known
from `start(p)` on); about the incoming bearing (`Absent`, or
`Known`: a leg end carries it); and about the outgoing bearing's
mode (`Unbound`, `Absolute` or `Relative`, `Relative` only where the
incoming bearing is known). The outgoing bearing's value is held as
the §2a widening has it (the ray stored verbatim, the angle carried
beside it, or a run's line, §2), together with its joint (smooth,
reversed or corner) — a value, not a type: `.tangent()`, `.cusp()`
and `.turn(δ)` are all `Relative`. The slots admit exactly five tip
shapes, plus `Closed`:

| incoming | outgoing | shape |
|---|---|---|
| `Absent` | `Unbound` | plain point (`start(p)`) |
| `Absent` | `Absolute` | the start's absolute bearing |
| `Known` | `Unbound` | leg end |
| `Known` | `Absolute` | absolute bearing at a leg end |
| `Known` | `Relative` | relative bearing |

The outgoing slot is bounded by the incoming one, so the table is
the impl list and a sixth shape cannot be named:

```rust
trait Outgoing<I> {}
impl Outgoing<Absent> for Unbound {}
impl Outgoing<Absent> for Absolute {}
impl Outgoing<Known> for Unbound {}
impl Outgoing<Known> for Absolute {}
impl Outgoing<Known> for Relative {}
struct Tip<I, O: Outgoing<I>> { /* private */ }
```

`Tip<Absent, Relative>` does not satisfy the bound, so a relative
bearing without an incoming one is not a type, not a refused value,
and `.turn`, `.tangent` and `.cusp` are ill-typed at the start by the
bound. The replay driver's `DynTip` mirrors it as a nested enum, a
start arm holding `Unbound` or `Absolute` and an after-the-start arm
holding `Unbound`, `Absolute` or `Relative`, and has exactly these
arms. Binders are written once, generic over the slots they do not
touch; `.tangent()`, `.cusp()` and `.turn` exist only at the leg-end
shape; the junction check reads the incoming bearing and the joint
value when a leg leaves a `Known` tip. Fields are private and
binders and legs the only constructors. No shape records anything
owed, so owed state is unrepresentable, not merely unreachable: a
value outside these five is not one the types can hold. The two
shapes with no incoming bearing are the start's by type: `start(p)`
constructs the plain point, a director on it constructs the absolute
bearing over it, and no leg, fillet or other step has either as its
result type, so no program can reach them after the entry.

`Start` is a value the program names, not memory of drawing (§1b):
its position is the entry vertex, and its direction is the entry's
absolute bearing or, after a plain-point entry, the `Heading` read of
the loop's first piece. Both are defined before any step that reads
`Start`.

Whether two adjacent drawn pieces continue one carrier — a straight
leaving a straight along its own ray, or a closing arc on the first
arc's circle — is not carried by the walk. Its one reader is the
editor's partition, which groups a loop's pieces into walls and
corners; it is computed by whole-loop lowering after the close, from
each joint's kind and the two pieces it joins. Whether two straights
on one line at a smooth joint (the seam fillet's RunOut and a
straight first side among them), or two arcs on one circle, lower to
one edge is not decided here.

**Shipped form: the invariant NOW HOLDS (LIB-RTABLE)** — §2c's
invariant that every transition is declared exactly once and every
projection derived from it (Appendix A, §2c, round 12). The one
declaration is `transition_table!` in
`crates/profile/src/path/program.rs`: one row per (state, verb,
kernel fn, next state), expanded into all nine projections — the
typed method (rustdoc and signature carried by the row, geometry
by the kernel fn it names), the driver arm, the `Step` variant,
the `Verb` tag with its `Verb::ALL` membership, its
`Step::verb` read-back arm and its `Display` word, the verb's row
set (`Verb::states`) and, for an arc-spec verb, the forms its spec
takes at each state (`arc_specs_at`, read off the arc-spec
dispatchers, each declared once by `spec_dispatch!`) — so deleting
a row breaks every projection it feeds at compile, and there is no
second place to write a transition.

## 6. Decided and open questions

Decided during review (details in #124): mixed authoring is OUT —
a loop is authored either in the algebra or as a raw vertex+bulge
chain, never both (representation uniqueness); declared cusps are
legal at the kernel (D1 tier 3's second-order wedge arm) and are
authored through `.cusp()`; there is no
path-concatenation operator (builder functions instead).

**PQ4 — mid-carrier seams: REVISED (Ev, in-chat, 2026-09-01,
the Q1 fifth round; implemented by BOOL-12).** The v1 rule was
that a closed loop's seam sits at a junction or fillet only and
closing mid-side is refused; the M2 closed-carrier
conventional-split precedent was considered and declined, because
the relaxation was thought to touch the same-carrier discipline
(one authored side = one carrier) that germ matching and the merge
ladders lean on. The rule now reads:

> A closed loop's seam may sit at a DECLARED TANGENT JOINT, mid-side
> or not — the seam is a joint like any other, and every zero-turn
> joint is a declared tangent joint. The declaration rides the
> closing verb's TARGET, `Start.arrives_tangent()`, which every
> closing verb takes. Where the arriving leg's data fix its end
> direction the kernel CHECKS that direction against `Start`'s own
> within ε_input through the funnel, refusing
> `SeamArrivalOffDirection` when it definitely does not continue;
> where they leave it free the token supplies `Start`'s direction and
> the joint is constructed. Either way it asks NOTHING about the
> carriers. An UNDECLARED zero-turn seam
> keeps refusing `SeamTurnWithinTolerance`, and nothing is inferred from a
> value: `Start` alone reads exactly as it always did.

Moved to Appendix A, *§6 PQ4: rationale and record*.

**What is still refused at the LATTICE.** An UNDECLARED zero-turn
seam (`SeamTurnWithinTolerance`), from every closing verb, the arc closers included; a DECLARED arrival the direction check refuses
(`SeamArrivalOffDirection`); a declared arrival that REVERSES the
entry's outgoing direction, which is a cusp and says so
(`JunctionCusp`); and a declared arrival whose closing leg has no
LEVER — an arm below ε, where any arriving direction would satisfy
the declaration inside the band — which refuses
`SeamArrivalLeverTooShort` rather than being left to the data
gate's `DegenerateSegment`. Every one of these is a fact about the
ARRIVING leg or about `Start`'s own bits; none reads a carrier. A circular arc cannot generically carry a
tangency at both ends, so a closing arc asked for both gets the
check's refusal with the seam FILLET named as the spelling that
constructs them.

**Which closing verbs take the declaration**: `line_to` (from a Point
and from any Directed tip), `arc_onto`, `arc_to` in every
endpoint-full mode (`Bulge`, `Via`, `Center`, `End`) and the closing `Center`
and `Via` arrivals — all of them, because the token names the joint
rather than the leg. Whether the kernel checks or supplies is the
leg's DOF count: the legs whose data fix an end tangent are checked;
`arc_onto` and the `Via` arrival, whose target carries their end
direction, are built from `Start`'s direction when that target is
`StartArrivesTangent`.

**Where the seam's tangency is constructed.** The seam fillet
constructs both ends of its arc and then draws its own straight
along the entry's line to the entry point, so the joint at `Start`
is zero-turn by construction (a constructed tangent joint) and it
takes no token. Everywhere else the token constructs, wherever the
arriving leg leaves its end direction to its target: the `Via`
arrival, and `arc_onto(StartArrivesTangent)`
(§2a item 6) — the arc through the departure point and `Start` whose
END tangent is `Start.dir`, which spares an author solving for a
departure angle.

## 7. Explicitly out of scope

Constraint-solver interactions (fillets/directors are closed
forms, never iterative); paths that leave their plane (a helix
leg, a `roll` between planar runs) — the planar open chain a
sweep reads is in scope (DESIGN [variables.kinds], `Path`);
spline legs as junction-vocabulary
extensions (they join with their own continuity story when
profiles grow them — PROFILES-V2 VQ7).

## Appendix A: rulings record

*This appendix is the record of the rulings behind §2, §4 and §6:
§2b, §2c's rounds and amendments, §4's BOOL record and §6's PQ4
rationale, moved here from those sections on 2026-12-09. Each keeps
its heading, and its old place keeps a pointer here. §1–§7 are the
current rules; where the record's wording differs from them, they
govern.*

### 2b. Arc-carrier fillets: the compound register (history, superseded by §2c)

This section held the compound-verb register that first opened
arc-carrier fillets: `at_on(p, centre, winding)` (the carrier-bound
anchor, entry and arrival), `to_on(Start, centre, winding)` (the
carrier close that keeps the entry vertex), and `at_toward(p, dx,
dy)` (LB10 route 3, the straight arrival off an arc departure) —
carrier knowledge riding the TIP, consumed by a carrier-aware
`.fillet(r)`, with a typed spelling refusal (`ArcCarrierSpelling`)
walling the doors off from the generic binders.

What DISSOLVED: the register's spelling — under
§2c's axiom carrier knowledge cannot ride a tip, so the doors
re-spelled into the fused family (`at_on`+`fillet` → `arc_fillet` /
the `Center` arrival; `to_on` → `fillet_arc(r, Center { …, p:
Start })`; `at_toward` → the ordinary `.at(p).toward(dx, dy)`
arrival of a fused verb) and `ArcCarrierSpelling` retired with them
— a carrier-keyed refusal is unwritable against the kernel's state
types. The register's full text is the git history of this section
(and #386/#413's threads); the ratified surface is §2c, whose
2026-12-08 amendment folds the fused verbs named here into the one
`fillet(from, r, to)`.

### 2c. The fillet redesign (history and rulings)

Ratified over fifteen rounds with Ev and merged in #419; implemented
by LIB-RESPELL, which re-spelled §2, §2a and §3 to this surface and
compressed §2b to its historical note. The rounds and amendments
below are the record; where they differ from §2, §2 is current.

**THE AXIOM (leads by design — Ev, round 11): every verb can
depend ONLY on its incoming lattice state — Open / Point /
Angle / Directed, carrying nothing but its binding bits
(position and/or tangent) — plus the verb's own authored
arguments. Nothing else about the chain is knowable.** "What
leg produced this point" is not a fact any verb can consult:
being NURBS-adjacent, arc-adjacent, or line-adjacent is
UNREPRESENTABLE knowledge, so no verb can branch on it, refuse
on it, or silently depend on it. [Current statement: §2, "The
state is what is known so far …" and "The walk carries that
state and nothing else", which adds the values the program
names — `Start`, `Next`, a named definition.] (The retired
`FilletCarrierUnsupported` wall was possible exactly because
this axiom was not load-bearing in the ratified text — a
carrier-aware refusal is unwritable under it.)

Everything below DERIVES from the axiom:

- A fillet that needs an arc carrier cannot LEARN it — so it
  must AUTHOR it: the fused incoming (round 7's reframe — an arc
  and the fillet that trims it are ONE authoring act).
- `fillet(Ahead, …)` knows only the ray its Directed tip defines —
  so its incoming side IS that ray, uniformly (round 10's
  ray-extension semantics; off a leg end under `.tangent()` it is
  the leg's tangent ray), whatever leg came before.
- No jet, no carrier data riding the tip, no reach into
  neighbors, no carrier-keyed refusals; the one surviving
  refusal (`NoCornerForFillet`) consumes only the verb's own
  inputs.

**The axiom is ENFORCED BY CONSTRUCTION (Ev, round 12 — not
discipline, structure):** every verb is a PURE FUNCTION over
bare state VALUES — e.g. a fillet's kernel fn takes the bare
`Directed<T>` tip, `r` and its arrival data and returns the bare
state its arrival yields, where the state types hold NOTHING but
their binding bits — living in a SEALED VERBS MODULE with no
visibility into the chain's accumulator. The chain type merely
threads state values through the verb functions and applies
their EMISSIONS (append-leg / insert-arc / extend-ray) to the
accumulating loop on the far side of the module boundary. A
verb consulting the previous leg is thereby UNWRITABLE (its
one parameter has two fields; the module cannot name the
accumulator) — re-introducing carrier-awareness would require
changing a signature, the loud reviewable act such a change
should be. CONSEQUENCE (the drift-proofing dividend, completed by
Ev's round-13 push toward full unification): the surface and
the replay driver become TWO MECHANICAL PROJECTIONS OF ONE
DECLARATION — a single TRANSITION TABLE, one row per
(state, verb, kernel fn, next state), macro-expanded (the
point_state precedent) into all four artifacts: the typed
method, the driver match arm, the Step variant, and the tag
entry. None of those four is written twice, so no two of them
can drift: a missing row is missing from all four, consistently
and loudly; an inconsistent pair is unwritable because there is
no second place to write it. All four are inside `profile`;
what the table does not reach is at the head of
`transition_table!`. **The round-9 exhaustiveness pressure does
NOT ride the same table, and this sentence used to say it did**
(smell-scan S195, corrected by #836): that pressure is over the
ARC-MODE enum `ArcData`, the table is over the VERB vocabulary,
and the three sites round 9 names as matching `ArcData`
exhaustively — the replay driver's arc dispatchers, the persist
wire, the tag map — are hand-written, none of them expanded
from a row. The pressure is real at each of those matches; it
is bought by hand at every site rather than projected from one
declaration. The V2 drift-proofing differential
census RETIRES to one smoke row (it becomes a tautology). The
entry signatures genuinely differ (typed method vs step data),
which is why the unification lives at the DECLARATION level —
the delegation alternative (typed methods calling through the
driver) was considered and rejected: it needs an unreachable!()
where the statically-known state meets the enum return, a
runtime assertion standing where the types should speak.
Spelling freedom (round 14, Ev's trait suggestion): the
REQUIREMENT is the invariant — every transition declared exactly
once, all projections (typed method, driver arm, Step variant,
tag) mechanically derived, drift unwritable. TWO spellings
satisfy it: (a) the table-macro generating all four artifacts;
(b) rows as ordinary trait impls (`impl Apply<Verb> for State`,
one per row, calling the kernel fn — rustdoc-visible, consistent
with the ArcSpecFor admissibility impls) plus a SLIM macro for
only the enum-side projections, which Rust cannot derive from
impls (no reflection — without that step the enum match is
hand-written and the drift point quietly returns). Ruled (Ev, round 15): **prefer (a), the
table macro** — a macro exists in both spellings, so the trait
layer buys little, and (b)'s generic impls (flavored states ×
verb types × associated Out types) add trait-resolution surface
that taxes compile time where (a) expands to flat concrete
methods. The re-spell unit may still adopt (b) only if it
measures no compile-time cost and reads cleaner in situ.
Mechanism details (row/table syntax, emission vocabulary, module
seam) to the re-spell unit's spec.

The invariant's shipped form, the transition table, is in §5.

**The verbs:**

- `fillet(from, r, to)` — the one verb. `from` is `Ahead` (line
  incoming: the Directed tip fully determines a line carrier, so
  no fusion is needed on that side) or an incoming arc spec (the
  fused incoming: the verb authors the arc, mode per spec, and
  fillets off it). `to` is a line arrival (`Line::along`,
  `Line::ends_at`) or an arc arrival (`Arc::Center`,
  `Arc::Radius`, `Arc::Via`), given in full (§2 Fillet).
- Plain `arc_to(spec)` remains for SHARP-cornered arcs;
  converting sharp→filleted is an edit at the same call site
  (`arc_to(spec)` becomes `fillet(spec, r, to)`).
- `arc_onto(target)` is not in the family: it is a leg verb,
  the `End` mode's mirror (§2 Legs, §2a item 6), and unlike
  `End` it sits outside `ArcData`, so it has no fused form.
- **The endpoint lives INSIDE the endpoint-full variants**
  (Ev's round-8 observation, vindicating his wrap-the-args
  instinct): once the family admits endpoint-FREE modes, `p`
  stops being a uniform argument — so `Bulge{p, b}`,
  `Via{q, p}`, `Center{c, w, p}`, `End{p}` carry their target,
  and the endpoint-free variants derive theirs.
- Fillet-after-fillet: the side between two fillets is the
  first's `along` line, and `.tangent().fillet(Ahead, …)` from the
  tangent point it leaves rounds the side's far corner — the §2
  both-ends-trimmed semantics carry over, the side's carrier
  fixed by `along`'s `(p, dir)`.

**Arrivals** (rounds 4–6; respelled by the 2026-12-08 amendment
below): the arrival is the verb's `to`, given in full as data —
its own spec type, separate from `ArcData`: `Line::along(pose)`,
`Line::ends_at(p, dir)`, `Arc::Center{c, winding, p}`,
`Arc::Radius{r, side, at, dir}`, `Arc::Via{q, end}`. Each carries
its anchor and, where its carrier needs one, its direction, so
nothing binds after it. The arrival's `Radius` derives its
centre — never authored (a tangent circle at a pose
has one free length + a side bit; `side` = which half of the
normal the centre sits on, the same single bit every mode
carries in its own dress — winding, bulge sign). The round-4
"arrivals ship Radius-only" staging is SUPERSEDED by round 9,
below.

**`ArcData` (rounds 5–6, extended round 8): spec modes as
standalone value types** — `Radius{r, side}`, `Bulge{p, b}`,
`Via{q, p}`, `Center{c, winding, p}`, plus the ENDPOINT-FREE
pair `Sweep{r, side, angle}` / `ArcLen{r, side, len}` (the arc
analogs of `line(len)`: bearing-taking, endpoint DERIVED —
DOF-complete from a Directed start) and `End{p}` (bearing-taking,
endpoint authored, end direction DERIVED by the tangent-chord
construction — DOF-complete from a Directed start) — with
admissibility a
TRAIT MATRIX
(`ArcSpecFor<State>`, the ArcTarget dispatch precedent): an
inadmissible (state, mode) pair is a missing impl —
unrepresentable, not refused; new modes additive. The matrix is
DOF-derived and STATE-KEYED: `Center@Point` supplies the
direction (retroactively, exactly what `at_on` was);
`Center@Directed` (and `Bulge`/`Via` there) is a CHECKED row: the
derived tangent is checked against the bound direction, never
re-authored by it; `Via{q, p}` is self-aiming, and the
ARRIVAL through a point is the arrival type's `Via{q, end}`,
whose target carries its direction; `Bulge` is chord-relative —
admissible where the chord exists: leg targets AND the fused
incoming specs
(the target `p` is in the args), never arrivals; `End` takes the
same two sites from a Directed tip only, its departure the bound
angle, and the bearing-taking modes (`Sweep`, `ArcLen`, `End`,
`Radius` at the fused incoming) are admissible at every Directed
tip alike, absolute or relative, and at no Point. Full matrix at
the re-spell unit's spec. The wire/program layer records ONE
unified `ArcData` enum for the leg and fused-incoming specs and
one arrival enum for a fillet's `to` (record-as-you-lower keeps
the authored mode; the VQ contracts rely on that distinctness).
**RULED (Ev, round 9): the ENTIRE family ships in stage 1 —
every admissible (site, mode) pair, tested.** The forcing
argument is exhaustiveness one layer down: the wire enum is
matched exhaustively by the replay driver, persist wire, and
tag map, so a declared-but-unshipped variant would need a
refuse-stub arm (forbidden — fail-loud has no stubs) and an
undeclared one makes every later mode enum-growth churn
(tags, replay arms, schema conversation). The family is closed
and DOF-complete; Bulge/Via/Center lowering already exists;
Sweep/ArcLen/End are closed-form; Radius is the fillet-arrival
resolution needed regardless. Use-case-gating applies to no
variant; inadmissible pairs remain unrepresentable (free).

**Bounds:** the capability obligation (`ArcCarrierScalar:
Decide + Bounds`) sits on the arc-involving fillet forms (an
arc `from` or an `Arc::` arrival) and the arc legs — the
generic lattice doors and the line-to-line fillet never carry
it. MEASURED
(2026-08-12): every scalar that drives an authoring chain (f64,
Interval, Probe) implements Bounds; Dual reaches profiles only
by lifting lowered ProfileLoop data. The bound is free in
practice either way. That last sentence is **guarded by the
compiler** (§Q6) and needs no register: the obligation is a trait
bound, so a scalar that stopped satisfying it fails to build at
every arc-involving call site rather than falsifying this
paragraph quietly.

**Honest residuals:** (a) a generic motif that fillets off a
RECEIVED tip of unknown leg kind cannot be written — the caller
names the `from` (explicitness, arguably a feature; the jet
design of rounds 3–4 would have allowed it and was DROPPED with
the fusion reframe); (b) the verb inventory is one fillet verb +
two plain legs, kept tidy by `ArcData` and the arrival type;
(c) SUPERSEDED by round 10, below.

**Superseded en route (the record of the conversation):**
carrier-typed tips (round 2 — capture-at-fillet made them
unnecessary); capture-at-fillet itself and the 2-jet directed
point (rounds 3–4 — the fusion reframe made BOTH unnecessary:
with the arc authored inside the verb there is nothing to
capture and nothing second-order to carry). `at_on`, `to_on`,
`at_toward` all dissolve at the re-spell; the §2b register and
the §2/§3 fillet text rewrite at that unit.

**Round 10 (Ev): `FilletCarrierUnsupported` RETIRES.** The
incoming contact of `fillet(Ahead, …)` lies on the ray AHEAD of its
Directed tip, as new path (latent in §2's own anchoring: the
corner is the carrier INTERSECTION; behind-the-ray-start
refuses) — so after a NURBS leg and `.tangent()` the surviving ray
piece is a GENUINE LINE LEG extending from the curve's end,
lowered and recorded as such; no refusal, no special case. The
same semantics after a sharp `arc_to`: ray extension off the
arc's end. The system's whole shape: **contact ON the carrier ⇔
the fused incoming** (an arc `from`; a `nurbs_fillet` has no closed
form and is an ABSENT VERB — unrepresentable, strictly better
doctrine than the old typed wall); **`.tangent().fillet(Ahead, …)` ⇔
tangent-ray extension**, uniform across line/arc/NURBS incomings. The one
surviving refusal is `NoCornerForFillet` (tangent or disjoint
carriers, a turn zero at tolerance / intersection behind the ray
start) — geometry, not mechanism.

#### §2c dissolution amendment — OnArc retires (2026-08-16)

Ev's in-chat ruling, ratified on delegation after a clean census of
what it touched.

The re-spell unit shipped a fifth tip state, `OnArc` (an
interior arc arrival's tip, its carrier run to the anchor left
un-emitted for the NEXT fused verb to trim). Ev's ruling: the
axiom's own state vocabulary is the four binding states and the
directed point [now: leg end] suffices — carrier continuation folds into the
fused verbs the way `arc_fillet` already folds carrier
authorship. OnArc is an emission-deferral trick wearing a
typestate, and it retires:

- **Arc arrivals emit their run at the verb** — the arrival
  carrier is the verb's own authored spec, so the emission is
  axiom-clean — and the tip lands as an ordinary directed
  point at the authored anchor (a HARD anchor, uniform with
  line arrivals).
- **Arc extension** replaces the `Radius@OnArc` row: from any
  leg end under `.tangent()`, a fused verb's `Radius{r, side}` incoming
  derives its carrier from the tip's binding bits and extends
  it FORWARD as a segment of its own, with a constructed
  tangency at the tip, for every `r` (one equal to the
  incoming radius is a value coincidence, two arcs on one
  circle that item 4 admits, and one within the band of it
  escalates at validation) — every authored `r` names a
  construction, where the retired row was UNGUARDED for
  mismatched `r` (`bulge_from_center` computes from angles
  alone; the emitted run's bulge, claimed centre, and declared
  tangency went mutually inconsistent — a latent defect this
  amendment deletes structurally; the implementing unit pins
  it with an executed probe first).
- **Sharp-after-arc-arrival is restored**: the directed point [now: leg end]
  takes an ordinary director. This closes the vocabulary gap
  the #576 §3 continuation-verb proposal named — that proposal
  is RETIRED (the state deletes instead) — and with it the
  LoopBuilder shim's last caller class, so the shim DELETES
  and #377 closes.
- **Deletions**: `OnArc`, `OnArcIncoming`, `TipState::OnArc`,
  the `DynTip::OnArc` replay arm, Python's `PathOnArc` + its
  arrival-builder returns (the builders re-target the directed
  point), and every doc surface that teaches the state.
- **What is unchanged**: shipped geometry — the census
  (2026-08-16, in LIB-LOG) found the fit gate already refuses
  a trim that would eat the authored anchor
  (`CornerReason::AnchorOutsideTrimmedExtent`), so every constructing chain
  already has its trim at/after the anchor and re-emits the
  IDENTICAL final vertex chain; `p: Start` closes; the entry
  fused rows. The all-blended-loop entry gap is NOT addressed
  here — it lives in the entry/seam machinery and stays a
  named gap.

#### §2c amendment — one fillet verb; the walk carries the lattice state and nothing else (Ev's in-chat ruling, 2026-12-08, `[ev]` PR 8631)

The fillet family as first shipped left a corner open across steps:
`fillet(r)` and `arc_fillet` yielded an arrival side for later binders
to fill (`.at`, `.angle`, `.toward`, the far-end `.to(p)`, the seam
`.to(Start)`), and the arc arrivals and `arc_onto` waited in their own
states (`RadiusArrival`, `RadiusArrivalAt`, `RadiusArrivalDir`,
`ViaArrival`, `ViaArrivalStart`, `ArcOnto`, `ArcOntoStart`) for a
director. Each such state recorded a piece owed to a later step, and the
naming flow paid for it (the arc credited to the resolving step, the
run-out takeover, emission-timed spans). Ev's ruling: the tip's state
is what is known so far about its position and bearings, and nothing else;
no state records a piece owed to a later step, and nothing beside the
state carries such a fact.

- **One verb, `fillet(from, r, to)`**, replaces `fillet`,
  `fillet_arc`, `arc_fillet`, `arc_fillet_arc`, the binders on an
  arrival, the far-end `.to(p)` and the seam `.to(Start)` (§2
  Fillet). `from` is `Ahead` or today's fused incoming spec; `to` is
  the arrival in full: `Line::along(pose)`, `Line::ends_at(p, dir)`,
  `Arc::Center`, `Arc::Radius{r, side, at, dir}`, `Arc::Via{q, end}`.
- **`arc_onto(target)`** carries its direction in its target,
  `Point(p, dir) | Start(dir) | StartArrivesTangent`, as the `Via`
  arrival's `end` does (§2a item 6). This supersedes the premise of
  the 2026-10-19 ruling that no arc spec carries a direction.
- **States retired**: the line fillet's open arrival (`Open`/`Angle`
  reached through a fillet), `RadiusArrival`, `RadiusArrivalAt`,
  `RadiusArrivalDir`, `ViaArrival`, `ViaArrivalStart`, `ArcOnto`,
  `ArcOntoStart`; and, by the `start(p)` ruling below, `Open` and
  `Angle` themselves. The lattice is `Point` (plain point or leg end),
  `Directed` (absolute or relative), and Closed.
- **Refusals retired** because their order can no longer be
  written: `ArcLegOnOpenFillet`, `ArcLegOnBoundArrival` (the interim
  refusal of an arc leg from a binder-bound arrival point) and
  `FarEndAnchorWithoutFillet`. `AnchorOutsideTrimmedExtent` stays
  where the anchor is in the step's own data.
- **The seam fillet does not retrim** (Ev, same day): no later step
  moves an earlier piece. `fillet(from, r, Line::along(Start))`
  draws RunIn, its arc and a RunOut, its own straight from its
  tangent point along the entry's line to the entry point, which
  stays a vertex with a constructed tangent joint. An arc first side
  is therefore fine, and `SeamRetrimsArcFirstSide` retires. Whether
  the lowering merges the collinear straights at that vertex is not
  ruled. In a ring the last copy, where `along(Next)` is
  `along(Start)`, draws one piece more than the others.
- **§4 item 3 is stated as information flow**: no step changes
  another step's meaning (a step reads only the state, its own data
  and named values, and no later step moves what it drew), in place
  of "every authored point lies on the final path". `along`'s point
  means a line; a point that must be a vertex is written with
  `ends_at`. Each side's carrier is still fixed by authored data.
- **Dropped**: the two-point line arrival `.at(p).line_to(q)` and its
  `Start` forms; `ends_at(q, toward(q − p))` draws the same line.
- **Pieces**: `along(p, dir)` draws RunIn and Arc; `ends_at`, the
  arc arrivals and the seam fillet draw RunIn, Arc and RunOut, all
  at the fillet's own step. The far-end side moves from the following
  step's `Leg` to the fillet's `RunOut`.
- **No migration**: saved documents get none (LQ7a's clean break),
  and goldens re-bless.

The same day Ev ruled on what else a step may read:

- **The state is what is known so far about position, the incoming bearing
  and the outgoing bearing** (§2). The incoming bearing is known at
  a leg end and absent at a plain point; the outgoing bearing is
  unbound, absolute or relative (recorded by the later ruling
  below, which supersedes the first spelling "continued or
  written"). The joint (smooth, reversed or corner) is part of the
  outgoing bearing's value, not a further fact.
- **Junction and seam levers use the current step's own leg only**
  (§4 item 1): the check runs at the step that draws the leg leaving
  the corner, levered by that leg's arm; no incoming arm is stored
  and nothing is deferred. The seam checks lever by the arriving leg
  only, never the first leg.
- **The run line is a representation of the direction value only**
  (§2): the inherited direction from a straight run is held as that
  run's line, opaque, "a higher-precision way of writing a
  direction", so it cannot drift.
- **A step states what it wants; anything already known is checked
  against it, never re-authored** (§2). `line_to(q)` is the checked
  straight leg from any Directed tip, absolute or relative, and is
  no longer ill-typed after an absolute bearing.
- **The entry is one value, `start(p)`** (§2 Binders): it replaces
  `Open`, `.at(p)` and `.to(dp)` and yields a plain point. The entry's
  bearing is written by the director after it
  (`start(p).angle(θ)`); a pose or a curve end splits at the call site
  (`start(pose.point).angle(pose.dir)`). `Open` and `Angle` leave the
  lattice: five tip shapes plus Closed (§5).
- **The outgoing bearing's mode is what it depends on** (§2, §5):
  `Unbound`, `Absolute` (`.angle`, `.toward`, the entry's director)
  or `Relative` (`.tangent()`, `.cusp()`, `.turn(δ)`). This replaces "continued or written":
  `.turn` is relative. The joint (smooth, reversed, corner) is a
  value of the bearing, not a mode or a type; it affects no
  admissibility, only the junction check at the next leg. `.tangent()`
  is not `.turn(0)`: a smooth joint is declared by the verb, never
  inferred from a zero turn, and `turn(0)` still refuses with
  `.tangent()` as its recourse. Five shapes: plain point, the
  start's absolute bearing, leg end, absolute bearing at a leg end,
  relative bearing.
- **An `along` fillet ends at an ordinary leg end** (Ev, same day,
  for uniformity; it supersedes the earlier same-day readings of the
  `along` end as a relative, then an absolute, bearing with a smooth
  joint): at its tangent point T the position is known, the incoming
  bearing is `dir` (the arc's end tangent, the line's direction by
  construction), and the outgoing bearing is unbound. Every step that
  draws ends at a leg end, except the step that closes the loop. To
  carry on along the arrival line the next step is `.tangent()`;
  `.angle`/`.toward`/`.turn` there make a corner at T, junction-checked
  as any corner. "Relative" means exactly `.tangent()`, `.cusp()` and
  `.turn(δ)`. The rounded ring's first fillet therefore stands outside
  its run (§2 Composition).
- **Carrier continuation is a whole-loop reading** (§5): which drawn
  pieces continue one carrier is computed after the close, not
  carried by the walk.
- **The arc exclusions become checked rows**, so "checked, never
  re-authored" holds for every leg. At a Directed tip, `arc_to` in
  the `Bulge`/`Via`/`Center` modes, `arc_onto`, and a fillet's fused
  incoming in those modes are admitted. The departure their data
  derive is checked against the bound bearing, levered by the arc's
  own arm, and refuses `DepartureOffDirection` past ε_input. The
  exclusions that refused those legs at a Directed tip because the
  departure would be authored twice (`Center@Directed`, and
  `arc_onto` from a Directed tip) retire. A second director on a
  Directed tip stays ill-typed: a director draws no piece, so its
  check would have no arm at its own step.
- **"Directed point" retires as a term** (Ev, same day): the value
  of a position plus a direction (`Start`, `Next`, `Line::along`'s
  argument, a curve's `c.start()`/`c.end()`) is a **pose**, and the
  tip shape with position and incoming bearing known and outgoing
  bearing unbound is a **leg end**; the Point shapes are the plain
  point and the leg end. The `Directed` state keeps its name. Dated
  passages above keep the old term, marked "[now: …]" where it
  would mislead.
- **"Heading-taking" becomes "bearing-taking"** (same day): a leg
  that departs along a bound outgoing bearing is bearing-taking, and
  its counterpart, a leg whose data fix its own departure, stays
  self-aiming. `Heading { piece }` (§1b), a piece's direction, keeps
  its name.

### §4: the BOOL record (#433 and the BOOL-8 to BOOL-12 units)

*This is the record, with rationale, of the rulings behind §4
item 4, the checked `line_to` and the declared seam (#433 and the
BOOL-8 to BOOL-12 units, 2026-09). §4 items 1–4, §2 and §3 are the
current rules; where the record's wording differs from them, they
govern.*

**RULED (#433 — Ev, in-chat, 2026-09-01, with a second-round
extension): the lattice and `validate` AGREE.** A straight run
subdivided at an interior vertex is well formed as DATA
(`validate`, unchanged: it is what STEP import and raw authored
loops routinely produce, and an UNDECLARED one claims nothing) and
it is expressible STRUCTURALLY in the algebra — `.tangent().line(len)`,
chained, mints declared tangent joints on the one carrier the binding
bits already determine (§4 item 4; the §3 row). The algebra
DECLARES those joints, so a lattice-authored subdivided run reaches
the gate with its zero-turn joints named; the raw-authored one still reaches it undeclared, and
both are accepted — that is what "the two doors agree" means here. The two doors were never measuring different things about
this shape; the authoring door was simply missing its spelling. An
AUTHORED direction landing in the tangent band still refuses,
recourse as in item 1: a target that happens to be collinear is a
value coincidence, and the ladder never reads intent off a margin.

Per the ruling's second-round extension, `arc_continue` was NOT kept
as the §2c axiom's exception: it is REMOVED (BOOL-10, landed). It
consulted the incoming leg's carrier and branched on what the previous
leg was — the one thing the axiom calls unrepresentable — and its need
(an authored station on an arc: the half-disc equator a revolve's
poles anchor on) is met by the spelling the lattice already had,
`arc_to(Bulge{..}).tangent().arc_to(End { p })`: adjacent same-carrier
arcs as DECLARED TANGENT JOINTS (the sixth round), the second arc
derived from the inherited tangent and the authored target, which
reproduces the retired verb's vertex table bit for bit (the axis vertex
is the authored point exactly; the derived bulge is the one the
tangent-chord derivation gives either way) with the one difference that
the joint is declared. A declared-split form of the arc leg was built
and dropped on Ev's ruling of 2026-09-13 — it bought convenience and
one or two ulp at the cost of a wire break and three types; it stays in
history at the PR's pre-strip head. With the removal the seal the §2c
axiom rests on became real rather than assumed: no signature in the
sealed verb module admits a `Core`, a previous leg or an incoming
carrier, the module header carries the inventory, and a `compile_fail`
doctest pins the leg end's shape (`DirectedPoint` in code). The only line a kernel can
still see is the run line, which is the direction value's
representation (§2); nothing else about the chain is carried. Companion: `RawLoop` is not an authoring door —
the vertex table is the materialized form intensional recipes
evaluate into. The units: this half is **BOOL-8**, the
`arc_continue` retirement **BOOL-10**, the declared point-target
continuation and its closer **BOOL-11**, the raw-door demotion
**BOOL-9** (resequenced behind BOOL-11), the seam's declared arrival
**BOOL-12**.

**CLOSED: both lattice halves, the seam, the retirement, and the raw
door.** The interior continuation (BOOL-8), the declared point-target
form with its structural closer (BOOL-11), the declared arrival that
admits a declared-tangent-joint or G1 seam (BOOL-12, §6's revised PQ4),
the `arc_continue` retirement (BOOL-10), and the raw-door demotion
(BOOL-9). The last of those executes the companion sentence
above: `ProfileLoop`'s vertex table has one private constructor and
three doors onto it — the lattice's emission layer,
`ProfileLoop::map_scalar` (a table that already exists, read at another
scalar; it has no production caller, every crossing in the tree having
moved onto the validated form, and it stands on the scalar-lift
convention a library crate owes an outside caller), and, declared `pub`
only under `test`/`test-support`, the fixture door `RawLoop`.
`crates/profile/src/lib.rs`'s docs on the type are the ONE home for
that list, including the two anticipated doors that turned out not to
exist; everything else points there rather than restating it.

`validate` is unchanged and stays the data checker for materialized
loops. The disagreement this record holds was never one rule with two
answers: the lattice checks AUTHORING (a declaration against the data
being authored, before any table exists) and `validate` checks the
MATERIALIZED TABLE (author unknown; a table carries no tangency, and
validation decides its joints from their carriers). `validate.rs`'s
module header says so.

**The seam, measured here and RULED (third round, Ev, in-chat,
2026-09-01) — and LANDED (BOOL-11).** The interior continuation as
BOOL-8 shipped it spells INTERIOR subdivisions only, and a straight run
crossing the SEAM was unauthorable in either rotation: with the seam at
a corner the closer departs the run's subdivision vertex (a tangent
DEPARTURE), and with the seam at that subdivision vertex the
seam's own junction is the straight one, which PQ4 (§6, no mid-carrier
seam) refuses by construction. What forced the choice is the strict
corner/subdivision ALTERNATION that one subdivision per side produces:
the seam junction and the junction the closer departs are then always
adjacent and always of different kinds, so no rotation puts a corner at
both. The lift layer carried a name for this wall from the day it was
written until BOOL-9 retired it:
`LiftRefusal::DeclaredJointBeforeClosingLine` (`crates/profile/src/lift.rs`),
whose message said a run's "leaving segment closes the loop straight;
`.tangent().line(len)` cannot close" — the straight wall exactly. It is
gone, and on the same premise as the ruling below: the closing straight
leg off a declared joint IS `.tangent().line_to(Start)`, whose
`.tangent()` declares the joint and which does close. Its all-declared sibling
`AllJointsDeclared` went with it, for the entry's half of the same
premise — `.at(p)` declares nothing, but the closing TARGET does. (An
earlier draft cited `SameCarrierClose` here. That variant is about ARC
runs reaching the seam — the lift's declared-joint re-spelling of a
cocircular run is mid-chain only — so it names a different wall; the identical mis-citation was dropped from the lily demo's
comment in the same unit, and this is its retained sibling.)

The ruling: the straight continuation gains a DECLARED POINT-TARGET
form — the leg declared to land on a NAMED point, with the kernel
CHECKING that the target lies on the inherited ray and
refusing when it does not (a declared structural fact, verified, never
inferred from a value coincidence). The target is ANY authored point,
and the structural CLOSER — `Start` as the target — is the special case
that ends the seam wall. Axiom-clean: it consults the directed point's [now: leg end's]
binding bits, the authored target, and, for the closer, `Start`, a
value the program names (§5). PQ4 stands unchanged;
the closer makes a seam at a CORNER sufficient for an
all-sides-subdivided outline.

**Spelled `.tangent().line_to(target)` (§3's row).** The f64 question the
third round left open — exact-or-refuse versus a banded check — was
ruled in the fourth round: BANDED, as ever, because the DECLARATION is
what legalizes the band. With the intent authored, comparing the target
against the ray is authored-data CONSISTENCY (the arc verbs' class),
not the value inference the ladder refuses, which reads intent OFF a
coincidence nobody declared. The unit's three decisions, recorded here
for the record they belong to:

- **Which ε: the run's own linear band, whose refusing edge is
  ε_input.** The two candidates were not really alternatives. ε_input
  IS K·ε (D4's two-tolerance principle — a role name, not a third
  dial), and K·ε is the escalation band's upper edge, so "use ε_input"
  and "use the run band" name the same threshold; what differs is
  whether the comparison goes through the predicate funnel. It does.
  Below ε_precision the target and the ray are the same place at the
  precision anything here represents, and the declaration is
  consistent; above ε_input they are definitely different places, and
  the authored data contradicts itself; between them nothing is
  decidable and the band ESCALATES. A bare comparison against K·ε would
  have swallowed that middle and decided where the numbers cannot,
  which is the one thing escalate-never-guess forbids. ε_input is the
  right edge to refuse at for the reason the role exists: the question
  is about authored INPUT — does the point the author wrote agree with
  the intent the author declared — not about what the kernel can build.
- **The lever: none, and that is the dimension-honest answer.** The
  miss is `(target − at) · n̂` with `n̂ ⟂ û` a unit direction — already
  the target's own displacement from the ray, in metres, and already
  the point deviation the tolerance is defined about. §4 item 1 levers
  ITS margin (sin φ · arm) because its datum is an ANGLE, which means
  nothing until an arm says what it displaces; here the datum is a
  POINT. Levering anyway would mean dividing the length by the leg to
  make an angle and multiplying it back — bits lost, and a threshold
  that would drift with how far along the ray the author put the point.
- **The D2 row: 1 (reachable by input, invalid) — typed error.** Row 0
  was asked first and answered NO out loud: whether a runtime `Point2`
  lies on a runtime ray is a value fact, and making it unrepresentable
  needs the type system to carry the geometry. Row 3 (poison) would be
  wrong — an off-ray target is not a domain degeneracy, it is
  well-formed input that disagrees with itself.

Two smaller decisions came with it, both recorded because they are
contracts rather than implementation. The emitted vertex is the
AUTHORED TARGET, never its projection onto the ray: item 3 says no
step moves a point another step wrote, and projecting would also leave
the closer's endpoint a hair off the entry vertex, which is the one
place a hair is not allowed. And the CLOSER mints no vertex at all —
`Start` is the entry, which the loop already carries.

**What the closer did NOT move, measured.** It ends the DEPARTURE half
of the wall and leaves PQ4's half exactly where it was, and the two are
now separable at the refusal rather than only through the fixture that
provoked them — and separable by TYPE, not by a payload tag. A tangent
DEPARTURE on a closing leg refuses `JunctionTurnWithinTolerance`, exactly as any
other departure does; a tangent SEAM refuses `SeamTurnWithinTolerance`, a refusal
only a seam can produce.

That is a correction to how this first landed (ruled 2026-09-01). The
first version gave one refusal a `site: Departure | Seam` payload, which
kept a close-only second name for a departure — and a tangent departure
on a closing leg is geometrically identical to one mid-chain, with an
identical recourse now that the declared closer exists (spell it
structurally). A second name for the same fact is uniformity debt
against this document's own rule that `Start` goes through ORDINARY
verbs, and it predated the program: it is the original lattice's
`line_close: bool`, from when the recourses really did differ. Two types
also beat a tag on the merits — a tag must be read and a `{ .. }`
pattern can ignore it, whereas types cannot be confused by a caller, and
each refusal now carries only the payload its own recourse needs. Re-running BOOL-8's exhaustive hunt with the declared closer in
the alphabet (64 rings — both lily section widths, both ends of the
shoulder parameter, every starting vertex, both directions) closes 32
of them where the undeclared closer still closes zero. Every closure is
a spelling whose SEAM is a corner, which is the ruling's "sufficient"
made a measurement.

The same run also measures what remains, and it is a fact about lily
rather than about the closer. The spellings that close sit at OPPOSITE
PARITY in the two sections a leaf plan carries: in the kite
(`shoulder = 0`) the corners are the TIPS — starts 0, 2, 4, 6 — and in
the rectangle (`shoulder = 1`) they are the SHOULDERS — starts 1, 3, 5,
7. The two sets are disjoint, and not by accident: the kite's corner
set IS its tips and the rectangle's IS its shoulders, which are
disjoint points of the outline whatever vertex budget is spent. A loft
matches segment j of every section to segment j of every other, so all
of a plan's sections must be authored at ONE rotation — and a plan
carrying both a `shoulder = 1` base and a `shoulder = 0` belly has no
rotation that gives every section a corner at its seam. So the lily
demo does NOT migrate here: its remaining wall is PQ4's, reached by the
one section whose seam is forced onto a subdivision vertex.

**That question was asked and RULED, and the other half of the wall is
gone too (fifth round, Ev, in-chat, 2026-09-01; landed by BOOL-12).**
A DECLARED subdivision vertex IS an admissible seam — the loop cut where
the author said the carrier continues — and so is a DECLARED G1 joint.
PQ4's revised entry in §6 carries the rule, and its record (*§6 PQ4:
rationale and record*, below) the loop-start reading of its two named
consumers and the uniformity argument; what belongs here is the
mechanism and its three decisions.

**The declaration rides the TARGET**, not the verb, because the seam is
the one junction whose ARRIVING leg is the later-authored one. Every
other declaration in this document rides the departing leg, and at the
seam there is no departing leg to ride: the entry's first side is
authored at the front, where §2's entry rule makes the seam's content
ill-typed. So `Start` gains ONE declaring sibling —
`Start.arrives_tangent()`, because every zero-turn joint is a declared
tangent joint and there is nothing else to say there — and the closing
verbs are the ordinary ones, unchanged, each still one
`transition_table!` row. Admissibility is still the §2c matrix
discipline, and the matrix over the CLOSERS is FULL: `line_to`
(from a Point and from any Directed tip), `arc_onto`,
`arc_to` in every endpoint-full mode (`End` among them) and the
closing `Center` and `Via` arrivals all take
it, because the token classifies the JOINT and not the shape of the leg
reaching it. Where the leg's data fix its end direction the kernel
checks the declaration; where the target carries it (`arc_onto`, the
`Via` arrival) the token, as `StartArrivesTangent`, supplies the
direction and the joint is constructed
(§2's Closure).

**The two declarations on a closing leg are INDEPENDENT.** `.tangent()`
declares the DEPARTURE (this leg continues its run, and the joint at
the tip is a declared tangent joint); the target declares the seam's own
joint. A closing leg departing a corner and arriving zero-turn declares
only the second; one that does both declares both; one that turns at
each end declares neither and is the plain `line_to(Start)` it always
was. Folding the arrival into the departure declaration would have
made the middle case unspellable.

- **Which ε: the run's own linear band, refusing edge ε_input**, for the
  reason `.tangent().line_to`'s target check uses it — the question is about
  authored INPUT, whether the direction the author's points produce
  agrees with the intent the author declared. Zero accepts, the band
  ESCALATES, past ε_input refuses typed.
- **The LEVER: the arriving leg's own arm, and here there IS one.** The
  datum is `sin` of the turn between the arriving direction and the
  entry's outgoing one — dimensionless, and comparing it against a
  length tolerance is a category error. §4 item 1 levers its turn margin
  for exactly this reason, and this is the same junction at the same
  vertex, so it uses the same lever: the arriving leg's own arm and
  nothing else (the first leg's arm is not read), the emitted leg's
  length for a straight closer, `radius.min(chord)` for an arc one.
  The undeclared seam check that refuses `SeamTurnWithinTolerance`
  levers by the same arm. The product is,
  TO FIRST ORDER, the lateral displacement the misalignment opens at the
  seam — for an arc leg the exact figure is `s·sin φ + s²/2R`, and the
  lever takes the leading term exactly as §4 item 1 does — which is the
  point deviation the tolerance is defined about, so the threshold is on
  the DISPLACEMENT and does not drift with leg length. This is the
  mirror of `.tangent().line_to`'s decision to lever NOTHING: there the datum
  was already a length, and levering it would have invented an angle.
- **The D2 row: 1 (reachable by input, invalid) — typed error.** Row 0
  again answers NO out loud: whether two runtime directions are parallel
  is a value fact. Row 3 (poison) would be wrong — a misaligned arrival
  is well-formed input disagreeing with itself, not a domain degeneracy.

**The token classifies the JOINT, the seam check consults NOTHING about
the carriers, and there is ONE token** (RULED — Ev, in-chat,
2026-09-02, superseding the two-token reading of the day before). The
only entry-side datum the check reads is `Start`'s own direction —
exactly what the interior junction check reads of a leg end. It
never asks whether the two sides ride the same carrier: identity is a
fact about CARRIERS, tangency a fact about DIRECTIONS, and where the
directions agree the joint is tangent whatever the carriers do. So
`Start.arrives_tangent()` is the whole arrival vocabulary, every closing
verb takes it, and a declared zero-turn seam onto ONE carrier is a
tangent joint rather than a contradiction.

Two refusals retired with that reading and are recorded here because
older logs name them: `SameCarrierJunction` (the lattice's
declared-tangency-onto-identity refusal, and BOOL-11's addendum arm at
the collinear tangent-arc close) and `validate`'s
`TangencyContradicted { same_carrier: true }`. What stays is the
UNDECLARED case at authoring — `JunctionTurnWithinTolerance` mid-chain, `SeamTurnWithinTolerance`
at the seam — because the rule there is "constructed", not "anything
goes". A materialized loop's tangency no constructor made is not refused:
validation decides it from the carriers and records it (D1's profile
tangency).

One gate was REPLACED rather than removed. `tangent_arc_geom` used to
refuse a collinear target under a declared departure as carrier
identity; the collinear FORWARD case is now legal (the arc degenerates
to the straight segment the declaration asks for), and what survives is
a geometry question about the chain's own leg: behind the tip the
tangent-chord angle is π and the bulge unbounded, so that refuses
`DegenerateArcChord`.

Three more contracts came with the arrival. A declared arrival that
REVERSES the entry's outgoing direction has a near-zero turn too, and it
is a CUSP: it refuses `JunctionCusp`, the name it carries at every other
junction — one fact, one refusal. A closing leg whose ARM is not
definitely positive carries no question at all — the levered turn and
the levered alignment both read Zero, so any arriving direction would
satisfy the declaration — and refuses `SeamArrivalLeverTooShort`, which
is the degeneracy `junction_check` already refuses at its own site. And
a declared arrival puts joint 0 among the loop's constructed joints,
where the verify layer re-checks it.

**Every seam ARRIVAL is classified as a seam.** `line_to(Start)` already
passed `junction_check`'s seam flag; the two ARC closers did not, so a
stadium closed with a tangent arc to plain `Start` refused
`JunctionTurnWithinTolerance` — a departure's name for the loop's own junction,
measured before this unit built anything. The flag is the only thing
that says "this junction is the seam", and a seam arrival has a recourse
no departure has (the entry cannot carry `.tangent()`), so naming it as
a departure sent the reader to a spelling the seam does not have. Both
arc closers pass `true` now.

**The band's guarantee is PER RUN, because the ray does not drift.**
A run is the chain of straight legs since the direction was last authored.
Every `.tangent().line_to(p)` in it asks its departing point
`lands_on_ray` (§2), which reads the line bound at the run's first vertex. So n accepted
misses are n misses of one line and never a sum: every vertex of a
declared straight run lies within the band of that line, and n appears
nowhere. `validate` certifies nothing about runs; it reads the
materialized joints by their turn at its own lever, as ruled. The fillet
and junction readers read the point's position and tangent: their questions are about the leg ending at that vertex.

**The ε_input story of the new arms** (D4 consequence (iv): for every
arm added to a decision, name which ε_input story it belongs to, or say
why it belongs to none). The definite arm,
`ContinuationTargetOffRay`, belongs to the AUTHORED-DATA story: the
target and the ray are definitely different places, and the recourse is
to move the target onto the ray. It names no tolerance: a refusal does
not advise loosening ε, and a definite arm names no ε lever at all
(`docs/DESIGN.md` D4 ¶1 (i), `[tolerance.recourse]`). Its in-band
sibling, the escalation on `path_continuation_target_offset`, tells the
same story with the same recourse. Distance is what refuses here, not
closeness, so it does not inherit the tangency refusals' template
either.

The in-band arm belongs to NO existing story, and this is the "or say
why" branch. The shared sub-ε_input recourse is "declare the
coincidence, move the geometry, or lower the tolerance" — and at this
site the first lever is meaningless, because the DECLARATION IS
ALREADY WRITTEN: there is nothing left to declare that `.tangent()` has not
already said. So the escalation at `path_continuation_target_offset`
composes its own message from the margin payload, with its own two
levers (move the target, or widen ε_input), instead of the shared tail.
The same correction was owed to `path_leg_length`, which had been
reporting an authored extent under the prefix "path junction
classification" — it is not a junction, and neither is this.

### §6 PQ4: rationale and record

**Why the seam has a spelling the interior does not, and why that
is not a leak of the `Start`-goes-through-ordinary-verbs rule.**
Every declaration that elsewhere rides the DEPARTING leg —
`.tangent()`, for a G1 junction and a straight continuation alike —
has no departing leg to ride at the seam:
the entry's first side is authored FIRST, at the front, where the
seam's content is ill-typed by §2's entry rule (neither adjacent
carrier is bound there). The seam is the one junction whose
arriving leg is the later-authored one, so an arrival-side
declaration has no interior counterpart to be uniform WITH. The
verbs are the ordinary ones; what is new is a target value, which
is the same mechanism `Start` itself has always been.

**The loop-start reading the ruling required before the build**
(BOOL-12, reported before implementation). PQ4's recorded
rationale named two consumers. Neither distinguishes a seam vertex
from an interior subdivision vertex, and neither carries the
one-authored-side-one-carrier premise:

- **Germ matching** (`crates/topo/src/boolean/mod.rs`'s `HalfGerm`,
  matched in `boolean/join.rs`) keys a null-edge half by its
  `(A-face, B-face)` pair and its 3-D direction — "never by slot
  position or dynamic face lookups", as its own doc says. It never
  sees a profile loop, a side, a carrier or a vertex index, so it
  cannot tell the two vertices apart. Its real premise is one
  A-face and one B-face per germ line, i.e. MAXIMAL-FACED operands,
  which a different gate enforces.
- **That gate**, `gate_maximal_faces` in `boolean/reduce.rs`, walks
  EDGES: two distinct parent faces with the same surface key and a
  planar surface refuse `NonMaximalFaces`, and otherwise the planes
  are compared with `declared: false`. Edge-keyed; no loop, no
  vertex index, no seam.
- **The merge ladder** (`crates/topo/src/merge_faces.rs`) merges
  adjacent faces on the same surface KEY, the same `GeomSource`, or
  a declared pair verified by `oriented_plane_eq`. The numeric rung
  is retired: coincidence is never inferred from values. Face-
  adjacency keyed, seam-blind.
- **The loop start is an ORIGIN OF INDEXING downstream and nothing
  else.** `sweep/src/loft.rs` raises a strut for every vertex
  `j in 0..n` and re-describes every one of them identically in its
  phase 6; `profile/src/validate.rs`'s `judge_joints` walks joints
  with `prev = (joint + n − 1) % n`. Both `loft.rs` and
  `extrude.rs` DO carry an `if j == 0` arm, and it is worth being
  exact about it: each remembers the first wall's top half-edge
  (`first_top`) so the ring can be closed back onto it at the end.
  That is ring-wrap bookkeeping — the wall built at `j = 0` is
  identical in kind to every other, its strut is described by the
  same code, and nothing branches on the profile's seam. The
  adjacency a seam subdivision creates is walls `n−1 / 0` — the
  same modular adjacency an interior subdivision creates at
  `j / j+1`.
- **BOOL-8 already crossed whatever there was to cross**, in the
  interior: since the `line(len)` ruling the algebra has emitted
  loops whose consecutive segments share a carrier, so every
  downstream consequence of a subdivided side already exists. The
  seam adds no new KIND of adjacency, only the same one at the index
  pair the ring wraps at.

A forward observation from that reading, filed as issue 1568 and
not acted on here: a subdivided side lowers to two coplanar walls,
which the merge ladder will merge only on a structural or declared
rung, so whether the sweep lowering gives them one surface key or
one `GeomSource` is a live question BOOL-8's ruling opened. It is
seam-independent and belongs to sweep/topo.

**The token classifies the JOINT, and there is ONE of them** (RULED —
Ev, in-chat, 2026-09-02, closing the question this entry put and
superseding the two-token reading of the day before). Every zero-turn
joint is a declared tangent joint, so `Start.arrives_tangent()` is the
whole arrival vocabulary and every closing verb takes it: what is
declared is the JOINT, not the shape of the leg reaching it, so a
STRAIGHT leg declares a tangent seam exactly as a closing ARC does. The
seam is a joint like any other — mid-side or not is not a property the
kernel asks about.

**And nothing at the seam consults the carriers.** The only entry-side
datum the check reads is `Start`'s own direction — exactly what the
interior junction check reads of a leg end. It does not ask
whether the two sides ride one carrier, because identity is a fact about
CARRIERS and tangency a fact about DIRECTIONS. Two readings of this
entry are withdrawn by that: the "subdivision vs G1" split, and the
sentence "a straight leg's arrival direction IS its own direction",
which conflated the leg's shape with the joint's class. So is the pair
of authoring-layer refusals the first of those produced — a straight
arrival onto an arc first side, and a cocircular declared tangent
arrival — both of which are now simply declared tangent joints and
validate.

A straight run continued through `.tangent()` (`.tangent().line(len)`,
`.tangent().line_to(p)`) declares the zero-turn joints it mints
for the same reason: the departure IS the
incoming ray, so the joint is tangent by construction, and declaration
by construction is what `.tangent()` is. §4 item 4 carries the rule and the history of
the reading it replaced.
