# PATHS: the path authoring algebra

Ratified on PR 124; the one fillet verb and the rule on what a step may
read are PR 8631's. The code is `crates/profile/src/path/`. What is
stored, validated and replayed is `crates/profile/README.md`'s. The
rulings behind the rules are in the ledger
(`docs/doc-ledger/paths-design-appendix-a.md`).

***Not yet:* this page is ahead of the code.** What is ruled here and
not built:

| Rule | What the code does today | Tracker row |
|---|---|---|
| the walk carries three things (§2), with the one `fillet(from, r, to)`, `start(p)` as the only entry and the shapes of §5 | an entry side that is a filleted arc is `Open.arc_fillet(…)`, whose arc names the entry point; four fillet verbs with separate arrival steps, states that hold a piece owed to a later step. A seam fillet retrims the first piece, which may not be an arc | `work/repeat/the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to.md` |
| the chain reads each joint off its two drawn pieces, outside the steps (§2, §4) | the walk remembers the last piece's arm for it, where a step can read it | `work/repeat/the-tip-is-five-shapes-and-the-walk-holds-nothing-else.md` |
| every joint has a spelling (§4) | a straight leg to a point, after a much shorter piece, may be refused both bare and after `.tangent()` | `work/profile/a-long-line-after-a-short-leg-refuses-both-as-a-corner-and-as-a-continuation.md` |
| closing is ending at the entry, and the document reads the entry like any other part (§1b, §2) | the document stores `Start` as a target of its own. The seam fillet is `Line::along(Start)` | `work/selfref/a-profile-program-refers-to-its-entry-and-its-own-copy.md` |
| a run of steps, and the two rings | a block repeats whole loops only | `work/repeat/a-chain-repeats-a-run-of-its-steps-with-each.md`, `work/repeat/a-ring-closes-each-k-from-its-start-point.md` |
| `circle(c, r)` is one full turn at one vertex (§2a) | it draws two half turns, with vertices at ±x | `work/profile/lower-profiles-to-carrier-and-interval-not-vertex-and-bulge.md` |
| a path in space (§2, "The open end") | a path is flat | `work/pydoor/a-documents-path-stays-in-one-plane.md` |
| spline legs | none | `work/splinewall/a-profile-segment-is-a-rational-spline-and-the-nurbs-legs-lower-to-it.md` |

## 1. What this is

A profile's loop is written as a chain of steps, `start(p)` and then one
verb after another. The chain is typed so that:

- **an accidental tangency cannot be built.** A joint within tolerance
  of tangent is either declared, or refused;
- **an intended tangency is exact**, because a verb constructs it;
- **no step changes what another step means.**

The chain is the profile's definition, and its segments are derived from
it. Nothing here solves a constraint: every step is a closed form of the
numbers it reads. Some of those may be solved for before the steps run
(DESIGN `[sketches]`), and no step knows which.

## 2. The core

### The state

**Between two steps the walk holds three things and nothing else: the
tip's position, the bearing it arrived along, and the bearing it will
leave along.** The position is always known.

| Tip | Arrived along | Leaves along | How it comes about |
|---|---|---|---|
| **plain point** | nothing | not yet known | `start(p)` |
| **leg end** | the last piece's end tangent | not yet known | every step that draws |
| **`Directed`**, absolute | either | a written direction | `.angle`, `.toward` |
| **`Directed`**, relative | the last piece's end tangent | a direction fixed from it | `.tangent()`, `.cusp()`, `.turn(δ)` |
| **closed** | | | a step that ends at the loop's entry |

A `Point` is either of the first two. The outgoing bearing carries its
joint as part of its value: smooth, reversed or a corner. Only the
junction check (§4) reads that.

**The junction check is outside the steps.** A joint is a relation between
two pieces, so the chain judges it, once both are drawn. Today's means:
the check is a function of the two pieces and the declaration, it returns
a refusal or nothing, and no step's function can call it or see a piece
(§2c). So what it reads cannot reach a step.

From the first rule:

- **A step reads the state, its own written data, and values the program
  names** (the entry, a named definition, a member of a family), and nothing
  about the chain besides. What drew a leg end cannot be known, so no
  verb branches on it. The type of the kernel function behind each verb
  holds this.
- **Every step draws all of its pieces itself.** A piece owed to a later
  step would be a fourth thing to remember, so an order of steps that
  needs one cannot be written. That is why a fillet names both its sides
  in one step.
- **The outgoing bearing is set once.** A second director is ill-typed,
  because a director draws nothing and so has no arm to be checked at. A
  step that draws, and whose data say again what is known, is *checked*
  against it.

A straight run's inherited direction is held as the run's line. That is
a more precise way to write the direction. A `line_to` may miss its ray
by up to ε and be accepted (below), and `n` of them in a row all miss
the one line, so a run cannot drift.

### Directors

| Step | From | Binds |
|---|---|---|
| `.angle(θ)` | a Point | the angle θ from the profile's +x |
| `.toward(dx, dy)` | a Point | that ray, stored exactly (§2a) |
| `.tangent()` | a leg end | the incoming bearing. The joint is smooth, and declared |
| `.cusp()` | a leg end | its reverse. The joint is a cusp, and declared |
| `.turn(δ)` | a leg end | the incoming bearing turned by δ. The joint is a corner |

`.angle` and `.toward` at a leg end make a corner too.

**A smooth joint is said, and never inferred from a turn that happens to
be 0.** So `.turn(0)` refuses and offers `.tangent()`, and a parameter
sweeping through 0 never changes the loop's structure.

A pose is a point and a direction. The entry takes them in two steps:
`start(pose.point).angle(pose.dir)`.

### Legs

**A leg either takes its departure from the tip, or its own data fix
it.**

- **Bearing-taking**: `line(len)`, `line_to` a written `x` or `y`, and
  `arc_to` with `Sweep`, `ArcLen` or `End`. They need a `Directed` tip.
  - `line_to(AtX(x))` and `line_to(AtY(y))` run to where the bearing
    meets the coordinate. The end keeps the coordinate as it was
    written, so the next leg leaves from that number. One that the
    bearing meets behind the tip, or outside the session box, or not at
    all, is refused `CoordinateUnreached`, and one that the tip stands on
    `CoordinateAtDeparture`.
- **Self-aiming**: `line_to(q)`, `arc_onto`, `ellipse_to`, and `arc_to`
  with `Bulge`, `Via` or `Center`. From a Point they bind the outgoing bearing. From a
  `Directed` tip the departure they derive is checked against it:
  - `line_to(q)` checks that `q` lies on the bound ray, by its distance
    from it, and refuses `ContinuationTargetOffRay`. The vertex is the
    written `q`, never its projection.
  - An arc checks its start tangent against a written direction, as an
    angle levered by the arc's own arm, and refuses
    `DepartureOffDirection`, or `JunctionCusp` where it leaves in
    reverse. After `.tangent()` or `.cusp()` there is nothing for the
    step to check: the two directions are the joint's, and the junction
    check judges them (§4).

**`ArcData` is the family of arc specs**, and which are admitted at a
tip follows from the split above:

| Mode | Fixes | Kind |
|---|---|---|
| `Bulge { p, b }`, `Via { q, p }`, `Center { c, winding, p }` | the endpoint and the shape | self-aiming |
| `Sweep { r, side, angle }`, `ArcLen { r, side, len }` | the shape. The endpoint is derived | bearing-taking |
| `End { p }` | the endpoint. The shape is the one arc that leaves along the bound bearing | bearing-taking |
| `Radius { r, side }` | the carrier only. A fillet's alone: its incoming side, or its round | bearing-taking |

**An ellipse's arc is a leg of its own, `ellipse_to(Stretched { c,
along, factor, winding, p })`**: the circle about `c` through the tip,
stretched by `factor` along the direction `along`, ending at `p`. It is
`Center`'s arc in the plane with the stretch undone, so it is self-aiming
as `Center` is, and like `Center`'s its data say one number twice: `p`
must lie on the ellipse, and is checked and never moved. *Not yet*: a
`p` that passes, up to ε off, can still be refused by validation where
the next leg leaves the arc at a shallow angle
([the row](../work/ovoid/an-end-that-ellipse-to-accepts-is-refused-at-a-shallow-corner.md)).
A bound direction checks its start tangent as it does an arc's, the ellipse arc's
own arm being its arm at that end (`crates/profile/README.md`, "The
profile loop"), so
`.tangent().ellipse_to(…)` is a smooth joint into it. It is no mode of
`ArcData`, because `ArcData` is what a fillet's side may be, and an
ellipse is neither a line nor a circle. A whole ellipse is `ellipse`
(§2a).

A pair that is not admitted is a missing `impl`, so it cannot be
written. In a stored program the same pair is an inadmissible
transition.

**A spline leg is bearing-taking, and a control point that a junction
owns is implied by it and never written.** It has two doors:

- `nurbs_in_place(len1, ctrl, weights, knots)` writes the curve where it
  is. `P0` is the tip, and `P1` is `len1` along the departure. The rest
  are written points.
- `nurbs(curve)` places a curve value by the one rigid motion that takes
  its start to the tip and its start tangent to the departure. It never
  scales or bends it. `nurbs_reversed` and `nurbs_mirrored` are its
  variants. At the entry, `start` and `angle` from the curve's own start
  pose leave it where it was written.

Either ends at a leg end. A placed curve cannot target `Start`, since
its data say where it ends. One written in place can, and the seam then
implies the last control point as `Start`'s position, and for a declared
tangent seam the one before it, `len_end` back along `Start`'s
direction.

**Every written point is in the profile's own coordinates.** Only
lengths and `turn` angles are relative.

### Fillet: `fillet(from, round, to)`

**One verb rounds every corner, and both sides are its own data.** The
tip holds no carrier, so a fillet cannot learn the arc it rounds off,
and a later step cannot supply the side it arrives on. `from` decides
where the step may be written, and `to` where it ends.

- **`from: Ahead`** is the ray along the bound bearing, at a `Directed`
  tip. After `.tangent()` it extends the last piece along its end
  tangent, whatever that piece was.
- **`from:` an arc spec** draws that arc and fillets off it. It is
  admitted where `arc_to` of the spec is. `Radius` after `.tangent()`
  extends the last piece along an arc of radius `r`.

| `to` | The arrival | Ends at | May close |
|---|---|---|---|
| `Line::along(pose)` | the line through the pose. Its point only fixes the line, and need not be on the path | the tangent point | no |
| `Line::ends_at(p, dir)` | the line through `p` along `dir` | `p` | with `Start`. With the token, the seam fillet |
| `Arc::Center { c, winding, p }` | the arc about `c` | `p` | with `Start` or the token |
| `Arc::Radius { r, side, at, dir }` | the arc that arrives at the point along `dir`. Its centre is derived | the point | no |
| `Arc::Via { q, end }` | the arc through `q` that arrives as `end` says | `end` | with `Start(dir)` or the token |

The token is a declared tangent seam (Closure, below).

**The author says which corner is rounded, and the kernel never picks
between two.** Two lines meet once, and their directions say which way
the path turns there. Where a side is an arc, the two carriers may cross
twice. The path then turns left at one crossing and right at the other,
always, so the way it turns names the corner.

- **Today's means** is the `round`. Between two straight sides, `Ahead`
  and a `Line`, it is a length `r`. Where a side is an arc it is
  `Radius { r, side }`, the arc of radius `r` that bends to `side`. The
  other pairings are a missing `impl`.
- **The side is written wherever a side is an arc**, also where only one
  corner is ahead of the tip. Whether one is or two are depends on the
  values, and what a program must say may not.
- **A corner that cannot take the round refuses, and names that corner.**
  The other one never answers for it. The refusal may say where the other
  is, and that it turns the other way.
- *Not yet*, in the four verbs that this one replaces:
  `work/repeat/the-four-fillet-verbs-and-their-arrival-states-retire.md`.

Each ends at an ordinary leg end. After `along`, `.tangent()` carries on
along the arrival line, and a director makes a corner there.

**`along` is for a side whose far end the next step decides.** Where both
ends of a side are rounded, it runs from one tangent point to the other,
and neither is a point that its author wrote. `along` states the side's
line alone, so any point of the line will do, the unrounded corner
among them, and the side is one straight piece.

- **The corner is never written.** It is where the two carriers meet,
  and once both are fixed the arc has only its round left to choose. So the
  verb takes no corner, and a side whose carrier no written datum fixes
  cannot be written.
- **A trim that would pass a written point of the path refuses**
  (`AnchorOutsideTrimmedExtent`): the incoming arc's own endpoint, an
  arrival's endpoint, the `q` of `Arc::Via`, or the entry. `along`'s
  point is not on the path, and is not checked.
- **It draws its pieces at its own step**: the incoming run, the arc,
  and, where the arrival has an end, the run to it.
- **A side through `p` and `q`** is `ends_at(q, toward(q − p))`. There
  is no second spelling.
- **There is no NURBS fillet**, since the tangent arc has no closed
  form.

Which fillet is chosen, and when one refuses, is
`crates/profile/README.md`'s.

### Closure: ending at the entry

**A step that ends at its own loop's entry closes the loop.** Whether it
does is decided by what the step reads, and never by comparing
coordinates: its end is the entry's own point, and not a point that
happens to equal it. There is no `close()`.

- **`Start` is the entry**, a pose. **Its position** is the point that
  `start(p)` holds. **Its direction** is the entry's written bearing, or,
  where a self-aiming leg left the entry, the direction that leg leaves
  along (a read, §1b).
- **Two reads are one point where they come to one variable** at one
  integer key. So, where the entry's point is named, a leg to that name
  closes. Two points written `(0, 0)` are two variables, and do not.
- **The seam is a joint like any other**: read off the closing piece and
  the first (§4), and refused if it turns by nothing and does
  not say so (`SeamTurnWithinTolerance`).
- **A tangent seam is declared on the target**,
  `Start.arrives_tangent()`. Elsewhere a declaration rides the piece
  that leaves the joint. At the seam that piece was written first, so
  the arriving one carries it. A leg that may close takes it, but for
  the seam fillet, whose joint is tangent already. It is independent of
  a `.tangent()` before the closing leg, which declares that leg's
  departure.
- **Checked or supplied follows the leg's own data**, as on departure.
  Where they fix how the leg arrives, the kernel checks that direction
  against `Start`'s (`SeamArrivalOffDirection`). Where the target
  carries it (`arc_onto`, the `Via` arrival, `Line::ends_at`), the token
  supplies it, and is spelled `StartArrivesTangent`. To read the entry's
  direction declares nothing, as sharing a direction declares nothing at
  any other joint.
- **`fillet(from, r, Line::ends_at(StartArrivesTangent))` is the seam
  fillet.** It draws on from its arc along the entry's line to the entry
  point, a vertex whose joint is tangent by construction. It moves no
  earlier piece, so the first side may be an arc. `Line::along` never
  closes, since it does not end at its point.

**Entry rule.** The entry writes the first side, and the closing step
writes the seam. `.tangent()` or `fillet(Ahead, …)` at the bare entry
would be the seam written from the front, and both are ill-typed there,
because each needs a bearing that the entry lacks.

### Composition

**There is no operator that joins two paths.** What repeats is a run
over an index (DESIGN `[repetition]`), `each k { steps }`, each copy
starting where the last ended. A motif whose copies differ in structure
is a function over the one chain.

In the list of loops, `each k { loop }` is one loop for each value.

**A run is checked once, with the count unknown.** The check walks its
steps from the state the chain enters it in, and again from the state
that walk leaves, and admits the run if both walks leave the outgoing
bearing alike, bound or unbound. Where a run ends is fixed by its last
drawing step and what follows it, so every count from one up leaves that
state, but for a last copy that ends at the entry, which closes. Whatever
reads values is judged at the count it evaluates to.

- **At zero** a run is absent, and the chain is judged without it. A
  block of loops at zero is no loop.
- **A ring** is a loop that is only copies. Its corners are a family of
  points `P[i]`, `i in 0..N`, and each copy ends at the next one:

  ```text
  start(P[0]); each k in 0..N { steps …, line_to(P[(k + 1) mod N]) }
  ```

  The last copy ends at `P[0]`, which is the entry, so the ring closes
  with nothing compared. At zero a ring refuses, since it reads `P[0]`.
  Where the key's arithmetic closes the loop at another copy, or at none,
  the ring refuses at the count it evaluates to, naming the copy.
- **A rounded ring** is given by poses. Its first fillet stands outside
  the run, because the entry has no incoming bearing and every later copy
  has one, and its close stands after it:

  ```text
  start(P[0].point).angle(P[0].dir).fillet(Ahead, r, Line::along(P[1]))
  each k in 0..N−1 { .tangent().fillet(Ahead, r, Line::along(P[(k + 2) mod N])) }
  .tangent().line_to(Start.arrives_tangent())
  ```

  So every copy draws the same pieces.
- **The braces say which steps repeat**, because a repeated step need
  not read `k`. A read of `k` outside the braces, in a profile that has
  them, refuses. A profile that reads `k` with no braces is one profile
  per value.

### The open end: a path

**A chain that does not target `Start` is a path** (DESIGN
`[variables.kinds]`, `Path`). It ends at a leg end, and has no ending
verb. Any other state is a step half taken, and refuses.

It is lowered as a loop is, to its entry pose, its legs, and the joint
between each two: tangent, a cusp, or a corner with its turn. Its ends
join nothing, so it has no seam.

**A path is drawn in a 3-D space of its own, in the same steps.** A profile's
plane is that space's x and y, seen from its +z, so a flat path is written word
for word as it would be in a plane. Two things are added:

- **a point may have a third number**, and so may a ray;
- **a bend may go toward a written direction.** In a plane a bend has two
  sides, left and right. In space it has a whole circle of them, and its side is
  the half-plane from its tangent that holds the direction. A side is written
  in one of three forms (DESIGN `[recipe.forms]`):
  - a direction, "toward +z";
  - `Left` or `Right`: level, and seen from +z. Where the path runs along z there
    is no such side, and the step refuses;
  - the side of an earlier bend, turned about the path by an angle: a read
    (§1b), and how a tube bender's sheet says it.

The same tube, by turns and by places (`A→B` is the pose at A that faces B):

```text
start(O).angle(0).line(100)
  .tangent().arc_to(Sweep { 30, Left, 90° }).tangent().line(80)
  .tangent().arc_to(Sweep { 30, toward +z, 90° }).tangent().line(60)

start(O).toward(A).fillet(Ahead, 30, along(A→B))
  .tangent().fillet(Ahead, 30, along(B→C)).tangent().line_to(C)
A = (130, 0)   B = (130, 140)   C = (130, 140, 90)
```

**The walk holds nothing more than in a plane.** Each side is written or read, and
none is carried along, so what a step means never depends on how the chain came
to where it is.

**A step means in space what it means in the plane, or it refuses.** Where its
own data fix a plane, that is the piece's plane. Where they fix none, its side
does. What a sign or a winding chooses is chosen as seen from +z. Two lines
that do not meet have no corner to round, as two parallel ones have none.
Today's means: a choice seen from +z refuses in a plane that stands upright, and
a fillet refuses against an arc that lies in another plane than its other side.

## 2a. Whole loops, points and directions

**A written value is stored as written**, and everything derived is
computed at lowering. So a chain and a hand-built loop with the same
points agree bit for bit.

### 1. `circle(c, r)`, `circle_split(c, r, n, phase)` and `ellipse(c, along, a, b)`

**A closed curve that nobody starts or ends is a whole loop**, with no
tip and no step after it, and what it is written with fixes it exactly
once.

- `circle` is one full turn at one vertex, at +x.
- `circle_split` is `n` equal arcs from `phase`, for a loop whose
  vertices matter downstream. They are declared tangent joints.
- `ellipse` is the ellipse about `c` whose semi-axis along the direction
  `along` is `a`, and across it `b`. Either may be the longer. It is one
  full turn at one vertex, at `c + a·along`.

Nobody wrote a seam in any of them, so §6, on where a seam may sit, does
not bear on them. An ellipse whose vertices matter is a chain of
ellipse arcs.

### 1a. `rectangle(centre, width, height)`

A whole loop, axis-aligned, four legs counterclockwise from the
lower-left corner. A rotated or rounded one is a chain.

### 1b. A profile's points and directions are variables

**Every point a step takes is a `Point2` variable and every direction a
`Direction2`**, in the profile's own coordinates (DESIGN
`[variables.poses]`). A written `(x, y)` makes an unnamed one, and
naming it lets two steps share it: two circles about one named point are
concentric.

**A variable may also be defined by a read of an earlier part of the
profile**: a piece that an earlier step drew, or the loop's entry. A
piece is named by its step's id and its role. The entry is a place and
no piece, and is named by its `start` step's id.

| Read | Gives |
|---|---|
| `Centre { piece }` | the centre of an arc |
| `Vertex { piece or entry }` | where a piece starts, even one that the current values draw as nothing, or the entry's point |
| `Heading { piece or entry, sense }` | the direction it leaves along, or its reverse. The entry's is its written bearing, or its first piece's |
| `Along { piece }` | the line of a straight piece, an `Axis2` |

**A read of a part inside a block carries a key**, one `Count` for each
block around it (DESIGN `[repetition]`). Inside `each k`, `[k]` is the
part of the copy being drawn. A name that says which copy an entity came
from keeps integers.

An `Axis2` is a directed line of the profile. Its x and y axes are two,
and one may be moved by slides and a spin. A revolve reads one whole.

**Only a later step may read a piece**, so no cycle can be written.
The entry's direction, where a self-aiming leg left it, is a read of
that leg, so a first step that both draws the leg and reads the
direction is refused. A read whose step is gone stays unresolved, and is never
pointed elsewhere.

### 2. `Via { q, p }`

The arc through three points. `q` lies on the arc and is not a vertex. A
`q` within ε of the chord's line refuses `ArcViaCollinear`.

### 3. `Center { c, winding, p }`

The arc about `c`, for a side that belongs to a known circle. The
winding is a choice of two and not a sign to get right. **Whether both
ends are equally far from `c` is checked and never repaired**
(`ArcCenterNotEquidistant`), since moving any of the three would move a
written point.

### 4. `Line::ends_at(p, dir)`

The same line as `along((p, dir))`. It also says where the side stops,
which `along` leaves open, so nobody has to measure a length. It may stop
at the entry, at a corner with a written direction, or at the seam
fillet's tangent joint with the token.

### 5. `toward(dx, dy)`

**A direction written as a ray is kept as one.** `.angle(π)` gives `(−1,
1.2e-16)`, and every corner after it carries that rounding. `.toward(−1,
0)` is exact. Only the ratio is read, and the components are lengths, so
a direction can follow a diagonal of the model. A ray shorter than ε
refuses `ZeroDirection`; its remedy is to scale it up.

### 6. `arc_onto(target)`

**The mirror of `End`: the arc to a point that arrives along a given
direction**, its departure derived by reflection across the chord. The
target carries both: `Point(p, dir)`, `Start(dir)` or
`StartArrivesTangent`. From a leg end the derived departure is a corner,
and is checked as one.

```text
start((0, 0)).toward(0, 1).line(2)              // the spine of a B
    .toward(1, 0).arc_to(End { p: (0.25, 1) })  // upper bump: departure known
    .arc_onto(Start(toward(-1, 0)))             // lower bump: arrival known
```

It is no `ArcData` mode, because a fillet that trimmed its end would
remove the arrival it is written by. An arc to be *constructed* tangent
at both ends is a fillet. One may also be declared tangent at both, as
`.tangent().arc_to(End { p: Start.arrives_tangent() })`: its departure
is constructed, and its arrival checked.

## 2c. One table makes every surface

**A transition is declared once**, as a row of `transition_table!` in
`crates/profile/src/path/program.rs`: the state, the verb, the kernel
function and the next state. The typed method, the replay's arm, the
stored `Step` and the verb's tag are all projected from it, so none can
have a transition that another lacks. Each verb is a pure function over
the bare state, in a module that cannot see the chain. So a verb that
consulted the leg before would need a new signature.

The arc forms need a scalar that can bound a value (`ArcCarrierScalar`),
which every authoring scalar can.

## 3. The surface

| Form | From → to |
|---|---|
| `start(p)` | → plain point |
| `.angle(θ)`, `.toward(dx, dy)` | Point → Directed |
| `.tangent()`, `.cusp()`, `.turn(δ)` | leg end → Directed |
| `line(len)`, `line_to(AtX(x))`, `line_to(AtY(y))` | Directed → leg end |
| `line_to(q)`, `arc_onto(target)`, `ellipse_to(spec)` | Point or Directed → leg end |
| `arc_to(spec)` | as the spec's kind says → leg end |
| `fillet(from, round, to)` | as `from` says → leg end |
| a step that ends at a point, given `Start` or the token | → closed |
| `circle`, `circle_split`, `ellipse`, `rectangle` | → closed |

There is one spelling for each act. A rounded square, each pose fixing
one side's line:

```text
start(m1).angle(east)
    .fillet(Ahead, r, Line::along((m2, north)))
    .tangent().fillet(Ahead, r, Line::along((m3, west)))
    .tangent().fillet(Ahead, r, Line::along((m4, south)))
    .tangent().fillet(Ahead, r, Line::ends_at(StartArrivesTangent))
```

**Refusals.** The types refuse what the state cannot admit. The geometry
is refused at run time, each by its own name (`PathError`): the junction
and seam checks, a target off its ray, a fillet's envelope
(`NoCornerForFillet`, `NoCornerOfPair`), and a spec that names no arc.
Three carry something worth knowing:

- **`NonFiniteDirection` and `UnderflowedDirection`**: the format lost
  the direction's length. No tolerance would help, so the remedy is
  scale.
- **`CuspDoublesBackOverLeg`**: a cusp off a straight leg into a
  straight one can only run back over it.
- **`SeamArrivalLeverTooShort`**: a declared arrival on a closing leg
  shorter than ε, which any direction would satisfy.

A refused fillet's sides and what the fit found are the drawing replay's
record (`replay_drawn`), so an editor's picture cannot disagree with the
refusal beside it.

## 4. Safety invariants

1. **No joint is silently within tolerance of tangent.** A joint is a
   corner only if every chain within ε of this one turns there, and has
   no turn if some chain within ε has none. So one loop gives one answer
   at a joint, whichever way it is walked, wherever its seam is, and
   whether the walk or validation asks. Each joint is read as its second
   piece is drawn, against the arriving tangent and against its reverse.
   Today's means is validation's own reading: `sin φ` levered by the
   lesser of the two pieces' arms, since swinging the shorter piece by
   that much takes the turn out (`crates/profile/README.md`, "Profile
   tangency"). Outside the band every joint can then be written, bare or
   declared.
   - *Definite* proceeds.
   - *Zero* refuses `JunctionTurnWithinTolerance`. The margin cannot
     tell a small turn from a short leg, so the refusal gives both
     numbers and both remedies: lengthen the shorter piece, or declare
     `.tangent()`.
   - *Zero and reversed* refuses `JunctionCusp`, whose remedy is
     `.cusp()`.
   - *In band*, between the two, escalates.
2. **No tangency without a declaration**, by `.tangent()`, `.cusp()`,
   `Start.arrives_tangent()`, or a fillet's own construction. What
   declares it also constructs or checks it.
3. **No step changes another step's meaning.** No later step moves a
   point or a piece. A written point means what its step says it means:
   a vertex, a point on an arc, or a line.
4. **Every joint with no turn is a declared tangent joint.** Tangency is
   a fact about directions, and sharing a carrier is a fact about
   carriers. The chain asks only the first. So `.tangent().line(len)`
   after a line is legal, and is a straight run with a vertex in it.
   Whether two such pieces become one edge is the lowering's question
   (`crates/sweep/README.md`, "Walls: one per run").

Validation checks each declared tangent joint again on the lowered loop
(`TangencyContradicted`).

**What the remedies say.** Take a `line_to` whose target is off its ray.
Past the band it is wrong at any tolerance, so the refusal names none.
In band, it offers moving the point, or the tolerance. It does not offer
to declare the joint, because that is already declared.

## 5. Elaboration and representation

**One pass, strictly forward, the seam last.** Every step consumes only
what is already bound, so nothing propagates backwards. It is `f64` work
that chooses structure (`crates/profile/README.md`, V2).

The tip is three slots with types for markers, and the outgoing slot is
bounded by the incoming one. So only five open shapes can be named: a
plain point, a leg end, an absolute bearing at either, and a relative
bearing at a leg end. A relative bearing at the start is not a type:

```rust
struct Tip<I, O: Outgoing<I>> { /* private */ }
```

`UnderdeterminedLeg`, `OverdeterminedJunction` and `ScheduleDisagrees`
are backstops that the typed surface cannot reach. Reaching one is a
finding about the design.

## 6. Where a loop's seam may sit

**PQ4 — A loop's seam may sit at any joint, a declared tangent one in
the middle of a side included.** The seam is a joint like any other, and
downstream the first vertex is only where counting starts. Nothing at
the seam reads a carrier.

**A loop is written in the algebra or as raw data, and never as both**,
so that it has one representation. A profile may mix loops of either
kind.

## 7. Out of scope

- constraint solving (DESIGN `[sketches]`);
- a leg of a path that is a helix or a free curve in space;
- a fillet onto a spline (§2).
