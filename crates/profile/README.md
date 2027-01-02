# profile

`profile` is the kernel's planar sketch layer. A profile is a set of
closed loops, and a loop is a chain of vertices whose segments are each
a carrier and an interval on it: a line, an arc or an ellipse arc.

- **Authored** through the path algebra (`docs/PATHS-DESIGN.md`), a
  lattice of types that makes a malformed path unspellable.
- **Stored** as the program that built it, the verbs as data. In a
  document the loop is only a value replayed from that.
- **Validated** by one gate, `Profile::validate`. A `ValidatedProfile`
  is the only thing a sweep takes.

## Where in the code

| Topic | Module |
|---|---|
| Loop data, `RawLoop` doors, `SketchPlane` | `crates/profile/src/lib.rs` |
| Typed authoring surface, `PathError` | `crates/profile/src/path.rs`, `path/family.rs`, `path/verbs.rs` |
| Step vocabulary, transition table, replay driver (V1) | `crates/profile/src/path/program.rs` |
| Arc-carrier fillets, candidate selection, enclosing tangency | `crates/profile/src/path/arc_fillet.rs`, `sugar.rs`, `fillet_select.rs` |
| The one fillet verb, `fillet_one(from, round, to)`, and its two sides | `crates/profile/src/path/fillet_one.rs` |
| Structure record for guided replay (V2, V3) | `crates/profile/src/structure.rs` |
| Validation ladder, canonical form (V6) | `crates/profile/src/validate.rs`, `seg.rs` |
| The v1-form → program lift tool (V5) | `crates/profile/src/lift.rs` |
| Expr-bearing program, slots, the value-free door check (V2, V4) | `crates/editor-core/src/program.rs`, `node.rs` |
| Persisted form (V4) | `crates/editor-core/src/program.rs` (serde derives), `crates/editor-core/src/persist/wire.rs` (`plane_ref`) |
| Evaluation: resolve, replay, validate, naming anchor (V2, V3) | `crates/editor-core/src/eval/mod.rs`, `eval/wire.rs`, `eval/anchor.rs` |

## Profiles as programs

**V1 — The stored program is the constructor calls as data**: an ordered
list of `Step`s, one per verb, each holding only what the author gave. A
through-point stays a point, and the bulge is derived at replay.

- **One table makes the surfaces.** Typed method, replay arm, `Step` and
  `Verb` are projected from one row of `transition_table!`, so no
  transition can exist in one and not another. The row also carries the
  word a verb is called.
- **Replay is the only path from steps to geometry.** Every `replay_*`
  door and `pen` are one walk that calls the same typed binders an
  author does. Record and replay agree bit for bit.
- **Replay can hand back each fillet's construction**, a refused fit's
  included, for an editor to draw. Nothing decides on it.
- **Two refusals, both legal at rest** (DESIGN `[recipe.doors]`).
  `Transition` is a verb that the tip's state does not admit, or a
  chain that ends before it closes: what an outline is on the way to
  being one. `Path(PathError)` is a well-typed chain whose geometry
  refuses at these values.
- **A chain is judged once** (`path::prefix::Short`): *wrong* where a
  step cannot follow, or cannot be drawn whatever is written next, else
  *unfinished*, with how far it draws. Evaluation and the profile editor
  both read that one answer. Whether an open chain's sides cross is
  asked once it closes, by validation
  ([said sooner](../../work/ux/a-crossing-in-an-open-outline-is-said-only-at-its-close.md)).
- **An open chain says how the path runs along each leg**
  (`Leg::course`): straight, or around a circle by a turn, between the
  directions that the joints hold its two ends to (`Leg::departs`,
  `Leg::arrives`). Where a leg's own data fix its tangent and a check
  accepted it, that tangent lies off the joint's direction by up to the
  tolerance over the leg's arm, which on a short leg is a large angle. A
  sweep turns between the joints' directions.
- **A step order is said to a person in one set of words**
  (`path::words::Order`), with the phrases of the editor's menu.
  `ReplayError`'s own `Display` keeps the table's names, for a reader of
  the API.
- **A refusal is filed at the step its recourse edits**, which may be
  before the step that raised it, as a fillet's is
  (`PathError::Deferred`, naming both).

**V2 — Values are expressions, and structure is literal.** Every
continuous argument is an `Expr`. The verb, `Start`, the side and
winding tags and a `circle_split`'s count are not, and change only by
`DocEdit::SetProgram`, which replaces the program and says by minted id
which steps it keeps (REFERENCES DM7). So a step's index is stable under
every value edit, and `SlotId::Profile { loop_, step, arg }` addresses
its arguments.

**Structure is chosen once, at `f64`, for every lane** (the rule the
code cites as C6): junction classes, fillet candidates, orientation,
roles. Each lane then replays the same program at its own scalar and
verifies that structure instead of choosing (the profile-parameter lift,
`crates/editor-core/README.md`).

- **A step that reads a face** (`editor_core::trace`) is lowered to the
  kernel step it lands on, before replay, from where the steps before it
  leave the pen. The profile itself reads no surface.
- **`prefix_emission` says what a prefix has drawn**, each piece by step
  and role. No later step moves an emitted piece's start or carrier, but
  for the close of an open fillet (`to(Start)`), which retrims the first.
  `fillet_one`'s seam fillet draws its own run to the entry, and moves
  none.
- **What is written and what is finished are two types.** A
  `ProfileProgram` is the steps as they are written, closed or not, and
  its type promises nothing of their order. A `ValidatedProfile` is a
  finished outline, and a program becomes one only by evaluation. So
  nothing that builds a body can be handed an outline that is not
  finished.
- **The edit and load doors do not judge an outline.** The order of its
  verbs (`chain_shape`) and its geometry are judged at evaluation, at
  every binding it runs.

**V3 — Derived values are never persisted.** Replayed segments, the
structure record and the naming anchor are memoized under a key of the
program, its step ids and its resolved values, and D9 makes rebuilding
them bit-exact.

**The canonical form keeps what the author wrote wherever validity
allows.** Validation orients each loop (outer counterclockwise, holes
clockwise) and keeps its start vertex and the order the loops are
written in: regions by their outer loops, and each region's holes. So
canonical segment `k` is the author's `k`, or `n − 1 − k` for a loop
authored the other way. That is a position, which every verb iterates,
and not a name. A name is a step's minted id and a role
(`crates/editor-core/src/names/README.md`, "N1, the profile pieces").

**A profile's loops bound regions, by the even-odd rule.** A loop that
an even number of the others contain is a region's outer boundary, and
one that an odd number contain is a hole in the region just outside it.
So a word is one profile of several regions, and an island standing in a
hole is a region of its own. A validated profile holds its regions
(`ValidatedProfile::regions`), each one outer loop and its holes, so no
reader takes a loop's part from its position.

- Containment is decided for each pair of loops, by a point of one
  against the other at a margin, after every pair is decided apart. Loops
  that cross or touch refuse, whichever regions they would bound.
- A sweep builds a solid per region, in one body. A loft and a skin take
  one region per section (`crates/sweep/README.md`).

**V4 — A stored loop is a chain, or one complete form** (`Circle`,
`CircleSplit`, `Ellipse`, `Rectangle`).
Text is a complete form that draws several
loops: it stores the string, the font, the height of a capital, and where
it stands (a point, a direction, and which point of the line of text is
put there), so words sit among a sketch's other loops in its own
coordinates. *Not yet*
(`work/lettering/a-word-cannot-be-engraved-or-embossed.md`). No table of vertices exists at rest, since
a second vocabulary could be added later and never removed. The reader
denies an unknown key (`deny_unknown_fields`), so a file with one
refuses. A profile is 2-D: it reads no plane, and a construction over it
computes in the profile's own coordinates (DESIGN `[placement.frame]`).

Raw loop data is the kernel's own (`RawLoop`), and outside this crate a
loop comes only through the lattice, `map_scalar`, or fixtures under
`test-support`. The list of doors is `ProfileLoop`'s doc.

**V5 — `profile::lift` is a development tool** that writes a program for
a lowered loop, `lift_checked` comparing the replay. It recovers no
fillet, since un-trimming a corner is inference. It never runs at load.

**V6 — Programs change nothing downstream.** A constructed tangency is
verified under every binding and never trusted (`TangencyContradicted`),
and no sweep ever sees a program. A chain's seam may sit at any joint
(PATHS PQ4).

**V7 — Settled questions.**

- **VQ1.** A stored loop is a chain only (V4), so the algebra grows
  until every loop can be authored.
- **VQ3.** An argument is addressed by loop, step and role.
- **VQ4.** `toward(dx, dy)` stores the ray as written, and `angle(θ)` an
  angle. Both are one `Direction2`. A heading read off a piece is that
  piece's ray, never normalized again.
- **VQ5.** A step keeps what was written, and no stored number is
  computed from it (DESIGN `[recipe.forms]`). A builder whose numbers
  are already some steps' arguments, as `polygon`'s are, expands to
  those steps.
- **VQ6.** Every check runs at the run's one tolerance.
- **VQ7.** An ellipse arc is a segment of its own, and `ellipse_to`
  draws it. *Not built:* NURBS legs
  (`work/splinewall/a-profile-segment-is-a-rational-spline-and-the-nurbs-legs-lower-to-it.md`).
- **VQ9.** Values bind once, at evaluation, so a program that refuses at
  some values is legal at rest (V1).

**V8 — One scene drives a parameter** from geometry into a typed refusal
that names the step (`crates/editor-core/tests/corpus/plate_param.rs`).

## The profile loop: format and tangency

**Profile format.** A segment is a line, an arc, or an ellipse arc
(centre, principal frame, two semi-axes and signed sweep in the
eccentric anomaly). It stores its carrier: a line its two vertices, an
arc its centre, radius and signed sweep Δθ, with 0 < |Δθ| ≤ 2π, and an
ellipse arc its own data with 0 < |ΔE| ≤ 2π. A full turn is one segment
at one vertex.

**How two segments meet is read by one of two readers**, by their kinds
(`validate::meeting`). A pair with an ellipse arc goes to the
kernel's reader of two curves in one plane
(`geom_brep::curve_pair::InOnePlane`), and `meeting` is the one place that
says a segment as that reader's span and its answer as this crate's.
*Not yet:* a pair of lines and circular arcs is read by `seg`'s
own closed forms, until
[one reader reads them all](../../work/ovoid/profile-validation-reads-its-pairs-through-the-plane-instance.md).

- **What that reader decided outranks what it refused.** A run that two
  segments share, a crossing, a touch, or an end on the other segment
  refuses the profile, whatever else was left open.
- **Its refusal is no verdict on the profile**: `MeetingUndecided` where a
  reading was in the band, and `MeetingUnread` where it ran to no answer or
  could not say whether two segments cross or touch.
- **A meeting is excused as the vertex two segments share by the names of
  the ends that meet**, and only where its stretch took in nothing else: a
  second crossing or a far end beside the joint is the loop's fault. Two
  crossings between which the curves part by less than ε are one touch, and
  where the vertex stands between them that touch is the vertex's: such a
  loop validates though its segments cross again farther on, as one of
  circular arcs does. A corner typed onto a tangent is this. The
  closed forms' contacts carry no name, and there
  a touch is excused by its distance from the vertex
  (`Gate::ContactAtSharedVertex`).
- **What a segment's own checks showed of its ends goes to that reader with it**
  (`seg::Landed`): how far the arc that is read can start and stop from its two
  vertices, at every member of a box. A box as wide as a sketch's is much wider than
  that, so read from the numbers no corner of a boxed arc is a corner alone. The figures
  are made where the checks pass, and nowhere else, because a figure that is too small
  clears a crossing.

*Not yet:* whether a loop lies inside one with an ellipse arc is not read,
so such a profile has one loop. A revolve about one of the ellipse's own
axes sweeps a spheroid, and no other sweep builds an ellipse arc's wall.
Each refuses by name as unbuilt. An arc that is flat to the band is a line, one
that is nearly round is a circle's arc, and either loop is read as any
other. The rows are
[containment](../../work/cpair/both-planar-ray-walks-share-one-driver-beside-the-reader.md),
[the extrude, loft and swept wall](../../work/splinewall/extrude-loft-and-sweep-mint-the-wall-of-an-ellipse-or-spline-segment.md) and
the revolved wall [about any other axis](../../work/splinewall/the-revolve-mints-the-exact-nurbs-wall-where-no-kind-fits.md).
The verb that draws an ellipse arc is `ellipse_to`
(`docs/PATHS-DESIGN.md` §2, "Legs"), and the one step that draws a whole
ellipse is `ellipse` (§2a, item 1), whose one vertex is the end of its
first semi-axis. [The lift](src/lift.rs) writes a stored one as that
step, and refuses by name one that starts at no axis end or runs
clockwise, which no step draws.

- **The vertices are authoritative**, stored as given, and nothing
  re-derives a carrier from them, at any scalar. A reader of an arc uses
  the stored carrier, never an `atan2` of its ends.
- **Each arc mode's lowering is that mode's one conversion**, in the
  shape's own algebra: the radius or the semi-axes as authored, the
  sweep as one `4·atan` of a quantity algebraic in what was written. So
  the symbolic tier reads the authored shape through the stored fields.
  Bulge (`tan(Δθ/4)`) is one mode, and not the storage.
- **A segment records the directions its construction made**: a line's
  director with its length (`Stride`), an arc's radial at each end, an
  ellipse arc's phase at each end (`(cos E, sin E)` in its principal
  frame, from which its tangent there is one product). The
  verb that drew it holds the direction exactly, where dividing two
  vertices would round. So a door that needs a direction reads it here,
  and the one mint makes it where only two points are known. A segment
  that starts at a fillet's tangent point mints its own from its chord,
  since the point is off the ray by a rounding. A side that still has
  both ends on its ray, as the first side that `to(Start)` retrims at a
  line–line corner, keeps the ray.
- **Winding is invisible to a user.** Roles come from containment.

The form is redundant, and its consistency is never trusted (below).

**Profile tangency.** Each junction's tangency is a margined verdict:
its turn, levered by the shorter of its legs' arms, in one reading that
the path door and validation share (`Gate::PathJunctionTurn`,
`seg::junction_turn`).
*Not yet*: two lines are first asked for a shared carrier, over the
leaving line alone, so beside a much shorter line the answer can depend
on which way the loop is walked
(`work/profile/two-lines-share-a-carrier-is-read-over-the-leaving-line.md`).

- **An ellipse arc's arm is the semi-diameter conjugate to its end's**,
  bounded by its chord: the leg's speed at that end, which on a circle is
  the radius. It is a local arm, as the shorter leg's length is beside a
  long one. The leg always reaches at least that far, and from a slender
  ellipse's sharp end much farther, so a turn read as none there can move
  the far end by ε times the aspect ratio. The radius of curvature is not
  it (`Seg::arm`).
- **Every joint decided to have no turn is a tangent joint**, whether a
  constructor made it or its numbers did. One that no constructor made
  is recorded for the `unproven-coincidence` lint. The sliver band
  refuses.
- **The simplicity pass reads where a loop meets itself**, not how long
  two neighbours run together past their joint, which is the joint's own
  (DESIGN `[topology.census]`). In a loop of two or three lines and
  circular arcs every pair are neighbours, so that loop is also read
  across: a third corner on the segment opposite it is a touch, and two arcs whose
  middles meet are an overlap.
- **A pair of segments is asked one question**, whether they meet anywhere
  but at a corner they share (`Gate::SegmentsMeet`), and the record holds
  that answer alone. Which reading settles it (their projections lie
  apart, one stands to one side of the other, their carriers miss) turns
  as two walls draw level, with nothing meeting. The readings that may
  show a pair clear are asked first, and where they show nothing the pair is
  read in full. None is charged for its rounding, which the bound on an arc's
  radius (below) and the session box keep inside the band. A box that answers clear
  does so for every member, of two lines or circular arcs
  (`validate::judge_pair`). An undecided reading
  that an arc's pair answers past stays beside the answer. **With an ellipse
  arc among the two, a pair is a search's candidate** (`meeting::Lowered`):
  two whose boxes stand apart by more than the escalation are clear unasked,
  and the record names only the pairs not found clear.
- **A loop's orientation is the sign of its area**, held against no
  tolerance (DESIGN `[tolerance.margins]`). How thin a loop may be is the
  simplicity pass's question, and a loop that passes it is real however
  small its area is over its perimeter.
- **Whether a tangent cusp is a legal edge** is decided by the sweep,
  where it becomes one.

## Where an arc's consistency is decided

An arc must start on its carrier, land on its far vertex and sweep at
most a turn. **Each fact is either checked at validation or holds by
construction, and is never decided twice.** Which it is follows from
where the loop came from, and its type says that.

- **A table** (`ProfileLoop`) is checked, at the validating scalar, and
  refuses `InconsistentArc`, or `ArcBelowSceneResolution` where the
  coordinates are too large for ε to resolve the check. A loop that
  gives up its provenance (`into_loop`) is a table again.
- **A loop the lattice closed** (`ConstructedLoop`) holds by
  construction. That proof is over the reals, so what remains is whether
  the stored numbers still say it:
  - *At an exact scalar* they enclose the proved arc, and the identities
    the construction registered are the check. Deciding again could only
    confirm it or escalate on width.
  - *At a point scalar* rounding can lose the digits the proof is about.
    So the path door reads the stored arc back once against what was
    authored, before storing it (`seg::read_back_arc`): its start, its
    landing, a `Via` arc's through-point, and which of the two arcs on
    the carrier it is, since the other lands exactly as well.

  A miss is called a kernel defect (`ArcMissesAuthoredPoint`) only where
  the magnitude it was read at, the data's or the stored carrier's, is
  inside the run's rounding reach (`geom_core::Tol::rounding_reach`, 2,533 km
  at 1e-9, a longer length than the bound on a radius below). Any other is
  `ArcMissBelowSceneResolution`, with its recourse, so a sound arc is never
  called a defect. Where an inline
  decision already admitted a distance, the read-back leaves it out.

**An arc's radius is one that the kernel reads at this tolerance**, or
validation refuses it by name (`ArcPastRoundingReach`). It is asked where a
segment is made an arc (`seg::length_within_reach`), so wherever the loop
came from, a nearly round ellipse arc stored as a circle's included, and
before anything reads its circle. An ellipse arc's longer semi-axis is asked
the same, and is the refusal's cause where the arc's own facts are not met
past it either. The bound is the
half-extent that the body's own carriers are held to (`crates/geom-core`'s
README, "Stored lengths"), asked of the radius alone: no placement mends a
radius, and nothing builds from one past it. It is 1.0 km at the least ε
and 731 km at 1e-9. So at 1e-9 a 1 m chord is past it with a bow under
0.2 µm, a 10 m one under 17 µm and a 100 m one under 1.7 mm. An arc whose
bow is within ε is read as a line first.

- **Within the bound a circle is read from its centre**, and a distance
  off it rounds inside the band's headroom, so no reading here charges for
  its size.
- **Where a shallow crossing lies is not so well read.** A line or an arc
  that meets a circle at a small angle crosses it at a place that rounds to
  the distance's rounding over that angle. So validation may refuse, as
  crossing its own neighbour, a loop that does not
  ([the row](../../work/profile/a-line-arc-near-tangent-crossing-resolves-coarser-than-eps.md)).
  Inside the session box it never admits one that crosses itself by more
  than the band for it. Past the box, where a sketch may still lie, nothing
  here is promised (`crates/geom-core`'s README, "Float rounding").
- **Which side of an arc's end a nearest point lies on is read from the way
  the arc heads at its two ends** (`seg::misses_nearest`), as a length along
  the arc, and not from the arc's middle, which is read ever worse from its
  chord as the arc nears a full turn. So two arcs drawn on one circle, whose
  centres rounding their points moved some tens of ε apart, are read clear of
  one another where they stand apart round it.

**An ellipse arc's facts are decided all at once, before anything reads
its shape** (`seg::check_ellipse`): how flat it is says nothing of where
its vertices stand.

- **Its semi-axes are positive.** They may be equal: how round the arc is
  chooses the form that validation stores it as, below.
- **Its sweep is within a turn, or a whole one**, held against it at its
  slowest end and at its fastest. One that they read apart is undecided.
- **Both its vertices are on the carrier, and its sweep carries each onto
  the other.** Each fact is one reading of both ends, so an arc and its
  reverse get one verdict on them. A vertex's distance is read from below
  and from above, in metres at either end of a slender ellipse, and it is
  undecided where the two part, at a tip as sharp as the offset is long.

  How flat the arc is comes after, from its start's phase alone. So over a
  wide box of semi-axes that can be undecided one way round and not the
  other.

A fact that fails refuses `InconsistentEllipse`, or
`EllipseBelowSceneResolution` where the coordinates are too large for ε
to resolve it. A slender ellipse carries a vertex's rounding from its
slow end to its fast one, and that counts.

**A nearly round ellipse arc is stored as a circle's arc where one stands
in for it to within ε, and as the ellipse arc everywhere else**, in band
included (DESIGN `[verdicts.consumers]`, a lane choice). The ellipse arc is
exact at every ratio of its semi-axes, so what a leg cannot have as a
circle's arc it has as itself, and refuses only as an ellipse arc does.

**It stands in where what the profile can tell of the readers after it
stays within ε of the drawing**, and not the leg's own points alone. The
change of form turns the leg's tangent at its ends, by up to `g/r`, `g` the
difference of the semi-axes and `r` their mean, and each reader takes that
turn over a lever of its own.

- **One function chooses** (`round_leg::circle_for`), and validation asks
  it: after the arc's own facts and the joints beside it, which are read
  once on the legs as they were written, and before the pairs, which see
  the stored form alone. A loop holds what its author wrote, so an
  `ellipse_to` of factor 1 is an ellipse arc there, and the lift writes it
  back as `ellipse_to`. The preview of a sketch draws from the loop too,
  within ε of the solid's edge.
- **The circle is at the mean of the semi-axes**, about the ellipse's
  centre, with its sweep.
- **The two are one along the leg** (`Gate::EllipseRound`): `2g` reads
  zero. So two legs that both change form part by no more than ε there.
- **And at its ends** (`Gate::EllipseRoundEnds`): the vertices' distances
  off the circle, the miss of its landing, and the turn at each smooth joint
  with the arc in place, taken over the lever that its readers have, with the
  vertex's distance off the circle added and a share left for the readers'
  certified bounds. `round_leg::turn_in_metres` has the levers and the
  share, and what each is for. An authored turn counts too, so a leg that
  is a circle to begin with stays an ellipse arc beside a joint already
  turned that far. A reader's rounding is not answered for: at a band of a
  few hundred units of rounding of the part's size, rounding takes most of ε
  and the change of form can take the rest, so an edge may refuse beside a
  circle's arc as it does beside any other.
- **A revolve about an axis near a smooth joint may refuse there**, loudly
  (`ContactRead::Touch`), where the leg drawn as a circle builds. Its reader
  divides the vertex's distance off the circle by its distance to the axis,
  which the profile does not know. A joint whose vertex is off its arc
  within ε meets the same reader however it was drawn. In one measured case,
  a leg of radius 1 with its vertex 0.21 ε off, it refuses with the axis
  within about 0.12 of the joint, and builds from 0.19 on. *Not yet*:
  [a round leg's joint near the axis](../../work/ovoid/a-round-legs-smooth-joint-near-the-axis-refuses-to-revolve.md).
- **A corner stays a corner** (`Gate::EllipseRoundCorner`): where the change
  of form could take its turn into the band, the ellipse arc stays.
- **An offset or a shell takes a joint's turn over its own distance**, which
  no profile knows, so this choice does not answer for it.
- **An open path is not validated**, so a sweep along one asks it for its
  legs in form (`PlanarChain::legs_in_form`), by the same choice and one
  reader more, the rest of the path (`Gate::EllipseRoundPath`): a sweep lays
  each leg from the frame that the last one left. The arcs stand in where
  every vertex after them, and every point of the section on it, is swept to
  within ε of where it was drawn, and together or not at all.
- **The arc rests on the two semi-axes being one**, and says so to a proof
  and to a derivative. A coincidence proven through it names that Zero.
  Along a parameter that parts the semi-axes its slopes are unknown
  (DESIGN `[scalars]`), since the ellipse there stretches one way alone and
  no circle does. Along one that keeps them equal, and along every other,
  they are the circle's. The leg's vertices keep the slopes they were
  drawn with.
- **A replay takes the form from the record.** A recorded ellipse arc is
  kept with nothing asked. So the choice that kept it leaves nothing on the
  log either (audit row F103), and a box is compared with its witness by
  what both decide. A recorded circle's arc has to stand in over the
  whole box, or the replay refuses at the segment's shape. *Not yet:* a body
  built where the ellipse is a circle cannot have its slider's whole range
  checked
  ([its row](../../work/ovoid/a-slider-built-where-a-leg-is-a-circle-cannot-check-its-whole-range.md)).

## Enclosing tangency

A fillet's circle is tangent to both legs. On a circular leg of radius
`R`, its centre lies on the leg's offset circle, of signed radius `ρ = R
− σ·τ·r` (σ the corner's turn, τ the leg's sweep). Where `ρ < 0`, the
only circle of radius `r` tangent with those senses contains the whole
leg's circle, corner included. **An arc that cannot reach the corner is
not a fillet of it, so that class is never built**, at any door. The 3-D
blends in `crates/sweep` are outside this.

ρ is decided once per circular leg, as soon as σ is, before any centre
exists, and nothing after reads its sign:

- **negative** refuses `EnclosesLegCarrier`, with the radius that would
  not;
- **zero** refuses `CoincidesWithLegCarrier`: the fillet's circle is the
  leg's own, and has no tangent point;
- **in band** escalates.

Both name this corner and not the pair, because the carriers' other
crossing turns the other way and may take the same radius.

**What no verdict may read.** Where the offset curves cross at a small
angle, the centre slides along the thin lens between them, and the
joints with it, while the arc barely moves. Rounding decides where. So
no verdict reads a joint's place along its leg, nor the centre's place
along the curves at a small sweep. Instead:

- **Reach** (`Gate::FilletLegReach`) is which side of the corner the centre
  is on. A centre past the corner on either leg rounds nothing.
- **Fit** (`Gate::FilletLegFit`) is how far the fillet's *arc* would move if
  it ended exactly at the leg's end (`Leg::fit`). Under a quarter turn
  that is read as a clearance from the other leg's offset curve, which
  needs no crossing, and from a quarter turn up as the distance between
  the two centres. The two agree to first order where they swap. A leg
  whose end is nearer the curves' other crossing reads the distance.

A fit within ε emits the fillet that ends at the anchor. One in band
refuses and drops nothing. One past it builds.

**Which fillet a call asks for** is decided in two steps. The corner is
the one that the author wrote (`docs/PATHS-DESIGN.md` §2, "Fillet"), and
nothing computed chooses it. *Not yet*: in the four older verbs, which
write no side, the ladder ranks the fillets of both corners together
(`work/repeat/the-four-fillet-verbs-and-their-arrival-states-retire.md`).
At that corner it is the one the ladder ranks first
(`fillet_select::first_in_ladder`), over survivors and undecided alike.
So an undecided candidate refuses only where it ranks first, since then
whether the next is the answer is itself undecided.

**Near a half turn the crossing does not place the fillet.** There the
arc's middle moves with the centre, so a rounding of either leg moves
the body. The band reaches to the rounding reach, as the least turn's
does (`crates/geom-core/README.md`, "Float rounding"), and the corner
refuses `NearHalfTurn` where no other candidate survives, offering,
where there is one, a radius that builds: the largest that fits, where
the offset curves touch, or one that turns clear of the class. Offset
curves decided tangent are not in the class, as a slot's round end is
not: they place one centre and read no crossing. The rest of the class
is within `2·asin(box/reach)` of a half turn, for the session box and
the rounding reach, which is 0.045° at ε = 1e-9 and 33° at the least ε,
where it takes in a hairpin.


`tests/fillet_centre.rs` holds the placement, the fit and the half turn.


## The fillet door never mints a joint the verify layer refuses

A fillet's tangency is a claim about the carriers the loop *stores*, so
the door reads it back from the stored form, by the verify layer's own
classifications, and refuses there what validation would refuse later:

- **The arc flattens** (`FilletArcFlattenedInStorage`). An arc whose
  sagitta is within ε is stored as its chord. Where the chord's own turn
  from each leg is within ε it is the tangent joint asked for, and
  builds; where it is definite the door refuses. The levers are a larger
  turn or radius.
- **The joint falls below scene resolution**
  (`FilletCarrierBelowSceneResolution`), far enough from the origin that
  coordinates cannot resolve ε. The lever is the magnitude.

**Every gate carries its own recourse.** `src/gate.rs` is one closed
table giving each decision its name, its subject, its lever, and whether
a smaller ε decides its margin. An escalation is minted from a gate, so
its sentence follows by an exhaustive match, and
a decision is a `Gate` at every site that decides one, so none is named
anywhere else.

- **A fillet's sentence never offers "declare the coincidence"**, since
  the fillet asked for constructs its joints.
- **Tightening ε is offered only where it decides for the request**, as
  for a run in band on a leg, and not for an overrun, which refuses at
  every smaller ε.
- **A read of the stored form names the stored form's levers**, and a
  guided replay names the parameter box first.

## The refusal envelope: every refusing crossing, named

**A refusal about a corner names the corner, and one about a pair names
the pair.** The corner that was asked for is the one that answers, so its
refusal is never covered by a fillet at the other crossing. It is
`NoCornerOfPair { radius, corners, asked }`, with that corner the one entry
of `corners`, and `asked` saying which way the path turns there and where
the other crossing is. *Not yet*: the four older verbs, which write no
side, try both corners and succeed if either takes the fillet, so their
`corners` can hold two and their `asked` is `None`, and the next paragraph
describes that list
(`work/repeat/the-four-fillet-verbs-and-their-arrival-states-retire.md`).

**A condition of the pair outranks the envelope** (`NoCornerForFillet`:
the carriers are tangent, do not meet, or turn within tolerance). A
sentence about one corner would be a smaller claim about a situation the
whole pair is in.

**Which corners are entries.** Corners that the anchors discarded and
corners that passed them and then took no circle are kept apart, and the
second answers where there are any. So a corner the author did not
bracket is never listed beside the one they did.

**A line that has no end has no anchor to pass.** `Line::along`'s pose
fixes the line and is no point of the path, so its point refuses no corner
and no trim. Nor does it lever the turn between two lines, which is read
over the fillet's radius.

**`Arc::via`'s point is held as an end is.** It is written on the path, so
a fillet whose run does not hold it refuses by its name
(`CornerReason::ThroughPointOffRun`), with its place and what to move. The
numbers are its own: how far from the corner it stands and would have to,
and the radius of the fillet that ends at it.

**Order is presentation.** Entries are sorted by distance to the two
anchors, so the first is the corner most plausibly meant. Nothing
branches on it.

**One level down, the candidate.** A corner on arcs may admit two
circles, both overrunning a leg. The entry reports the one nearest to
fitting (`fillet_select::nearest_candidate`), and offers two levers,
each as the value to set and not an amount to add: how far from the
corner each overrun leg's anchor must be, and `radius_at_anchor`, the
largest radius that fits. Each is rendered on the fitting side of its
exact value, so the fillet it names builds past this gate. **For a corner
that was asked for, a radius is named only where it builds**: it is tried
first, against every written point of both sides. Where the one that an
end admits would pass a `via`'s point, the point's own is named, and where
none builds the sentence says to reduce the radius and by how much is not
said. The largest circle tangent to both carriers, which an enclosing
radius is told beside (`EnclosesLegCarrier`), is a bound and no offer. A pair's
recourse is the merge of its corners', taking the largest radius.
