# CAD Kernel — Design Document

Present tense only. Everything in this document is ratified: changing it
is a design decision, discussed with Ev and recorded in the PR that
makes it, and the history behind a clause lives in that PR and in git,
not here. The document leads with the principles; every section after
them is an instantiation and opens by naming the principles it derives
from. Where the code does not meet a rule yet, a *Not yet* beside the
rule says so and links the tracker row that closes it.

**Citations.** A clause is cited by its stable semantic id in brackets:
a section's id (`[tolerance]`), or a clause's within it
(`[tolerance.recourse]`). An id keeps its meaning for as long as it
exists, and a retired id is never reused. Citations across the tree
written before this revision use the old numbering (D1–D10, "the central
commitment", Q1–Q9, `D4 ¶1 (i)`, frontier (c)–(f)): those resolve
against this file at commit `95c77e152a`, and [Old
numbering](#old-numbering) at the end says where each now lives. Update
an old citation as a drive-by when touching the text that holds it.

## Vision

A greenfield B-rep solid-modeling kernel in Rust, built API-first: the
kernel and its programmatic modeling API are the product; any GUI is a
thin client. Code quality and functional style are explicit goals — a
CAD kernel's job is to define what a shape *is*, and the implementation
should read that way.

**Reach goal (shapes the architecture):** native error propagation —
distributions over model parameters propagated through the model to
detect self-intersection and to compute tolerance stackups.

## Principles

The root principle is **functional style**: a CAD kernel's job is to
define what a shape *is*, and the implementation reads that way: values
rather than mutable objects, pure functions rather than hidden state,
data rather than behaviour. The seven principles below are that stance
applied to a solid modeler.

### The model is a pure function `[pure-model]`

> **A model is a pure, replayable function from the values of its free
> variables and a tolerance to its product.** Deterministic, no hidden
> state. The B-rep is a derived value, never a mutated-in-place
> object.

The tolerance ε is one value per run ([tolerance.epsilon]). Whether the
findings of the at-rest checks are part of this function's output is
open ([open.lint-output]).

Everything else is derived. A body is never a source of truth: it is the
evaluation of its construction, and where the two disagree the body is
wrong ([topology.body]). What follows:

- **Error propagation** is the same function evaluated at a different
  scalar type, not a rewrite. So geometry *evaluation* is generic over a
  scalar `T` (default `f64`), and topology stays concrete ([scalars]).
- **Undo, caching and diffing** are free, because models are values.
- **Testing** is property-based testing over parameter space.

*Instantiated in:* [scalars], [topology], [recipe], [operations],
[determinism].

### Intent first `[intent]`

The document records what its author means, and ideally nothing else;
everything the kernel builds is computed from it; and what was written
is checked against what was meant.

- **The document stores intent.** `[intent.stored]` A slot that admits
  more than one value holds a variable, so a number the author wrote is
  a value they can name, share and vary ([variables]). What the kernel
  needs beyond that (a 3-D carrier, a pcurve, a profile's loop) is a
  derived cache of a description of what the thing *is*, certified
  against it ([edges], [recipe.forms]). Derivation runs one way: what a
  cache holds never flows back toward the description. So a swept cap's
  plane is the sketch plane moved by the sweep, and its vertices are
  certified against it, never it fitted to them. An imported file states
  no variables, so adoption recovers descriptions and never intent
  ([import]).
- **Intent is stated one way per kind of statement.**
  `[intent.statements]` Dependency is reading a variable ([operations]);
  location is a placement ([placement]); that two things coincide is
  said either by constructing them as one, which proves it, or by
  asserting a bound, which claims it and is checked ([assertions]);
  what fixes a number that was only drawn is a relation ([sketches]).
  Nothing else carries dependency or intent, and nothing restates what a
  construction already says.
- **Geometry follows the values.** `[intent.geometry]` What the kernel
  builds is decided by margined verdicts on the values ([intrinsic],
  [verdicts]), not by what anyone meant: a coincidence decided Zero
  glues whether or not it was intended. A body is the same whatever
  intent was stated and whichever checks are enabled.
- **What was written is checked against intent.** `[intent.checked]`
  Where the kernel decides something from values that the document does
  not establish, a lint says so; a lint reports and never changes a
  body. The `unproven-coincidence` lint reports each coincidence that
  holds only at the current values. Its author settles a finding by
  saying what they meant, in either way a coincidence can be said: one
  construction, or an assertion that says what was decided
  ([coincidence], [assertions.quiet]). A coincidence no assertion can
  state (between a blend turn's two feet, which only the operation
  computes, or between two radii typed alike) is settled by a
  construction alone. A finding names an edit only after checking that
  the document with that edit made would establish what is missing;
  where none is found, it names the kind of construction and what an
  assertion can say. Today the edit is a mate where a placed copy can
  still carry the relation ([placement]), and otherwise one variable
  read in place of another.
- **What counts as established.** `[intent.structural]` An identity the
  document establishes is one that very likely reflects intent. Today's
  rule: two cells are structurally one when the kernel's own verdict on
  them is zero as a polynomial in the document's variables
  ([coincidence.structural]). The rule may change when a change cuts
  "confirm what I already said with numbers" noise without much more "I
  wasn't warned about a problem in my model"; because glue is decided by
  value, such a change moves findings and never a body.

*Instantiated in:* [variables], [operations], [repetition], [placement],
[coincidence], [assertions], [edges], [recipe], [import].

### Decide on the thing itself `[intrinsic]`

A decision is taken only on unambiguous, intrinsic properties of the
thing it is about.

- **What is meant, not a proxy for it.** `[intrinsic.meaning]` A
  decision reads the property it is about, not one that usually goes
  with it, so a thing with an unusual mix of properties is handled, not
  misread. An edge's selector asks whether its curve is known in
  advance, never where the body came from ([edges]); the census reads
  the cells themselves, never the lines or planes they lie on
  ([topology.census]). Where it matters that two things are exactly the
  same, their content is compared by hash, never their names
  ([assemblies]).
- **What matters, not something contingent.** `[intrinsic.contingent]`
  Nothing is decided on what does not matter to the answer: how
  floating-point arithmetic happened to round, the order things were
  built, enumerated or listed in, the frame something was computed in,
  how a value was spelled, a hash map's iteration order.
- **Don't guess.** `[intrinsic.no-guess]` Where the geometry does not
  determine an answer at the tolerance in force, the kernel does not
  pick one. Today that is the sliver band: a margin between ε and K·ε
  refuses typed where its two readings answer differently, with its
  decision's recourse ([verdicts], [verdicts.bound]).
- **Correct in absolute terms.** `[intrinsic.absolute]` Margined
  comparison is not transitive: a near b and b near c does not make a
  near c. So everything is correct in absolute terms (within ε of what
  it describes), never merely close to something else that is; and
  topology is decided once, by a verdict, after which cells are one or
  apart by topology and nothing re-asks the question from values
  ([verdicts.closeness]).
- **ε is a pointwise length.** `[intrinsic.epsilon]` "Correct to within
  ε" means every point lies within distance ε of where it should; a
  margin is a distance at which that does or does not hold
  ([tolerance.margins]). A quantity that is not such a distance (a mean
  width 2A/P, a mean thickness V/A) decides nothing against ε. ε reaches
  a derived quantity through the points alone: the model fixes a volume
  only as finely as moving every point by less than ε leaves it, and
  whether that is fine enough is for whoever asks to say
  ([tolerance.measure]).
- **Determinism and equivariance** `[intrinsic.invariance]` are
  `[intrinsic.contingent]` applied to the run and to space: the same
  inputs give the same bits ([determinism]); a designed rule commutes
  with rigid motions and reflections ([determinism.equivariance]); and
  an operation's computing frame changes no verdict outside the sliver
  band ([placement.frame]).

*Instantiated in:* [verdicts], [tolerance], [determinism], [placement],
[edges], [identity] (the names' N0,
`crates/editor-core/src/names/README.md`).

### Few kinds of thing, one way to do each `[one-way]`

The system has as few kinds of thing as it can, and whenever possible
one way to do each thing, done in one place and stated in one place. Two
ways of deciding one fact can decide it differently inside the band; two
places stating one fact can drift apart.

- A new kind is introduced only where no existing one is it: an assembly
  is a document, and the kernel has no assembly type ([assemblies]); a
  copy, a pattern and a moved body are all placements ([placement]); a
  pattern is a binder, not an operation ([repetition]).
- Two types carrying the same fields are a sign of a cleaner arrangement
  to find: usually the part they share, named for what it means, is one
  type each kind holds.
- One way does not mean one spelling. A family of authored or stored
  forms is one way when every form is read through one reading
  ([recipe.forms]).

The canonical places are the next section.

### Bad states are unrepresentable `[unrepresentable]`

Before a bad state is handled at run time, ask whether a change of type
removes it, and prefer that whenever its cost stays local
([failure.taxonomy], row 0). Degenerate sites live in argument types,
not behind null checks ([topology.operators]); an empty loop is a
variant, not a sentinel ([topology]); a margin is constructed only
through doors that state its dimension ([tolerance.margins]); a span
borrows the structure it indexes (SPLINE-DESIGN S1); surface and curve
kinds are closed enums ([surfaces]).

**A signature is a claim too.** A generic bound says which types the
code has a meaning for, not which it compiles at. The test is one
sentence per type it admits, saying what the result means there; a type
with no such sentence (a certification at a `Dual`, a search at a `Sym`)
is excluded by the bound, never by a check at run time.

**A conversion between `f64` and a scalar `T`, in either direction, is
always suspect.** It is justified by showing that it is necessary, that
the value cannot stay in the type it was computed in; that it is valid
where it is used, or that it has callers, is no evidence. One that is
necessary says what makes its result true at every type it can produce
(`crates/geom-core/README.md`, DL5.2 and DL5.3).

**A size is a type.** `[sizes]` A length the kernel stores as a size is
a `Size` (not the user-facing `quantity::Length`): finite and strictly
positive. Its one mint is fallible and refuses typed, never panics, and
finiteness is decided there and nowhere else: `decide` stays a sign
verdict, so `decide(+∞)` is `Positive`. At an `Interval` an enclosure
that straddles zero is still a size: it is bounded and not definitely at
or below zero.

Each further fact about a size is decided once, by what makes it a
question ([one-way.places]):

- **A conic's sizes** (a radius, an ellipse's semi-axes) are exact
  `Size`s, with no band, because whether a computed conic exists is
  already its producer's pose decision, or follows from the surface it
  lies on.
- **A surface kind's convention** (a cylinder's or sphere's radius, a
  ring torus, a spindle's sheet) is decided on the run's band where the
  surface comes to exist, and held as a witness that hands out `Size`s.
  No later reader decides it again.
- **A cone's opening** is held as its slope `tan α`, an exact type,
  positive and short of the slope whose half-angle rounds to a right one.
  Where its band fact lives, and at which lever, is open
  (`work/germ/a-cones-half-angle-band-has-no-lever-where-the-surface-is-minted.md`).
- **A builder that computes a size returns `Result`**, and poison flows
  through numbers, never into a stored size. A builder below a predicate
  battery hands back numbers; the entity is minted after the battery
  passes, from its decision (a blend torus takes a token only the
  spine's regularity verdict mints).

### Failure is loud, and its kind is plain `[loud-failure]`

Nothing absorbs a failure: no silent discard, no hidden healing, no
fallback that answers where a method declined, no loosening to make
something pass. Which kind of failure it is is always plain:

- a **kernel bug** panics, as early as it is detectable;
- an **input** never panics: it gets a typed error that names the
  failing check, the entity and the recourse;
- **valid input the kernel has not built yet** gets a typed refusal
  whose standing is `Refusal::Unbuilt`, naming its blocker;
- a **question still open when its allowed work ran out** gets a typed
  refusal that names the cap it reached, and says nothing against the
  input ([failure]).

The conventions that keep this are [failure] and [tolerance.recourse].

### The code is as simple as it can be `[simple]`

The code is as simple as the problem allows. Three instantiations carry
most of the weight:

- **One uniform rule, not special cases.** `[simple.uniform]` Where one
  rule covers what a set of special cases would, the one rule is the
  design. For example, in the names
  (`crates/editor-core/src/names/README.md`): what several members of a
  union hold at once, a face, an edge or a vertex, is named `Merged` of
  all of them, with no rule per kind for picking one; and nothing is
  ranked, so names that do not tell two crossings apart tie.
- **Checks serve the code.** `[simple.checks]` Tests, debug assertions
  and CI are tools for finding defects in the code, not a ritual:
  nothing is added to the code for a check's sake, and no
  representation, stage or decision exists only so a check can read it.
  Where a check needs one, the check changes or goes.
- **Well-conditioned, then exact.** `[simple.conditioned]` Every
  computation is posed so that it is well-conditioned where its result
  is decided, and at `f64` its values are then treated as real numbers:
  nothing charges, pads or estimates float rounding, because handling
  rounding everywhere is complicated and the `Interval` lane exists for
  what must account for it. A quantity that can vanish is a pose decided
  before anything divides by it, and a formula or stored form that loses
  digits is re-posed or re-minted. The one statement about rounding is
  the run's admission check (`crates/geom-core/README.md`, "Float
  rounding").

## Canonical places `[one-way.places]`

The one place each of these is done or stated. A second place for any of
them is a defect.

| What | Its one place | Clause |
|---|---|---|
| The tolerance | one ε per run (`geom_core::Tolerance`); angles derived from it at a named lever arm | [tolerance.epsilon] |
| A topology-determining decision | a named predicate returning a trilean and a margin | [verdicts] |
| A question about carriers | one reading per question | [one-way.readings] |
| The region a carrier, an edge or a face can occupy | its cover | [one-way.readings] |
| f64 rounding, a verdict's lever arm, and the extent it is consumed over | `crates/geom-core/README.md`, "Float rounding" and "Levers and extents" | [simple.conditioned], [tolerance.epsilon] |
| What a decision may do with its answer | lane choice or structural act | [verdicts.consumers] |
| A refusal's recourse | one per decision, carried by the failure as data; its words are rendered from that | [tolerance.recourse] |
| Topology construction | the Euler operators | [topology.operators] |
| What a solid holds at a point, and how two solids meet there | the solid's link, `topo::link` | [intrinsic.meaning], [one-way] |
| The walk round one vertex, and the null edges minted there | `topo::star` | [one-way] |
| A cavity's birth | `topo::insert_void` | [topology.conventions] |
| A body's at-rest validity | the scalar's `finish`, for native and imported bodies alike | [topology.tiers], [import] |
| Contact records across an op | one lineage, one carry | [topology.records] |
| Which description a glued pair keeps | decided once, at the glue | [coincidence.booleans] |
| An edge's geometry | one intensional description; every representation a certified cache | [edges] |
| A locus one chart defines | `Chart`, one (surface, `Pcurve`) form | [edges] |
| A loop's position in its face's chart, and the side of it that the face lies on | its lift, `topo::pcurves::Lift`; code that holds no lift is handed both | [edges], [topology.operators] |
| Re-describing an existing edge | one door; only a mint states a new description | [edges] |
| Dependency | reading a variable | [operations] |
| Location | a placement | [placement] |
| A pose's symmetry and a mate's fold | one `Subgroup` type | [variables.poses] |
| A coincidence decided from values | recorded at the one coincidence door | [coincidence] |
| Whether faces lie on one surface | the act that decided their coincidence, which leaves them on one record | [coincidence.door] |
| Whether a coincidence is structural | that door, and nowhere else | [coincidence.structural] |
| A value authored several ways | a family of forms lowering through one reading | [recipe.forms] |
| Which version of a document a reference means | its content pin | [assemblies.pins] |
| Which document a held value is of | the identity it carries, never its node ids | [assemblies.pairing] |
| A document's validity | `persist::check::validate_document`, at save and at load | [engineering] |
| The frontier | refusals whose standing is `Refusal::Unbuilt` | [failure] |

**What a solid holds at a point is read whole, and from the solid
alone.** It is the solid's *link* there: which directions from the point
lead into its material, which lie in each of its faces, and which run
along its edges. It is the same however many vertices stand at the point,
and no direction that the kernel chose has a part in it. Today a face's
part of a link is a set of arcs, each from one of the face's edges to the
next. *Not yet everywhere in the operations*. A Boolean pairs two solids'
corners by a face's arcs, but classes an edge there by the face's corner at
one vertex
(`work/pointlink/an-edge-beside-a-face-that-no-boolean-divided-is-classed-by-whole-corners.md`),
and refuses a crossing that runs between two vertices
(`work/pointlink/a-run-between-two-vertices-at-one-point-is-refused.md`).
Both the Boolean and the split cut a corner of half a turn or more
(`work/pointlink/a-corner-is-divided-by-a-direction-that-the-kernel-draws.md`).

**A body is finished once.** A door takes finished bodies and returns
one, and nothing downstream gates it again. What a finish has shown is a
fact about its support, so it is carried wherever that support is
unchanged and derived wherever it is not: a face pair's embedding, an
edge's or a pcurve row's certificate, a moved body's verdict (an
isometry changes only where it lies in the session box). A support is
what the check read, and may be less than a face: an edge, two loops, or
one number that sums up a face. A fact that holds at every point of a
region holds on any part of it, and is carried there. A fact that rests
on one place in the region is carried only while that place remains. A
fact that was asked relative to a boundary, or to what two cells share,
is asked again where that has changed. The finish also
completes the body's pcurve rows, so no producer mints rows to close a
body; it derives a missing row and refuses a stale one, never replacing
it. *Not yet at the box scalars* (`Interval`, `Sym`), where a sweep's or
a `⊔`'s result is finished by the operation that consumes it
(`work/boxfinish/delete-the-box-scalar-sweep-leaf-switch.md`).

### One reading per question `[one-way.readings]`

Every decision the kernel takes about geometric carriers is a *reading*:
of one carrier and a point (its distance, side, foot and chart
coordinates); of a carrier pair's *pose* (apart, coincident ±, coaxial,
parallel axes, point touch, line tangent, generic, in band); or of a
pair *outcome* (the section's carrier, C5; its components and their
witnesses; two spans' meetings; a curve's crossings of a surface; where
two curves on one surface meet).

**One**: each question has one reading, which every consumer reads,
because two readings of one fact can decide it differently inside the
band. An outcome takes the pose reading's answer and decides no pose of
its own. A consumer serving fewer pairs matches on the reading's answer
and refuses the rest typed; it never matches on kinds to choose a
method. Which pairs a reading serves is derived from the reading, never
listed beside it.

**A point is placed against a carrier by its distance to the locus that
the carrier stores**: on it by a proven upper bound on that distance, off
it by a proven lower bound. An implicit residual is a proxy for the
distance ([intrinsic.meaning]), so it serves to find roots and decides
nothing. *Not yet*
(`work/honeone/point-to-carrier-distance-is-spelled-seven-times.md`).

**Over the region where the answer is used** `[one-way.region]`: a fact
about two carriers is read over the points that its answer is used for,
taken from the covers of the cells that use it, and never from where a
reader stands. What may then be read again depends on what the fact is.

- **A claim is about points.** One about every point (each point of these
  faces is within ε of that surface) holds over any part of its region,
  and one about some point (somewhere these faces part) over any region
  that holds that point. So a claim may be asked of another region, by its
  one reading. The answers may differ, and each is right for its own
  region: two faces that part over their whole width can lie on one
  surface over a strip of it.
- **A choice is what a result is built from**: which curve stands for a
  section, how many pieces it has. Two choices do not combine, so it is
  made once for the pair in an operation, over everywhere that the pair's
  faces can meet, and is held. A reader that uses less of it takes its
  part and does not choose again.

So whether one surface holds some faces is read over all of those faces,
and how two surfaces meet over where their faces can meet. *Not yet*
(`work/honeone/surface-pair-sections-are-classified-by-tables-beside-route.md`,
`work/honeone/carrier-coincidence-is-decided-by-seven-readings.md`).

**Total**: a reading is one exhaustive match over its kind or kind pair,
with one method fixed per arm. An unlisted arm refuses typed, naming
what it lacks; no arm answers a default value, and a total evaluator's
poison for a kind with no closed form is not an answer.

**Stages, not fallbacks.** A reading may be built of several stages,
always run together in a fixed order and each sound at the reading's
band, when together they prove one rule: a box cull before exact roots,
or the test that a section has no loop at all before the whole reading
that finds where its loops lie. What is forbidden is a method that
decides a different rule, reached because the first declined.

**The rule binds decisions about carriers**, wherever they are taken;
import reads the same readings with the file's own coincidence distance
as the band. What decides nothing about a carrier is not a reading: a
method over a cover or a box, an identity of stored bits no topology
rests on, reading a record already decided. A test oracle is a second
method for the same question on purpose, and nothing it answers is used.

**The region an entity can occupy is a reading**, whose answer is a
*cover*: the carrier's cover met with every trim constraint the reading
proves. A constraint it does not prove adds nothing, and where nothing
is known the answer is a typed `Uncovered`, which has no bounds to read.
Every bound on where the entity is (a box in any frame, a support along
a direction, a distance range, a ball) is a method on the cover and
matches on no kind. A reader grants on a cover only in the bound's
conservative direction, tightens a bound only in the cover's own arm,
and states its own fail-loud direction for `Uncovered`: a pruning reader
takes the box that overlaps everything, a granting reader refuses with
that reason.

Readings live in the lowest crate that can state them: `geom` for one
carrier and a point, `geom-brep` for carrier pairs, `topo` for trimmed
faces and solids, which reach carrier facts only through those two.

## Decisions and verdicts

### Scalars `[scalars]`

*From:* [pure-model], [intrinsic].

Evaluation code (evaluators, derivatives, transforms, measurements) is
generic over a `Real` trait we define. Topology is not: a `Body<T>` is
scalar-free topology arenas beside `T`-valued geometry arenas, and
topology never branches on `T`.

| Scalar | What a value at it means |
|---|---|
| `f64` | the model at one point of its parameters |
| `Interval` | an enclosure of one real, or a box in a chart's own coordinates over fixed geometry: the arithmetic every certified enclosure is computed in |
| `Sym<Interval>` | a value over a parameter box, read through its expression (ERROR-DESIGN E12) |
| `Dual<T>` | a value and its tangent: sensitivity transport, never a certificate (`docs/DUAL-DESIGN.md`) |

- **`Real` cannot decide.** It has no `PartialOrd` or `PartialEq`, and
  every operation is total: poison (NaN, empty) flows through *values*,
  never *decisions*. A formula rounds the same way at every scalar and
  on every platform, so there are no fused operations (`hypot`,
  `mul_add`) and no order-implicit reductions; last-ulp accuracy is the
  price ([determinism]).
- **An `Interval` encloses the true value, or says that it does not.**
  An operation that left its domain marks its result, and a marked value
  is `Indeterminate`, never a decision. Reading a value's ends asks
  whether it was defined on its whole box: `Bounds` answers the ends or
  a refusal, at every scalar, and a marked value's ends are read only
  where the site says why ([unrepresentable]). `CertifiedEnclosure` says
  which scalars may certify.
- **A `Dual` transports a tangent and certifies nothing**, so it does
  not implement `CertifiedEnclosure`, and nothing at a dual is finished:
  a finish there gates the base values ([topology.tiers], DUAL-DESIGN
  DL3). Tangent-space data does not decide base-space topology, so a
  verdict reads the value alone.
- **A sensitivity at a kink is two numbers.** An `f64` tangent is the
  one-sided slopes as the parameter decreases and as it increases, each
  carried by the same rule, and left ≠ right is a kink. Every kink
  convention follows: at an exact tie `min` takes the lesser tangent in
  each lane and `max` the greater, `abs` is `max(x, −x)`, a jump is
  non-finite on the side it jumps, and a slope that rests on an unknown
  one is unknown. At an `Interval` the tangent encloses the
  subdifferential. *Not yet* where a rule reads a spheroid face's edges
  (`work/ovoid/a-dual-enclosure-leaves-out-what-the-spheroids-edge-rule-misses.md`),
  on a sphere face whose edge stands off it
  (`work/nearpoint/a-sphere-face-whose-boundary-stands-off-its-sphere-has-two-readings.md`),
  or on either where the loop's corners part
  (`work/nearpoint/a-loop-whose-corners-part-has-a-rate-that-its-enclosure-misses.md`).
- **What a lane scalar takes from `f64` is a choice, never a claim, and
  the same across the box.** This holds of every scalar that is not
  `f64`; at a `Dual` the box is the neighbourhood its tangent speaks
  for. A *choice* is a discrete selection (a structure, a branch, an
  order), checked at the lane scalar to stay the same over the box, or a
  continuous value that depends on none of the document's variables. A
  *claim* (a frame, a certificate, a verdict) is built at the lane
  scalar from its own inputs and those choices, and is held as the claim
  it is, never as entries a gate would have to read it back from. A
  continuous value that varies over the box is no choice: chosen at the
  nominal values, it is wrong everywhere else, so the lane builds it.
  Where the lane has no closed form to build it from (a solved
  parameter, a fitted image), `f64` may *propose* it, and a check at the
  lane scalar admits it only if every member of the box is then within
  the band (`crates/geom-core/README.md`, DL5.2).
- **So the certified lanes are `f64` structure with a `T` payload.** The
  search for candidates runs at `f64` and is untrusted; the certificate
  is derived and carried at `T`. An operand widened by the box is
  certified as the family it is or refused, never as one surface picked
  out of it.
- **The editor-core evaluation service is generic over `Real` too**, so
  error propagation uses the same memoization, cancelation and per-node
  results as a rebuild, with no parallel path.

### Verdicts `[verdicts]`

*From:* [intrinsic], [loud-failure], [one-way].

**The band** keeps numerical particulars (how arithmetic rounded, the
frame a value was computed in) from making a topological difference. A
length up to ε reads as zero, one between ε and K·ε is indeterminate
(the *sliver band*), and one above K·ε is definite. That forbids
deciding a sign inside the band. It does not forbid asking which part of
the band a length lies in: that a length is not past K·ε is itself
decided wherever it holds.

- **Every topology-determining branch is a named predicate**, returning
  a trilean sign and a margin, generic over `T`. No raw `<` on
  control-flow paths, and no bit-equality, which would be a predicate
  with no margin. So predicate flips are the *only* places topology
  changes. No log of decisions is persisted: the predicates carry it.
- **An instrument represents no tie-break the band forbids it to make.**
  Where its reading would turn on a choice inside the band that its
  answer cannot depend on, it is posed so that the choice does not
  arise: a ray within the band of an edge meets the edge, half a
  crossing for each face the edge bounds, and within the band of a
  vertex it reads nothing.
- **A claim that an author states on a length (`≤`, `≥`, `=`) is in
  doubt only where the band could change its answer.** `[verdicts.bound]`
  `≤` holds where the length is no more than ε past its bound, fails
  where it is more than K·ε past, and is indeterminate between. Short of
  the bound it holds, however near, since Zero and definite both say so
  there. `≥` is the mirror, and `=` is both at once. A question that Zero
  and definite answer differently, as whether there is a gap at all,
  keeps the whole band. A claim on a volume states a tolerance of its
  own, and [tolerance.measure] says how it is read.
- **The sliver band is counted once.** `[verdicts.apart]` The band alone
  says how near is too near to tell, so no allowance taken off a distance
  repeats it. A test of whether two things are apart works from a lower
  bound on their distance. It takes off only the error by which what it
  read may differ from the true geometry, which the test names and
  derives, and asks whether the rest is past the band. It answers *shown
  apart* or *not shown*. A lower bound never shows that things touch or
  overlap, so *not shown* says nothing of the geometry, and at a point it
  is an answer and no refusal.
- **A structural decision in the band refuses typed**
  ([verdicts.consumers]). At `f64` the refusal reaches the user with its
  decision's recourse ([tolerance.recourse]). At a box scalar it unwinds
  to the **subdivision driver** (`editor_core::drive`, ERROR-DESIGN E6),
  which splits the parameter box and replays; a pure model makes that
  trivially correct. Where no smaller box could decide the question, the
  refusal is terminal.
- **K is a policy dial, not a correctness parameter.** It sets the
  refusal rate and the headroom that absorbs `f64` rounding
  ([simple.conditioned]); a formula whose error a vanishing quantity
  amplifies is re-posed, never covered by K. Soundness holds for any K >
  2: at K ≤ 2, two pieces decided at least K·ε apart can both lie within
  ε of one point, and a reading that names the piece a point lies on
  would not be unique. K = 10 is the ratified default
  (`docs/K-REPORT.md`), configured per run like ε.
- **A coincidence is a margined verdict.** Zero glues, definite keeps
  the cells apart, and in band refuses. Nothing is declared; whether
  each coincidence also holds structurally is the `unproven-coincidence`
  lint's question ([coincidence]).
- **Fillet and blend validity is predicates over the inputs, not
  try-and-fail.** Every classic failure is a margin stated before
  anything is built (the radius against the support's curvature and
  against the face's extent, the spine's regularity, the corner's
  configuration), so it refuses typed and diagnosable, and a blend's
  validity can be certified over a parameter box. The same holds of
  shell and offset.

**Closeness is not identity.** `[verdicts.closeness]` Margined
comparison is not transitive, so no decision is inferred from two
others. Cells are one only by topology or by structure
([coincidence.structural]); both are transitive because neither is a
comparison of values. A verdict glues the cells it read, as they stand:
pair verdicts propose which cells may be one and never compose. An act
that makes several cells one keeps one description that holds, within ε,
every cell it moves and the description each moved cell wore, read over
the region each covers. The bound is the operation's: however many acts
one operation runs, each reads the cells and descriptions its operands
handed it, never what an earlier act of it left. Once glued, the cell is
one, and later questions read it whole. A body is valid when every
question its topology poses decides definite, or Zero and recorded.

**What a consumer does with the answer.** `[verdicts.consumers]` A
reading of which special case a geometry is (a class, a pose's trilean)
answers *shown* (Zero), *ruled out* (definite) or *in band*, and in band
means only that the case is not shown. Its consumer is one of two kinds,
and says which.

A **lane choice** picks a form for one certified statement the body has
either way: a pcurve row's class, an edge's rest locus, the kind a wall
or a profile's leg is stored as where one is a special case of the other
([surfaces]), a section curve's formula where both answers give the same
cells. Zero takes the closed form; in band and definite take the general
lane, whose certificate does not rest on the answer.

- It makes no cells one, so it is no coincidence and no finding. But the
  form holds only while the Zero does, so a proof that reads the form
  rests on that Zero ([coincidence.structural]). An edge a chart needs
  only to close on itself belongs to the form.
- It is one reading in two stages, not a fallback, because both lanes
  state one certificate.
- It refuses only where its general lane is not yet written, with the
  closed form's pose as its lever and never a tolerance offer. It never
  ends as a kernel defect at a build.

A **structural act** changes which cells the result has on the answer: a
boolean's glue, a vertex fusion, an edge join, a split's ON verdict, a
section trilean that decides how many curves meet and where.

- Zero acts and is recorded ([coincidence]); in band refuses with the
  decision's own lever, at the reading or at the result's finished-body
  gate; definite keeps apart.
- Where each link of a class of cells reads Zero but no one description
  holds the class, the act refuses with the class's lever, naming the
  worst cell: which link to leave unglued would be a guess
  ([intrinsic.no-guess]).

At rest, only a definite contradiction of what is stored is a defect.

### Tolerance `[tolerance]`

*From:* [intrinsic], [loud-failure], [one-way].

A tolerance says what "correct" means, so there is one, and no entity
carries its own. Tolerances that grow entity by entity as operations get
sloppy (the Open CASCADE model) say only how wrong each thing has
become.

**One number, global per run.** `[tolerance.epsilon]` A linear tolerance
ε, one value per run (`geom_core::Tolerance`, env `CAD_TOLERANCE_EPS`),
shared by all bodies because any two must be combinable, and never
loosened mid-run. ε ≈ 1e-9 m covers microns to kilometres with about
four orders of `f64` headroom at the kilometre.

A tolerance that the kernel refuses stops the run, and is never replaced
by another ([loud-failure]): a run at an ε nobody asked for answers a
question nobody asked. Today's means is `Tol::try_witness`, the door a
program takes its tolerance at, which answers an environment that holds a
refused ε or K with a typed error and commits nothing. The error names
the variable and what the kernel admits there, and the program ends with
it: a binary prints it and exits nonzero, and Python raises it. A
variable that is unset is not a refused one, and runs at the default. Nor
is one that goes unread, since a value stated outright comes before the
environment's and is not checked against it. `Tolerance::init` states ε
and K, so neither variable is read after it. A document whose ε is
committed first states ε alone: the environment's ε goes unread, and its
K is still read, and refuses the run where it is no K or leaves that ε
too little headroom.

**There is no angular tolerance.** An angle means something only through
the displacement it causes at a length (d = r·θ), so a fixed one would
privilege a hidden length scale. An angle is metered in whatever way
makes all geometry correct to within ε: a reading of an angle is right
where what it decides is true of the geometry to within ε, and wrong
where it is not, whichever meter it uses. How one question meets that is
a means, which the code that asks the question owns and corrects.
Today's means is θ = ε/r at a `Lever` r, the reach at which the angle
displaces the geometry it governs (`crates/geom-core/README.md`, "Levers
and extents"), with the second order read too where first order does not
tell what the geometry does.

**The two-tolerance principle.** `[tolerance.recourse]` Two roles are
kernel-wide vocabulary: **ε_precision**, this ε (what gets built), and
**ε_input**, the least precision a user might care about (what counts as
too close to a coincidence when interpreting input). ε_input *is* K·ε, a
synonym and not a third dial. What a user is told is governed by
ε_input: they did not choose which side of a distinction finer than that
they landed on, so no message tells them it. What follows:

- **(i) One message, one recourse per decision.** A **decision** is the
  one question a site asks. It has one story, written once in its own
  levers and shared by all its refused arms, exactly-on and in-band
  alike, with the margin riding the payload as data. Kernel semantics
  keep the distinction; this is message policy, not predicate policy.
- **(ii) The decision is a closed type at its site**, so its recourse is
  an exhaustive match, never a lookup by predicate name. Error variants
  may stay distinct as data.
- **(iii) At import the same role is ε_in's**: the coincidence distance
  the file is read at ([import]).
- **(iv) A definite reading of the refused side tells the same story.**
  A user reaches it by the same move of the geometry. "Definite" means
  the reading certainly lies on the refused side, whether the band, a
  number or a proof decided it. An approximation that stops short of its
  target (a settle, a fit, a projection, a refinement) is read by the
  value it stopped at, and is definite only where that value certainly
  lies there.

**A recourse is a change that would answer the refusal.** So a refusal
offers only what its decision and verdict make true:

- *Move the geometry*, in the decision's own lever: always.
- *Make the two one construction*: where the refused side is a
  coincidence a shared construction would decide.
- *Tighten the tolerance*: where the refused margin is a size the user
  may intend and a smaller ε decides it. It is conditional and carries
  the value the margin gives. It is never offered where the sign is
  already certain, or where only Zero passes, since no smaller ε helps
  there.
- *Allow more work*: where a cap was reached ([failure]). It gives up
  nothing that the run asked for.
- *Loosen the tolerance*: this gives up correctness the run asked for,
  so it is offered only by a limit of the kernel's own approximation
  that nothing else would answer, as a last resort, and says that the
  refusal may indicate a kernel bug.

**Whose fault a stored contradiction is depends on who stored it.** Each
decision says what its refused side is. A side the lever reaches tells
the lever story everywhere. Otherwise the side is a contradiction
between a stored description and its geometry, or one no kernel
construction produces:

- **At the import door it is the file's**, past ε_in: the import refuses
  typed, naming the file, whether the value read was stored in the file
  or derived from it. A sound file that reaches such an ending is a
  kernel bug to fix.
- **Everywhere else it is the kernel's**, because every other door that
  holds a carrier and a face is the kernel's own, and no state is
  reachable only through import ([tolerance.boundary]). It panics
  ([failure]). A verb that takes a user's curve therefore checks it at
  its own door, and refuses there with its lever. *Not yet at rest:* the
  validator, which the import gate also runs, still ends these as a
  typed defect
  (`work/encl/at-rest-stored-contradictions-and-unminted-sides-panic-once-import-validates-everything.md`).

How each door words these is `crates/geom-core/README.md`, "The recourse
rules at each door".

**Chordal tolerance δ sizes an export; it judges nothing.**
`[tolerance.chordal]` Tessellation takes δ per call, chosen freely per
export, and no validity decision reads it. The promise is that every
point of the mesh lies within δ of the true surface, certified by
closed-form deviation bounds (honestly δ + ε, plus the last place of
STL's `f32`). It is a distance and nothing else, as ε is
([intrinsic.epsilon]): there is no angular criterion, because every
contracted consumer is manufacturing-shaped and a certified angular
bound would buy only visual smoothness that δ already buys. A
display-mesh lane, when built, gets its own separately honest criterion
and is never promoted into the export promise. The two stay independent
in the other direction too: the mesher never sizes by ε, and where it
classifies by ε (whether a point is a pole) a flip moves no emitted
coordinate at fixed δ.

**A measurement refines until a predicate over its enclosure resolves.**
`[tolerance.measure]` A certified measurement (volume, area, moments) is
an enclosure, never a number alone, and its width is part of the value.
How narrow it must be depends only on what it is for, so there is one
door, and every caller states its purpose and its work budget at the
call; there is no default. A question names the one quantity that it is
about, and its answer holds that quantity alone: a measurement read on the
way to another is not an answer, since nobody said how narrow it had to
be. *Today's means:* the quantity is part of the question's type, and the
closed-form reading, which has no width to state, stands outside the rule. *Not
yet:* a volume's answer still carries the area, and no question asks for one
(`work/quad/a-measured-area-has-no-width-asked-of-it.md`).

- **A consumer that decides something passes its predicate**: a sign, a
  relation against a bound, or a containment. It is a named predicate
  ([verdicts]), and closed data at the public doors. A sign is read off
  the enclosure alone. The door refines whatever the answer still waits
  on, widest first, until the predicate is decided, no narrower enclosure
  could decide it, refinement stops paying, or the budget is spent, and
  records the decision at every round it asks.
- **A claim on a volume states its own tolerance**, a volume, beside its
  bound. ε says how far a point may be out, and how much volume matters
  is for the claim's author to say, claim by claim. So this tolerance is
  part of what is asked, as the bound is, and no part of what "correct"
  means: nothing else reads it, and the kernel has no default for it (an
  interface may offer one that its user sets). The claim holds where no
  move of the boundary's points by less than ε takes the volume past its
  bound by more than the tolerance, and fails where every such move
  leaves it past by more. Between the two the model does not determine
  the answer, and the kernel says so, with the least tolerance that the
  claim would hold at. *Today's means:* a bound on what such a move
  changes, which is ε times the boundary's area to first order, widens
  the enclosure, and the widened enclosure is read alone, as a sign's is.
- **A consumer that wants the number and nothing else passes a
  resolution**, which for a volume is the boundary displacement that the
  enclosure's width may amount to. That is a sizing and decides nothing
  against ε. The model defines a volume only to ε of boundary
  displacement, so no finer resolution is offered. Whoever would compare the result against
  anything passes that comparison instead, so no decision is made on a
  bracket sized by a guess; the same holds of any bound a kernel
  decision stands on. A reading that only builds such a bound keeps or
  drops what it reads on certified error, and asks no band of its own.
- **An area's resolution is an area.** A ripple lower than ε can multiply
  a surface's area, so no displacement of the boundary answers to a width
  of its area, and ε sets no least one. The area measured is that of the
  surface as the body describes it. What a claim on an area would mean is
  open for the same reason, and the door offers none.
- **The budget bounds refinement, not the reading.** It is a multiple of
  reading the measured surface once, which any answer costs, so no
  budget refuses that. The kernel's own questions draw on the
  kernel's one amount ([failure]). What a measurement spends depends on
  what it asks and on the geometry, never on how its surface is cut into
  faces or how finely a trim curve was fitted.
- **It returns the narrowest enclosure reached and why it stopped.** A
  deciding predicate still undecided there is the one quadrature
  refusal, which carries the enclosure. Where the budget stopped it while
  refinement still paid, that refusal is a cap reached ([failure]).

**A margin is a length, by signature.** `[tolerance.margins]` ε is a
length, so whatever is held against it is one too. Its doors make that
structural:

- **(i) Margins are built only through doors that state the dimension**:
  a difference of coordinates, a norm, a dimensionless quantity at its
  lever, a measure over the lever at which it is a point's displacement.
  There is no raw construction, and no dimension algebra. A site no door
  honestly fits is a finding, not a cast. *Not yet everywhere:* some
  signs are still metered as a mean width or thickness
  (`work/scalar/a-mean-width-or-thickness-is-not-a-distance-margin.md`),
  and the sites still to convert are marked `decide_flagged` and listed
  in `docs/predicate-dimension-audit.md`.
- **(ii) No field's dimension depends on a runtime tag**: kind-dependent
  data lives in per-kind enum variants.
- **(iii) Parameter-space values cross to model space only through
  per-kind metric doors.**

**Every derived cache carries a certified residual bound**
`[tolerance.residuals]` against its description ([edges]), and in a
valid body every residual is at most ε. The `topo` validator checks it,
at `f64` as a conservative estimate and at `Interval` as an enclosure.
Whatever a certificate or a meter reads is a function of the geometry,
so a rigid map moves it only by its rounding width: a vector-valued
bound, for example, is read from the Euclidean norm of each coefficient,
never from a per-coordinate box.

**A miss is a typed error naming the failing check and the entity.**
`[tolerance.typed-failure]` It serves the user and the error-propagation
machinery alike, and it carries the residual's size for reporting only:
no decision reads it back. A typed refusal is never read as a verdict. A
consumer may only take it down a path that decides the question itself.

**Fixed internal units, meters and radians, and a session box of 1 km.**
`[tolerance.units]` No coordinate is larger in magnitude, and geometry
outside the box is rejected at construction. The box and K fix the
smallest admissible ε ([simple.conditioned]): a run below it is refused,
and no refusal offers to tighten below it. User-facing units are typed
newtypes at the API boundary only ([units]).

**Strictness is enforced at the boundary, not relaxed inside.**
`[tolerance.boundary]` STEP import is an adoption stage that brings
external geometry up to kernel invariants *before* it becomes a kernel
body, and what cannot be adopted fails there, typed ([import]). So an
imported body is never distinguishable from a native one: anything
import admits is a state some native construction could reach.
Conversely, a file the kernel exports from a finished body imports, at
the tolerance the body was built at, to a body within ε of it, with the
same solids. A file does not state how its solids meet, so that is
decided again from the values, and a touch the kernel had recorded may
come back only reported ([import]). An op that joins two such solids may
then refuse where it built on the original. *Not
yet:* a staircase of steps each under ε
(`work/importgate/a-kernel-built-staircase-of-sub-eps-steps-does-not-re-import.md`),
a prism folded just past the band
(`work/importgate/an-extruded-prism-folded-just-past-the-band-does-not-re-import.md`),
a bar of straight sides bent on two nearly equal rings, or with a corner or
a slant just past the band
(`work/importgate/a-bar-bent-on-nearly-equal-rings-or-with-a-side-or-corner-just-past-the-band-does-not-re-import.md`),
and a ball or a sloped flare a fraction of ε off the circle it shares
with a bend
(`work/importgate/a-ball-of-ours-a-fraction-of-eps-off-a-bends-circle-does-not-re-import.md`),
refuse.

**ε belongs to the document.** A document records the ε it was authored
under, the application pins the run's ε to it, and an assembly whose
documents disagree is a typed error. Changing it is a recorded
`SetTolerance` edit, handled as any parameter change is: replay at the
new value and diff the verdicts. Any verdict that changed is a typed
error requiring explicit resolution.

## Geometry and topology

### Topology `[topology]`

*From:* [pure-model], [unrepresentable], [one-way], [loud-failure].

The rules a body keeps, which every other crate relies on. How `topo`
keeps them is `crates/topo/README.md`, "The body, its operators and its
tiers".

- **A body is a value of typed arenas.** Topology entities (`Solid /
  Shell / Face / Loop / HalfEdge / Edge / Vertex`) live in generational
  arenas and reference each other by typed ids, never pointers, so a
  B-rep is a plain value: cheaply cloneable, serializable, diffable,
  validatable. It is Mäntylä's half-edge structure, an `Edge` being two
  antiparallel half-edges.
- **A `Body` is never a source of truth.** `[topology.body]` It is the
  materialized evaluation of a construction (an operator sequence; above
  the kernel, a recipe) at some scalar `T`, coherent iff bit-identical
  replay reproduces it ([determinism]). Nothing about it is true that is
  not derivable from its construction (for an imported body, from the
  adopted descriptions and the import record, [import]). So mutation
  exists only as evaluator-internal working state, and to modify a body
  is to derive a successor by further construction.
- **Only manifold solids are represented.** An edge has two faces, and
  what touches does so through *distinct* entities (two vertices at one
  point, two edges on one segment), which is a typed success carrying
  its records (tier 3′). Where more than two sheets meet on a line, the
  material decides the edges, one for each creased sector of material.
  Splitting a touching result into separate bodies would be silent, so
  only an operation the user invokes may do it. A surface with a boundary
  would need an edge with one face, and surfaces joined three to an edge
  an edge with more than two (radial-edge topology). Neither is
  represented, and each is added only if something needs it that is not a
  set of a solid's own faces.
- **Topology is built only by the Euler operators.**
  `[topology.operators]` A small closed set of primitives that provably
  preserve the Euler–Poincaré invariant is the only public construction
  path. Each is atomic (its typed preconditions resolve before an
  infallible mutation, and a failed op consumes no key slots), mints in
  a documented deterministic order ([determinism]), and asserts its
  postcondition: its declared arena delta at every call, and the
  whole-body tier-1 re-derivation once per public door, at the door's
  end. So every public mutation path preserves tier 1, checked wherever
  a caller can see the body.
- **Orientation is one rule, and reversal is exact.** Walking any loop
  in `next` order with the face's outward normal toward the viewer, the
  face interior lies to the left of every half-edge. A face carries
  `Face::sense` (STEP's `same_sense`), which signs its chart normal; it
  is decided where the chart is, from topology or stated by the caller,
  never by a numeric compare or a default. Every "which way is out"
  consumer reads the signed normal. Reversal is therefore exact
  structure: `revert ∘ revert` is bit-identical at every scalar.
- **A face's sense and its loops' lift together say which region it is, and
  one reading on the lift holds the one against the other.** Tier 3 and
  every later reader ask that reading, and code below the lift is handed
  its answer, so that two readers cannot put one face on two sides of its
  loops. *Today's means:* tier 3 reads which way the loops turn (the next
  rule) on every face. Another reader needs the turn only where the surface
  is closed (a sphere, a torus), since there the other side of a loop is a
  region too. On a surface with an open end the other side runs off that
  end and is no face, so a face whose loops are all read to close is the
  region that they enclose. *Not yet:* the embedding walk's window and
  the quadrature read a side by rules of their own
  (`work/quad/the-walk-window-reads-a-cylinder-faces-side-apart-from-the-rotational-lanes-material-sign.md`),
  and the quadrature and the closed forms place a loop again
  (`work/quad/props-and-tier-3-each-derive-a-loops-chart-position-again.md`).
- **Which way a loop turns is read wherever no movement of its points by
  less than ε could reverse it, and nowhere else.** What the loop runs
  back along is left out first: an edge that it runs both ways, or two
  edges that the operation holds as one place. A loop with nothing left
  encloses nothing, and any order it needs is the record's. *Today's
  means* is the certified sign of its area, where that is more than such a
  movement can change; and where it is not, a point that the loop winds
  round and that every edge of it stands ε or farther from, searched for
  from its edges. Of a loop that does not cross itself, such a point
  exists just where no such movement reverses the turn. Where neither
  reads, the reading refuses and says why: two edges that such a movement
  could bring together, no point found clear of the edges, or a loop that
  crosses itself. A loop on a cylinder's wall is read the same way on the
  wall unrolled, laid out so much narrower round the axis that no such
  movement carries a point farther there than it goes in space. The reading
  does not ask how thin the loop is: the finished body's pairs are asked
  that ([topology.census]). *Not yet:* the search misses such a point in
  some thin loops, which are then refused
  (`work/scalar/the-search-for-a-loops-point-misses-pockets-and-moves-with-the-first-edge.md`),
  and on a spline face it misses one in some loops of over a thousand edges
  (`work/scalar/the-search-for-a-spline-faces-point-is-not-proved-to-find-one.md`).
  Nor is it proved that such a point on a spline face is clear of the ε
  that an iso edge's image may be drawn past its own end or short of it
  (`work/scalar/an-iso-images-meets-are-not-held-clear-of-the-point.md`).

**Validity tiers.** `[topology.tiers]` Each tier is what a body at it
promises, and holds the tier before it.

1. **Tier 1, euler-valid:** the structural invariant of every state the
   operators reach, construction scaffolding included.
2. **Tier 2, closed solid:** no empty loops, no valence-1 vertices but a
   wrap edge's tip, and one connected component per shell.
3. **Tier 3, geometric:** each face, edge and shell is what its
   description says it is.
   - Every derived cache is within ε of its description
     ([tolerance.residuals]), and descriptions are **prefer-intrinsic**
     ([edges]).
   - The **material wedge** at every edge is in (0, 2π), but for an end
     (below): **an edge's two faces part**, past the band, on the side
     where the material puts them. Whether their surfaces cross there or
     touch is another question ([edges]), which no body has to answer.
   - **The side is settled, once for every reader**, on which the faces
     and edges meeting at an edge or vertex lie of one another. First
     order settles it wherever they leave along different directions.
     Where two leave along a common tangent direction, tier 3 reads one
     order down; the body is legal there only where that reading decides
     (the tangency is *jet-determinate*), and the side is kept as a fact
     of the edge (an **end**: a cusp or a knife slit) or of the vertex
     (a **tied vertex**). Two edges leaving a vertex along one carrier
     part at no order, so tier 3 keeps no side for them: they are a
     **coincidence**, a touch that only a contact record backs and whose
     sides the gate reads.
   - **One region per face.** A face covers no point of its surface
     twice. Its loops, with the edges it lies on both sides of dropped,
     are its **surface boundary**, and that bounds one region (an empty
     one is the whole surface). Its cycles do not meet, each lies on the
     face's side of every other, and an open surface's ends lie off the
     face. Where a cycle meets itself, the parts of the face beside the
     meeting either overlap, a **crossing**, which tier 3 refuses, or
     lie apart, a **touch**. A reader in chart coordinates reads the
     loops as stored and a chart-free one the surface boundary; none
     reads a turn at a wrap tip. Whether a point lies in a face is read
     by the point-in-face doors alone, on the face's edge curves. *Not
     yet:* two cycles that meet where neither has a vertex pass tier 3
     off the plane, on a spline chart only on a face the region arm
     exempts (`crates/topo/src/one_region.rs` lists them)
     (`work/restfront/check-9-meeting-arms-silent-off-a-plane-and-on-ellipse-spiric-nurbs-edges.md`).
   - **Chart singularities are vertices**: every one in a face's closure
     is a vertex of it, and every wrap edge's tip lies on one. So a
     reader in chart coordinates meets a singularity only at a vertex.
   - **Maximal faces and maximal edges**: nothing at rest that a merge
     or a join would still take ([topology.conventions]).
   - The **orientation invariant**: a solid's faces leave infinity
     outside it, read by the one reader of a shell's role
     ([coincidence.booleans]). A zero-volume lamina is a geometric
     defect.

   Tier 3 finds a touch but does not judge it: it hands each to the gate
   and keeps no fact of it. What it cannot read, it refuses as
   undecided, never passing two parts of the boundary as apart; how far
   apart parts that do not meet lie is the embedding question's.
4. **Tier 3′, pseudomanifold:** the body meets itself only where it says
   so. Contact records are certified in both directions: a record with
   no meeting is refused, and a meeting with no record is never blessed.

**A finished body** (`AtRestBody`) passes tier 3′ against the contact
records it holds. It bundles the body, its records and its verdict, and
the gate is its one constructor, so a reading of a verdict or of a fact
tier 3 kept takes the bundle, never the bare body.

- **A body says where it meets itself.** The places are its **ties**:
  shared edges and vertices, shared point keys (two vertices the op
  knows to be one point), and recorded contacts ([topology.records]).
  Only the op that made a meeting can state it; the gate never infers
  one, and a meeting no tie states is a crossing, and that op's defect.
  The gate confirms each record and reads the sides at every tie. A tie
  it cannot read refuses typed, naming it. *Not yet:* a record of a kind
  the census has no reading for is held on its citation alone
  (`work/heldrecords/a-recorded-tangency-past-the-certifiers-set-is-held-on-its-citation.md`),
  and the sides at a shared point key go unread where the solid holds no
  record
  (`work/embedgate/a-solid-whose-only-ties-are-shared-point-keys-gets-no-sides-reading-at-the-gate.md`).
- **Each solid's boundary is embedded off its ties.** The *embedding
  question* asks this, and it is the one search for an unstated meeting,
  on every surface kind, within one solid and between two. It reads
  everything of both faces but the tie itself, so a tie excuses no pair
  of faces from being read.
- **Two solids of one body share no material, and their boundaries meet
  only at the ties between them,** except where the pieces of a `⊔`
  overlap: that is a finding and no refusal ([assertions]). Taking the
  ties out of a solid's boundary leaves pieces, none of which meets the
  other solid, so each lies wholly outside it or wholly inside. Every
  piece of either is decided outside the other, and where the two share
  an area their materials lie on opposite sides of it. A solid whose side
  cannot be decided refuses, naming both.
- **An op answers only for what it made.** Between solids that descend
  from different pieces of one operand, the cells a door carried
  unchanged keep the meeting they arrived with, and the gate does not
  read them again. The cells the door made are read against the other
  pieces once: a touch is the door's own record, a wall cut where the
  pieces already overlapped is that old overlap (told from a new one by
  reading the operand), and material it added that overlaps another
  piece is a new interference finding, never a refusal
  ([operations.operators]). Nor does anything a `⊔` finds between its
  operands refuse ([assertions]). *Not yet:* a Boolean over a `⊔`
  decides its pieces' overlaps again
  (`work/bypiece/an-op-over-an-assembly-answers-only-for-what-it-made.md`),
  and nothing quiets an overlap of added material
  (`work/bypiece/an-overlap-of-material-an-operation-added-cannot-be-quieted.md`).
  A made cell within reach of a curved face of another piece is said
  undecided
  (`work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`).
- **A solid made of several pieces of an operand is made by the op that
  joined them**, and so is every meeting inside it. Where the pieces
  meet, a tie states it. What the operand left unsettled between them is
  settled there, by a record or by reading them apart, or the op refuses
  and names the pieces. *Not yet:* two curved faces of such a solid that
  a record says meet at one place can touch at another that nothing
  states
  (`work/importgate/two-joined-faces-recorded-at-one-place-may-touch-unsaid-at-another.md`).
- **Its verdict is a fact of the shape**, up to isometry. The session
  box is not, being about where the body lies; nor is which finding the
  embedding question meets first, since it stops there. The refusal
  lists every finding, each in the family of the check that made it,
  with that family's one text and recourse ([tolerance.recourse]).
- **A scalar without certification rights has no finished body of its
  own.** At a dual, a finish copies the base values out, gates that body
  at the base scalar, and returns the two side by side; readings of a
  verdict take the base body.

**The embedding question** is asked inside the gate, once tier 3 has
passed, at every scalar with certification rights and at the band every
verdict decides with. How it is proved is `crates/topo/README.md`, "The
embedding question". *Not yet:* the gate does not ask it
(`work/embedgate/the-at-rest-gate-certifies-embedding.md`), so a body is
not yet searched for a meeting its records do not state, nor one solid
placed outside another
(`work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`).
What it holds to is:

- **Pieces that do not meet are more than K·ε apart.** Pieces that do
  meet are within the band of each other beside what they share,
  whatever their angle, so there the question asks only what still has
  an answer: that every part off what they share is clear of the other
  face, that an edge leaving it stays within the band only as it leaves,
  and that neither face lies wholly within the band of the other.
- **It decides nothing tier 3 decided**, and reads those facts from the
  verdict.
- **A side, and the order it is read at**: a side is read at the order
  of contact, at first order where pieces part at an angle, and one
  order down where they are tangent. How far the lower orders could
  carry them across each other is conceded only within ε.
- **A pair of cells is proved to meet only on what it shares, or shown
  to cross, or split.** A pair that no smaller cell could settle is
  refused at once, naming the contact and the reading the question
  lacks.

**The census reads one number per cell pair.** `[topology.census]` A
finding decides one number per pair of cells (two edges, an edge and a
face, a vertex and a face, two faces), read between the cells
themselves, never between the infinite lines or planes they lie on, and
signed where a face gives a side. For cells that share nothing it is
their least distance. Cells that share a vertex, a point key or an edge
meet there by construction, and the question is whether they meet
anywhere else, so the number is their largest distance over the shorter
cell beyond what they share. A definite number is a legal configuration,
however thin; one in the sliver band refuses (between two operands of a
`⊔` it is reported, [assertions]); a Zero is a coincidence, which the op that made the body glues and records, so a Zero no record
backs is that op's defect. Near what two cells share every pair is
within the band whatever its angle; that neighbourhood is no
coincidence, and the census does not measure its extent. The census
reads cells at a tie, to confirm it and read its sides, and searches
only between the operands of a `⊔`, where it decides what to record.

**Touching is always recorded.** `[topology.records]` A contact record
is a pair of the body's cells, one from each touching shell (or two of
one shell, where a piece touches itself), whose interiors meet, and its
backing: a coincidence an op decided Zero, recorded ([coincidence]). It
carries no operand label, stored granularity or witness. A touch arises
only from an operand's coincidence carried through the op's lineage, or
from one the op decided where cells it minted meet. Between two operands
of a `⊔` the census is the op that decides: it records each touch as an
`unproven-coincidence` finding and leaves the contact record citing it,
so the touch is never decided again. Every op carries records through
one lineage stating what it made of each cell (held whole by the cells
it names, divided, or removed), and records are written by the op that
changes their cells, never re-derived at the gate.

**Structural conventions.** `[topology.conventions]`

- **A solid is one piece of material**: the `Outer` shell around it and
  the `Void` shells of the cavities in its material, which together
  bound that material and nothing else. So a cavity belongs to the piece
  whose material surrounds it, and an island inside a cavity is a solid
  of its own. Pieces that only touch are distinct solids, because
  touching is between distinct entities, and a piece that touches itself
  stays one, over an area too: `(bolt ⊔ plate) ∪ bead` is one connected
  solid whose bolt and plate faces a record holds apart. *Not yet over
  an area:* until the census and tier 3′ read an area self-touch inside
  one shell, an operator whose result holds one refuses typed
  (`work/embedgate/the-gate-has-no-tie-reading-for-two-faces-against-each-other-inside-a-solid.md`).
- **A body is any number of solids, none included.** Booleans, `shell`
  and `split` take bodies and return bodies, so every output is an
  operand, and an operator decides only the meetings between its own
  operands ([coincidence.booleans]). ∅ is a body like any other, never
  an error: union, discrete union, intersect, subtract, split, placement
  and mirror all take it. Only a read of a cell or a point of it
  refuses, because it has none. That a body must exist is a claim,
  stated by an assertion over `solids(x)` ([assertions]). Which solids
  are one part is recipe structure, never body state
  (`crates/editor-core/ASSEMBLY.md`, A2).
- **An amount is a sum over solids.** `[topology.amounts]` How much of
  something a body has (today its volume, its area and its moments) is
  the sum of what each of its solids has by itself, so ∅ has none.
  Solids that touch or overlap are still separate pieces, and each counts
  whole: material that two of them share counts in both, and so does a
  wall. The amount of the merged material is a measurement of their
  union ([operations.operators]).
- **Every cavity is born through one door**, `topo::insert_void`: its
  boundary is a disconnected interior shell whose orientation, census
  participation and containment evidence have that one home.
  Recipe-layer sugar may wrap a producer.
- **No snapping.** Nothing beyond a Zero verdict moves geometry
  ([verdicts]): a merged face keeps one operand's description, and
  nothing in the sliver band is moved. Booleans on independently
  modelled nearly-touching bodies fail loudly rather than guess; the
  resolution is one construction or an explicit repair or adoption
  ([import]).
- **Maximal faces and maximal edges.** A finished body is the unique
  complex with maximal faces and edges over its face partition, up to
  where each closed edge's conventional vertex and each wrap edge to a
  chart singularity sits. So every door that can leave a mergeable pair
  ends with a merge, on a Zero verdict between the carriers and always
  reported, and every door that finishes a body ends with a join of its
  joinable vertices. Merging **never fuses two vertices into one**; the
  record carry rests on it. What member order may decide within one
  n-ary operator is [operations.operators]'s.
- **An edge ends where its two faces' crease changes sign.** Along one
  edge they meet as a convex crease, a concave crease or a tangency.
  Where a crease passes from one side, decided past the band, to the other
  along a curve that they share, and the faces are tangent there and lie
  flat, the point is a vertex of the body and no join removes it. Where
  they do not lie flat, no body is built. A crease that comes within the
  band along a part of its edge, or goes smooth there, has not changed
  sign, and ends no edge: where such a stretch begins is known only as
  well as the band allows, so it has no place for a vertex. Nor has a
  stretch where the reading is undecided ([edges]). *Not yet:* only a
  loft's edges are ended so, and from any other door such an edge refuses
  (`work/loftmatch/only-a-lofts-edges-end-where-their-faces-turn.md`).
- **A cut on a face is there because its author wrote it or because a
  reader needs it.** A seam is a property of a face, not a place on its
  surface, and a wall keeps the cuts its author wrote. The kernel adds
  one in two places only, each a place where a reader would otherwise
  meet a break inside a face: where a carrier is not C¹ by its knot
  structure, and at a chart singularity no authored edge reaches, which
  gets one wrap edge ending there, at a conventional place round the
  axis. That wrap edge is the face's seam. The join never removes a cut
  the kernel added for either reason. Where the kernel chooses how a
  surface is written, it writes it with no such break if the surface can
  be written so. So its choice never decides which faces a body has.

**The frontier is typed and named.** Every unbuilt case refuses with a
message naming its own blocker, and its standing is `Refusal::Unbuilt`
([failure.taxonomy], row 2). So a curved face kind with no boolean arm
refuses naming the pair, never falling through to a containment verdict
a curved boundary can defeat. The prose inventory is
`docs/KERNEL-VERBS.md`; the schedule is the tracker.

### Edges `[edges]`

*From:* [intent.stored], [one-way], [loud-failure].

Topology and geometry live in separate arenas: faces reference surfaces,
edges reference curves, vertices reference points. How `geom-brep` keeps
the rules below is `crates/geom-brep/README.md`, "Edge descriptions".

**An edge stores what its locus is.** Its geometry is an *intensional
description* of the locus. Every concrete representation (the 3-D
carrier, both pcurves) is a derived cache with a certified residual
bound against the description ([tolerance.residuals]), never its peer.
The type is `EdgeDescription<T>`
(`crates/geom-brep/src/description.rs`):

| Description | What the locus is |
|---|---|
| `Intersection { pair, selector }` | a curve of S₁ ∩ S₂, `pair` being the unordered set of the two; the selector picks which curve |
| `Chart(ChartCurve)` | a curve one surface's chart defines, as (surface, `Pcurve`) with a `wrap` flag: seams, iso-lines, splits on one surface |
| `Scaffold(MappedCurve)` | the pushforward of a lower-dimensional entity while a construction runs; never at rest |

- **There is no extensional variant**, for native or imported geometry.
  Import recovers the description a native body would carry, or refuses
  ([import]).
- **The selector asks one question of the geometry: is the curve known
  in advance?** Never where the body came from, so a native body and its
  imported copy carry the same one. Where the curve is known (a closed
  form of the surfaces' contact or crossing, or a curve chosen to lie
  where they overlap in 2-D) the selector is **structural**: that closed
  form, certified through each surface's chart image. Where it must be
  found numerically the selector is a **witness**: the branch through a
  point, which also seeds the marching. A curve no lane can yet select
  refuses typed, naming the lane.
- **A description says where its edge is, and the two surfaces alone do
  not.** Where two surfaces barely part, they are within ε of each other
  over a strip that can be far wider than ε. Every curve in it lies on both
  to within ε, so the pair and a point name no one of them. So a curve that
  has a closed form in both charts is stated in them, at whatever angle the
  surfaces meet. The statement is where this body trims its two faces, and
  every step of the kernel takes the edge to be there. It is no claim that
  the part fixes the place: within ε the kernel may have had to choose it.
  Today's form is one image in each chart. *Not yet* for a line between two
  planes
  (`work/topo/an-edge-between-near-parallel-records-stores-the-intersection-of-a-pair-whose-line-runs-elsewhere.md`).
- **What is measured needs its margin; what is true by construction is
  not measured.** A structural selector's curve is known, so it owes no
  transversality margin, and a construction never classifies its own
  joins by measurement. A witness requires transversality along the
  locus, or, at a tangency of order k, the k-jet's margin at order k+1,
  transverse to the locus. A witness certifiable as neither fails
  loudly, at construction exactly as at import. So does any locus along
  which the faces part past the band to one side at one place and to the
  other side at another. One that is smooth along a part and creased to
  one side elsewhere is a crease (`crates/geom-brep/README.md`, C7); a
  curve that had to be found must still be located along the smooth part.
  A door that makes a locus along which the crease changes sign ends an
  edge at the change ([topology.conventions]).
- **Whether the surfaces cross or touch is read, not stored.** The
  certificate reads it (`Intersection`, or `TangentIntersection` to
  order k), and the description keeps no second record of it. An
  operation that needs the answer reads it, and refuses where it is
  undecided. A curve known in advance is certified, and a body is valid
  ([topology.tiers]), with it undecided. Where a
  face is a fit, it is read from what the face describes
  (`crates/geom-brep/README.md`, C7). *Not yet:* `TangentIntersection`
  and `OnPair` are still variants of their own
  (`work/select/program.md`).
- **Prefer-intrinsic, enforced at tier 3**, because a preference nobody
  enforces drifts silently. Every two-surface edge is an `Intersection`
  whose selector the geometry alone decides, and a witness must certify
  its reading at rest. So the description largely *is* the edge's
  provenance ([identity]).
- **SSI completeness is an interval obligation, not a marching
  property.** Marching finds; subdivision certifies that every branch
  was found, or the call refuses typed. Certification is owed at rest: a
  preview may march uncertified.

### Surfaces `[surfaces]`

*From:* [pure-model], [unrepresentable].

**Analytic kinds are stored as what they are.** Plane, cylinder, cone,
sphere, spheroid, ring torus and spindle sheet are kinds beside `Nurbs`,
never converted to it. Most mechanical geometry is analytic, and two
analytic surfaces mostly meet in closed forms, where two NURBS meet in a
numerical marching problem.

**A kind is a locus with one chart shape.** Its chart, implicit residual
and normal agree at every point, and the kind fixes, with no tolerance,
which chart coordinates are periodic and which points are singular. A
swept locus earns a kind where it is a quadric or one of the torus's
sheets, so that a line meets it in a closed form and a plane cuts it in
a curve kind that exists. The locus is one sheet, in one piece with its
singular points taken out, so a face's surface alone says which sheet it
is on: a cone is one half of the double cone. *Not yet*: a stored cone is
both halves (`work/honeone/cone-nappe-is-decided-in-five-places.md`).
Hence the three less usual kinds:

- a **spheroid** is a sphere stretched along one axis; a revolve mints it
  from an ellipse arc centred on its axis with a principal direction
  along it;
- an **elliptic cylinder** is a cylinder whose section square to its
  rulings is an ellipse; an extrusion mints it from an ellipse arc, and
  from a circular arc swept along a direction that leans out of the
  sketch's normal;
- a **spindle sheet** is one sheet of a spindle or horn torus, the lemon
  or the apple, chosen by the sign of its major radius.

**Between a kind and its special case the choice is one of form**
([verdicts.consumers]). A wall is stored as the special kind, a sphere or
a circular cylinder, where one stands in for it to within ε; everywhere
else, in band included, it is stored as the general kind, which is exact
there. So no stretch and no lean refuses for being slight.

**`Nurbs` is the universal kind.** Any exotic surface is representable,
and a wall swept from a segment with no kind of its own is the exact
rational surface. For a net the kind fixes the *rule* for singular
points: a boundary iso whose control points are all one stored point is
a singularity at that point, decided on the stored values. A constructor
that decides a side collapsed at its band builds it as exactly one
point; a side that is tiny but not one point is a regular chart with a
short edge.

**`Approx` is the approximating kind** (OFFSET-DESIGN O2): a fitted net
carrying the intensional description of what it approximates, singular
by its net's rule. It is geometry like every other kind. The bound
between fit and description is a fact a body holds about a face, so it
sits on that face's surface slot, as an edge's certificate sits on its
edge record. Only a door that certifies or carries one can put an
approximating surface on a slot, and it is read by its support (O5).

**Extensibility:** surface kinds form a *closed enum*, not open trait
objects. Intersection dispatches on pairs, so adding a kind means adding
a variant and letting the compiler enumerate every site it must answer
at. Curves follow the same design: line, circle, ellipse, spiric, NURBS.
(A spiric is one oval of a torus cut by a plane parallel to its axis, in
the torus's minor angle.)

### Import `[import]`

*From:* [intent.stored], [loud-failure], [one-way].

An imported body cannot be told from a native one: no state is reachable
only through import ([tolerance.boundary]). So import *explains* the
file: it reconstructs the intensional descriptions the extensional data
satisfies, which is possible because they are properties of the
geometry, and refuses typed what it cannot explain.

**Two tolerances, two roles.** **ε_in governs interpretation**, what the
data is evidence of. The file declares it part by part, so each part of
an assembly is read at its own (today the
`uncertainty_measure_with_unit` of the part's representation context),
and a call can set one for every part. No question between two parts
reads it: their contacts are decided at ε, which the whole body shares. **ε governs
what gets built.** Healing may move a surface by up to O(ε_in) to make
the chosen interpretation true. That is a reported model change, never a
loosened certification. Data ambiguous at ε_in's scale fails typed
rather than guessing.

**A file states its topology exactly and its numbers to ε_in.** Which
faces meet at an edge or a vertex is not rounded; where each face lies
is. So the body built has the file's topology, each of its faces lies on
the surface printed for it to O(ε_in), each of its vertices lies within
ε_in of its print, and its edges are where those surfaces meet. A
printed curve says which piece of their intersection is meant, and not
where the intersection lies.

1. **Surface recognition**: an imported NURBS within ε_in of an analytic
   surface is promoted to it. Every placement is built by ISO 10303-42's
   own axis construction from the file's ratio vectors.
2. **Edge adoption**: an edge recovers the description a native edge
   would hold ([edges]), having verified that the file's curve lies
   within ε_in of each surface that the file puts it on, and picks out
   one piece of what that description gives. A vertex is read the same
   way: its point lies within ε_in of each surface around it, and picks
   out one corner of theirs. Every cache (carrier, vertex point,
   parameter) is then built from the description by the kernel's own
   constructions and certified at ε; no value the file printed becomes a
   cache.
   - **A vertex is built within ε_in of its print.** Where its surfaces
     as printed meet farther off, which they do at small angles, healing
     moves them. *Not yet:* such a vertex refuses
     (`work/importgate/a-vertex-near-every-surface-refuses-past-the-files-band-from-their-corner.md`).
   - **An edge runs where its surfaces meet between its vertices.** A
     straight edge is then within ε_in of its print too. A curved one may
     stand farther off where its surfaces meet at a small angle, since no
     movement of two surfaces follows a fitted curve. That distance is
     reported. *Today's means:* a limit of ten times ε_in on it, for an
     edge built in closed form.
   - Surfaces that the file's band does not tell apart over the faces
     that meet there do not say where they meet, and a print may answer
     to two pieces or two corners. Both are the file's ambiguity, and
     refuse.
   - Where the surfaces leave a vertex free along a curve, its print is
     all that places it.
3. **Healing**: a relation between surfaces that the topology states
   (those around a vertex share one point, within ε_in of its print), or
   that reads Zero at the file's band (tangent, coaxial, axis-normal,
   two records of one locus), is made exact. The surfaces of each
   connected class of such relations move together and least: by the smallest movement of their
   faces that makes every relation of the class true and keeps each that
   already held at ε. So the file's order decides neither whether a
   class heals nor where it goes. Each move is reported.
   - A class that no such movement within ε_in satisfies refuses. That
     need not be the file's fault: a writer whose vertices stand off its
     own surfaces can state one. So the refusal blames no one, and names
     the ε_in at which the file would read.
   - *Today's means:* one construction for each relation, from a closed
     catalogue, which moves the later record. *Not yet:* the joint
     solve, for the planes around a vertex first
     (`work/importgate/a-corner-of-four-faces-printed-coarser-than-eps-has-no-point.md`),
     then for the catalogue's relations
     (`work/importgate/a-snap-class-whose-solve-moves-a-surface-twice-refuses.md`).
   - Which of several records of one locus is kept is no movement, and
     nothing in the geometry prefers one. So the file's order does: the
     earliest that holds the class of faces moving onto it stays
     (`[topo.one-record.kept]`). A net side whose control points read
     one point is made exactly the first of them.
   - Two records that read *undecided* as one locus, over faces that
     share no edge, stay two records: nothing import builds stands on
     that reading.
   - A relation no construction makes exact, an edge whose description
     the kernel cannot construct, and data no description satisfies
     within ε_in refuse, naming the entity and the lane that would
     recover it.
4. **The shared at-rest gate**: only a body the kernel's own validator
   passes ships, at the tiers a native body passes. Each solid is gated
   on its own body before aggregation, because a whole-body sum would
   let an inside-out solid cancel against its neighbour.
5. **A file's solids are the operands of a `⊔`**: the file sets them side
   by side and says nothing of how they meet. So what lies between two of
   them is found and reported as at any `⊔`, and refuses nothing
   ([assertions]). A touch is decided from values, since no imported cell
   is a construction of the document's variables, so it is an
   `unproven-coincidence` finding ([coincidence]), quieted by asserting
   the gap is zero at the site.

**Records follow the file.** A surface entity the file states is one
surface record, worn by every face of one shell that cites it, and a
record a normalization mints (a knot split's sub-patch) is a record of
its own. Two entities are two records unless healing joins them, and no
comparison of printed values decides which record a face wears. Each
face is certified against its record, and the writer emits one entity
per record.

**A document holds the file that it imports.** `[import.document]` A
file is the text of a construction, as a profile's program is, so what a
document states is the file's content and how to read it. The body is
built from that content again whenever the document is, and is stored
nowhere ([topology.body]). Nothing looks for the file outside the
document ([pure-model]), so a part that is an import builds the same
wherever it is taken, and a newer file on a disk changes nothing until
someone puts it in the document. *Today's means:* an `Import` node, with
its body in a space of its own; a saved document carries the bytes, and
its hash covers them by their own hash. *Not yet*
(`work/export/a-document-cannot-hold-an-imported-body.md`).

**Replacing an import's file says that the same part has been revised.**
`[import.revision]` The edit states which cells of the new file are which
cells of the old. Those keep their names, wherever they now lie, so what
selects them goes on, here and in every document that uses the part.
Whatever the edit does not state is new, and the old name stops and says
so ([loud-failure]). A file's own numbering keeps nothing, because it is
the order in which one writer printed. What is the same is the author's
to say, so nothing is kept unless a person has accepted it, and no check
afterwards disputes it. To put *another* part there is a different act: a
new import, with its readers re-pointed. *Today's means* of finding what
to propose: a new face is offered as an old one where the two lie on one
surface at the file's band, overlap, and are each other's only match.
*Not yet* (the same row).

**Non-goal: feature recognition.** Adoption recovers *what each locus
is*, not *how the body was modeled*. An imported body carries no
parameters, so error propagation has nothing to vary over it.

## Documents

### The recipe `[recipe]`

*From:* [pure-model], [intent.stored].

A model document is a graph of operations over typed variables
([variables]) plus a small expression sublanguage for derived
quantities. The kernel interprets the recipe at any scalar `T`;
user-facing Rust is a *generator* of recipes. Consequences: the recipe
is the save format; recipe node IDs are the substrate for [identity]
naming; every value-dependent branch stays inside kernel code where
predicates are reified ([verdicts]) — user models as generic Rust
functions were rejected because `if width > 10.0` in user code would
silently break interval replay; and structural parameters (hole *count*)
are explicitly distinct from continuous ones (hole *diameter*), so
parameter-driven topology change is stated, not emergent.

**A door judges the document, never one evaluation of it.**
`[recipe.doors]` An edit is refused only for what it writes that no
values of the document make valid: a kind, a read, an id, a cycle, a
written count, a loft's list of sections. What a person writes in
several edits is not judged between them: the steps of a profile or a
path are held as they are written, and whether they make an outline yet
is evaluation's to judge. So is a fault that depends on values, judged
at every binding it runs (each member, each analysis sample, the
nominal). Evaluation reports either as that node's typed error. So the
edit door and the load door admit the same documents, a value edit owes
either door nothing, and no edit is refused for a fault it did not
write.

**A read that an edit of something else has left with nothing to read is
unresolved, and a document may hold it.** `[recipe.unresolved]` What a
read needs of the variable that it reads (that it is still there, that
it is one body and not a family, that it takes as many indices as the
read gives) is a fact about both, so an edit of the variable can make it
false and never touch the reader. That edit lands and reports each read
that it left unresolved. Saving and loading accept the document,
evaluation refuses at the reader for the same reason, and nothing is
re-pointed (REFERENCES DM6).

- **It is worked out from the document and never stored**, so a read
  resolves again once what it reads is back. One function says what a
  read reads, or why it reads nothing, and every door, report and
  evaluation asks that one.
- **A read that an edit writes has to resolve.** An edit writes a read
  where what it stores there differs from what was there, so a list
  stated again writes only the reads that changed in it.
- **Loading refuses only what no edit of something else could make
  false**: today, that ids are minted, that a variable keeps its kind,
  that names are unique and that nothing reads itself. So every document
  that edits can reach saves, and loads to itself.

*Not yet*: a changed index, a deleted one and a picked piece that has
gone leave a document that does not save, and some edits are refused for
the readers of what they change
(`work/refs/a-rank-change-leaves-readers-unsaveable.md`).

**The recipe keeps the form that was written.** `[recipe.forms]` Where
people state the same thing in more than one natural way, the recipe may
hold a family of forms for it: one enum whose variants each keep exactly
the numbers the person wrote, all lowering through one reading that
every consumer goes through. A sketch arc is the pattern: `arc_to` takes
a `Bulge`, `Via` (through a point), `Center`, `Sweep`, `ArcLen` or `End` spec,
the program stores the spec as written, and each lowers to the one
`Segment::Arc` (carrier and sweep) that every reader of a profile reads
(PATHS-DESIGN). That is how an exact authored value and a single
interface coexist. A family is not a second spelling, which is one fact
held in two places that can disagree, or a derived number stored in
place of the one written. A form joins a family only because it is how
someone authors the value, never for the kernel's convenience. Where a
form's numbers name no value it refuses typed, as `Via` does for three
collinear points (`ArcViaCollinear`).

- **The expression sublanguage is total and finite by charter.** No
  recursion, no unbounded iteration, no user-defined functions —
  anything Turing-ish lives in the host-language generator layer
  ([recipe]). Keeps interval/dual replay trivial; nearly impossible to
  claw back once one persisted model uses a loop.
- **Persisted floats round-trip bit-exactly.** Shortest-round-trip
  formatting (serde_json with `float_roundtrip`) for finite values;
  NaN/inf refuse typed (`PersistError::NonFinite`); lossy formatters
  banned; enforced by a save/load/replay-identity test. Replay never
  solves: no edit records a frame (a placement is its mates,
  [placement]), so load re-applies the edits alone, and a saved document
  reproduces its placements bit for bit with no part store in hand.

### Variables `[variables]`

*From:* [intent.stored], [intent.statements], [one-way].

Every slot that admits more than one value holds a variable whose type
suits the slot. How variables are stored is
`crates/editor-core/VARIABLES.md`.

**Kinds.** `[variables.kinds]`

- *Scalars:* `Length`, `Angle`, `Scalar`, `Count`.
- *Discrete kinds:* a side, a half, a sense, an orientation
  ([placement.values]).
- *Poses:* `Point`, `Direction`, `Axis`, `Plane`, `Pivot`, `Flag`,
  `Frame`; and in one profile's coordinates `Point2`, `Direction2`,
  `Axis2` ([variables.poses]).
- *Shapes:* `Body`; `Bodies`, an ordered list whose length is a `Count`;
  `Profile`; and `Path`.
  - A **`Profile`** is 2-D shape whose numbers are read only against
    each other. A sweep reads it with a depth and a slant (an extrude), a
    line in its plane (a revolve's axis, the sign of whose angle is the
    way it turns), a path and a heading, or an axis and a climb for each
    turn (a screw, `crates/sweep/README.md` `[sweep.screw]`). An
    extrude's depth and its slant are each kept in the form that its
    author wrote ([recipe.forms]). Today each has one form: the depth is the signed
    distance between the end planes along the profile's normal, and the
    slant is two slides, how far the far end stands sideways along each of
    the profile's axes, both `0` for a straight extrude.
    Drawn on a `Frame` it may read traces in its plane ("Constructing a
    coincidence"). Drawn on a face's chart it may also hold that face's
    boundary loops as its own: such a loop stores names and no number, and
    is the boundary as it is at each evaluation.
  - A **`Path`** is a planar open chain of line, arc and ellipse arc
    legs whose numbers, like a profile's, are read only against each
    other, written in the PATHS steps with no closing step. A path sweep is the exact
    solid the section sweeps, carried rigidly along the path without
    turning about it: a line leg is an extrude, an arc leg a revolve,
    and a corner is an arc of radius zero. So a section that reaches
    across a corner's axis does not build. *Not yet*: a sweep along an
    ellipse arc leg refuses (`PathSweepRefusal::EllipseLeg`;
    `work/pydoor/a-path-sweep-refuses-an-ellipse-arc-leg.md`). The path's start frame stands
    on the profile: its start at the profile's origin, its start tangent
    along the profile's +z, and its left along the direction `heading`
    names in the profile's plane.
- *Spaces:* `Space`, a coordinate system ([placement.spaces]).
- *Text:* `Text`, a string; and `Font`, the font file that it is drawn
  with ([variables.text]).
- *Threads:* `ThreadTable`, a table of standard threads; and
  `ThreadSize`, one thread of it ([variables.threads]).
- *Selections* of a shape: one cell of a body (`Face`, `Edge`,
  `Vertex`), or the set of them a slot reads (`Faces`, `Edges`).

**Free and defined.** A variable is **free** (a value, its written unit
([units]) and optionally a distribution) or **defined**: by an `Expr`
over other variables, by a selection of a `Body` variable, as a read of
a body (a source, a pick), or as an output of an operation. A `Length`,
an `Angle` or a `Scalar` that one profile's steps read may instead be
**sketched**: drawn, and fixed by that profile's relations ([sketches]).
Poses are only defined, spaces only minted, and a `Text` only free. A
`Font` and a `ThreadTable` are each free, or read from another document
([variables.elsewhere]). A `ThreadSize` is defined, as a row of a table or
by a diameter and a pitch, and an `Expr` reads its lengths.

**A value from another document.** `[variables.elsewhere]` What many
documents share is stated once, in a document of its own, and the others
refer to it: a variable may be defined as a read of a named value of
another document, by a `DocRef` and under its pin ([assemblies.pins]). So
an edit there changes nothing here until the pin is moved, which is a
recorded edit. The value read is one that means the same wherever it is
read, so a pose or a selection is not one, and a body comes through an
instance. *Today's kinds* are a `Font` and a `ThreadTable`.
The program ships some such documents, the standard tables among them,
and a document that reads one builds without a folder. *Not yet*
(`work/lettering/a-word-cannot-be-engraved-or-embossed.md`,
`work/newverbs/a-thread-cannot-be-authored.md`).

**Text.** `[variables.text]` A string means what its font says it means,
and it goes on meaning that until someone edits the font. So a `Font` is
a real font file together with the exact version of the library that
reads it, and the kernel states no rule of its own for spacing, joined
letters or a script. A document holds its font, cut down to the
characters that its author asks for, or reads one from another document.
Nothing looks for a font on the machine. A character that the font does
not have refuses, by name.

*Today's means* is a font reader: a font library built as a WebAssembly
file that is handed the font and the string and can reach nothing else.
It is named by its hash and run by an interpreter, so its version is not
the kernel's, and its answer is the same on every machine. The program
runs only readers that this project has published, since anything
Turing-complete stays out of a document ([recipe]).

A letter's outline is built as the font states it and never fitted
([surfaces]).

A document holds texts and fonts. *Not yet*: a sketch that draws one
(`work/newverbs/a-sketch-holds-text-in-a-font-that-the-document-carries.md`),
a letter with a curve
(`work/lettering/a-letter-of-curves-is-drawn-as-its-font-states-it.md`),
and a font cut down to the characters asked for
(`work/lettering/a-persons-own-font-comes-in-cut-down-to-its-characters.md`):
a document holds a font whole.

**Threads.** `[variables.threads]` A thread's size refers to a table, and
the table's numbers stand there and nowhere else in the document. So M6
becomes M8 by one edit, and every length that follows from the size
follows it. A document holds its table, as it holds its font, or reads
one from another document. A size is a row of the table by its name, or a
diameter and a pitch written out, for which the table still gives
whatever it lists by pitch. A formula reads a size's lengths and never
copies them. A name that the table does not have refuses, by name.

*Today's means* is a table for each standard, which names the source of
its numbers. *Not yet*
(`work/newverbs/a-thread-is-written-by-its-standard-size.md`).

**No dimensioned literal.** `[variables.literals]` A dimensioned literal
stands nowhere, neither in a slot nor inside a formula, because a
written dimension is a value someone may want to change. The constants
are what gives a formula its shape: dimensionless rationals, rational
fractions of a turn, and a lone `0`, which carries no unit and so stands
at any dimension. (`0 mm` is a dimensioned literal, so writing it mints
a variable, VR6.)

**Names.** A variable without a name is read by exactly one slot or
definition, which is how it is spoken. A variable two readers share has
a name the person gave it, and an output is spoken by its operation. A
name is also the mark that a value is wanted for itself.

**Poses.** `[variables.poses]` A pose is only ever defined: read off a
body's geometry (a face's plane, a carrier's axis or centre, a vertex's
point), moved from another pose, constructed over other poses, or an
output of an operation or a placement. So no pose is free and none is
defined from nothing. A construction reads poses of the space it is
built in only, and is in that space; relating two spaces is a
placement's alone.

- **A pose is a frame known up to its kind's symmetry**, a subgroup of
  the rigid motions, the same `Subgroup` the mates fold (A11 (1)): a
  plane forgets motion in the plane, an axis slide and spin along
  itself. A **flag** is a plane, a line in it and the side of the line
  its face lies on, and forgets slide along the line: a face with one of
  its edges, a plane cut by a plane, or an axis with a direction across it,
  whose plane holds the axis and faces that way. A **pivot** is an axis with a
  point on it, and forgets spin: a circular edge, a cone, a torus, or a
  face with a vertex. There is a kind for each subgroup that is the
  symmetry of something a cell determines, alone or with one cell
  incident to it, and only for those.
- **A slot holds its own kind, and reads a finer value by a role** (a
  frame's x axis or origin, a plane's normal), which is part of the
  read. A face reads as a plane and a vertex as a point; no reader takes
  a carrier's reference direction.
- **An incidence between poses is constructed, never checked**: an axis
  in a plane, or a point on an axis, is a construction over one
  variable.
- **A finer pose is built from a coarser one and one more pose.** The
  first is held whole, and the second says only what the first leaves
  open. So it is read as the kind that says just that, and what else it
  says is a fact of the part's shape, which the finer pose does not state.
  Beside an axis that is held, a face says which way the part faces: it is
  read as a direction, and not for how far it stands from the axis. Today's
  means are two. *Where* the second meets the first: a plane cut by a plane
  is a flag, a plane cut by an axis or an axis cut by a plane is a pivot, and
  a flag cut by a plane or an axis is a frame. And *which way* a direction
  points across an axis, which ends the turn about it: an axis taken with one
  is a flag whose line is the axis, and a pivot taken with one is a frame.
  Either refuses where the second says nothing of what is open.
  *Not yet*: a flag cut by an axis, and either use of a direction
  (`work/msolve/a-pivot-and-a-flat-make-no-finer-pose.md`).
- **A direction is one value**, its unit ray, written in a family of
  forms (`[recipe.forms]`). A 2-D direction is an angle, or a ray with
  two `Length` components. A 3-D direction has no ray form yet: it is
  read off a role or spun from one, so every number a 3-D pose holds is
  a `Length` along one freedom or an `Angle` about one.
- **A 2-D pose is scoped to its profile**, as a selection is to its
  body. It is read only by that profile's later steps, a node that reads
  the profile, or a profile drawn on the same frame. An `Axis2` is a
  line of the profile, the same line wherever along it its point sits.
  Where the profile is drawn on a frame, a 2-D pose lifts to a pose of
  that frame's space; a free profile's lifts nowhere (PATHS-DESIGN §1b).

### Drawn numbers and relations `[sketches]`

*From:* [intent.stored], [intent.statements], [one-way],
[intrinsic.no-guess], [loud-failure].

*Not yet built:* this section
(`work/sketching/a-sketch-has-no-constraint-solver.md`,
`work/sketching/the-viewer-has-no-sketcher.md`). How it is kept is
`crates/editor-core/README.md` (W1–W9).

**A number that was drawn is not a number that was meant, and the
document tells the two apart.** `[sketches.drawn]` A person draws
roughly and then says what matters: these are parallel, this is 20 mm
wide. So a number in a profile's step may be **sketched**, which says
that it was only drawn and that something else fixes it. What fixes it
is a **relation**, an equation between measures of the profile's own
pieces: distances, angles, lengths, radii. A dimension in one is an
ordinary variable ([variables]).

- **There is one way to write an outline.** A sketch is a profile in its
  steps, like any other. It gains or loses a relation without being
  written again, and its pieces keep their names whatever is solved.
- **What a step can construct is constructed.** A tangent joint is the
  step's own word. A relation says what no step says, and a claim that
  should only be checked is an assertion ([assertions]).
- **A measure that has a sign or a direction is read with it**, so a
  relation says which side it means wherever it can.
- **A relation is a statement of the document's**
  ([coincidence.structural]).

**What is built rests on nothing unsaid.** `[sketches.fixed]` A profile
with a sketched number that nothing fixes does not build, and neither
does one whose relations say more than there is to fix. A refusal names
the numbers left over, or the whole set of relations that say too much,
and never the last one written. A person who wants a number left where
they drew it says that: it is **held**, a statement of its own that the
editor can write and show, and not a dimension.

**The figure that was accepted is the witness to which solution is
meant.** `[sketches.drawing]` Relations often have several solutions (a
triangle given by its three sides stands above its base or below it), and
nothing in them says which. So the document keeps the **drawing**: the
sketched numbers as the person last left them, and the values that the
profile read then. It is a *witness*, as an edge's is ([edges]): one point
of the branch that is meant. It picks among solutions and never says what
a number is.

- **The solution built is joined to the witness by a homotopy**: as the
  values move from the witness's to today's, one solution moves with them
  from the witness to what is built, and it is proved to be the only one
  near by all the way. Two ways of moving the values can lead to different
  solutions, so the way is part of the rule: today a straight line, for
  every value at once. So what is built is a function of the document
  alone, and never of the edits that led to it.
- **A rough drawing is a witness too**, to the same relations each missed
  by some amount. Those misses are values like the others, and go to
  nothing along the way.
- **Values move and choices hold.** The way an arc turns, or which of two
  fillets was drawn, is written in the step where the step has a word for
  it, and is taken from the drawing otherwise. Evaluation lists each
  choice that only the drawing made.
- **Where two solutions meet on the way, or a choice stops existing, it
  refuses** and says where. It never jumps to another solution, and
  "did not converge" is never a diagnosis.
- **Only an act of the person writes the drawing**: drawing, dragging,
  changing the relations, or asking for it. A changed value does not, and
  no evaluation does. After such an act the drawing holds solved numbers.
- **A document stores what could be computed only as such a witness**,
  where nothing else says which of several answers its author accepted:
  today a drawing, and a pick of one of the places that a name fits
  (`crates/editor-core/src/names/README.md`, N2).

**The solve is part of evaluation.** `[sketches.solve]` It is
deterministic ([determinism]) and its answer is numbers that pass through
the profile's own replay and checks. Today's means is a solver of our own:
exact elimination of what is linear, then Newton's method with an interval
proof.

### Operations `[operations]`

*From:* [intent.statements], [pure-model], [one-way].

A node is an operation: it reads variables and defines the variables its
signature states, a fixed list of named, typed ports set by its variant,
and for a sweep by its motion. A split defines two bodies, a revolve or a
sweep along a screw its body and its axis, an assertion none. A mate or a
value is a constraint of a placement, not an operation.

**Reading is the only dependency.** Nothing consumes anything, so an
operand stays a first-class value after a boolean reads it.

**An operation answers for what it changed.** `[operations.local]` A
result is its operand except where the operation changed it: the cells it
made, divided, trimmed or removed. Everything else that the result holds
is the operand's (its cells, its names, and the facts that its finish
kept), and is neither computed nor decided again. So an operation's work
grows with what it changes and with what lies near that, and not with the
body that it is applied to, and a run of small operations costs the sum of
them. A first finish, and an operation that alters the whole body, cost
the whole body. The means:

- a fact is kept with its support ([one-way.places]);
- a finished body carries a spatial index, so that a search starts at
  the change;
- a name is passed on (`crates/editor-core/src/names/README.md`, N1).

*Not yet:* the index is made whole for each result, by its finish. The
boolean's searches for what meets and its point-in-solid questions start
at it; the finish's own checks and the other operations do not. Most
stages of an operation still walk the whole body
(`work/perf/a-chain-of-cuts-re-checks-the-whole-body-at-every-cut.md`
lists them).

**Bodies and operators.** `[operations.operators]` A body variable is
defined by exactly one construction, one-input operation (a fillet, a
shell, a draft, a split, a mirror), operator over bodies or placement, or as a
read of one of these. The four operators differ only in what they do
where two operands' material meets:

| Operator | Operands | Where they meet |
|---|---|---|
| `∪` union (`Union`) | any number | glues, and merges an overlap |
| `∩` meet (`Intersect`) | any number | glues, and keeps the overlap |
| `−` cut (`Subtract`) | two | removes |
| `⊔` assemble (`Assemble`) | any number | keeps the pieces separate: records a touch, and reports an overlap as an interference finding ([assertions]) |

- **An operator decides only the meetings between its own operands.** A
  meeting inside an operand is never changed by an operator above it
  ([coincidence.booleans]). So `(bolt ⊔ plate) ∪ bead` fuses the bead to
  each part and leaves the bolt–plate meeting a record, and `−`, `∩` and
  every one-input operation act on an assembly piece by piece: `(p ⊔ q)
  − t` cuts both and keeps two pieces, and `fillet(p ⊔ q)` is `fillet(p)
  ⊔ q`. Material an operation adds to one piece that overlaps another is
  a new interference finding, never a refusal.
- **Within one operator, member order is not precedence.** Each glued
  class is decided once, over all the members, before any fold step
  ([coincidence.door]). The written order decides only which description
  a glued face keeps (the first listed that holds) and which step a
  refusal names, and an order that refuses where another builds is a
  kernel defect.
- **Between operators, order is the tree**, and no statement about one
  contact overrides it. A feature-tree list is the façade's sugar for
  the left-nested tree. A tree cannot write every pattern of fused
  pairs: where every two bodies touch, it writes exactly the cographs,
  so not a chain of four in which each is apart from its non-neighbours.

**Selections.** A `Face`, `Edge` or `Vertex` variable, or a set of them,
is a selection of a `Body` variable by `StableName`: a definition, not a
node, stating its body once, resolved by the N5 ladder. A selection
authored at two sites is two variables (the GUI offers the existing
one). Deleting a variable leaves its readers unresolved, typed, never
silently re-pointed.

**Observed values.** A `Measure` defines an *observed* variable, a
function of the built geometry rather than of what was written. It, and
any definition reading it, is read only by an assertion, since a
construction reads what was written. A carrier read in closed form (a
pose, a trace) is what was written, not a measurement.

**The product.** A document has one product slot, which reads a body in
its world space ([placement.world]): `product: p ⊔ bolt ⊔ nut`. A
document whose slot reads nothing has an empty product. Nothing is
derived from which bodies go unread; but what the person made and
nothing uses is a finding: an operation they inserted none of whose
outputs is used, and a variable they named that nothing uses. Being the
product is a use, as is being what an assertion states. What a door
minted on their behalf is a byproduct of what it was minted for, never a
finding of its own.

### Repetition `[repetition]`

*From:* [intent.statements], [one-way].

**Repetition is written.** A document repeats only inside a **binder**
`{k in D: …}`, a scope in the recipe. Its domain `D` is a range `0..N`,
`N` any `Count` expression, or a family's own keys (`k in holes`), and
its index `k` is a `Count` over that domain. *Not yet*: a domain of a
family's keys (`work/refs/a-binder-cannot-range-over-a-familys-keys.md`).
A binder may bind several indices, `{i in 0..R, j in 0..C(i): …}`. It
**yields** names, each a **family** of its kind (a `Bodies` is the family of `Body`), flat and
keyed by the tuple of indices, outermost first. Inside a binder a step
repeats exactly when it reads `k`, directly or through another
definition. No node holds a template, and there is no pattern operation.
A profile's program repeats part of itself with `each k { … }`
(`docs/PATHS-DESIGN.md` §2, *Composition*).

**Containment.** A definition that reads `k` may be read only by
definitions that read `k`, or by its binder's yields. Any other reader
is refused when written, and is unresolved where an edit elsewhere makes
it one ([recipe.unresolved]), so no reader outside a binder silently
becomes plural. A binder with no yield
is refused.

**Reading a family.** A read at a full key is one member anywhere:
`xs[i, j]` of a grid, while `xs[i]` is row `i`. Beyond that, the seat's
kind says what is meant:

- A **list seat** (`union`, `intersect`, `assemble`, a subtract's tool)
  takes a family whole, a family less members it names by key, or its
  members spelled as reads. (`[A, …holes]` splices a family, and
  `[A, …holes less holes[k]]` all of it but one.) So a list that shows a
  family can go on showing the rest of it, whatever its count becomes,
  once one member has been used elsewhere.
- A **one-body seat** handed a family is refused by kind, with the
  recourse `{k in xs: op(xs[k])}`, so "each member" is always written as
  a binder: `subtract(plate, holes)` is one plate with every member cut
  from it, and `{k in holes: subtract(plate, holes[k])}` one plate per
  member.
- An irregular family is its members written out; there is no list
  literal.

**No edit changes which member a read means.** `[repetition.keys]` A
read says which member by its key, and the family's indices can be
nested, dropped or put in another order without the reader being
touched. So a key holds what each of its counts is a count of. Today it
stores each count beside the id of its index, as a member's name does,
and is written and shown by position, `xs[2]`. It resolves where its
indices are its family's, or, at a list seat, the outermost of them,
which is a row. *Not yet*: a key stores positions, and can come to mean
another member with nothing said
(`work/refs/a-left-out-key-re-points-when-its-family-changes-shape-while-unresolved.md`).

**Where an index enters.** Into a placement, an index enters as a slide
or a spin that is an expression over it, or through a mate whose target
is a member of another family (`bolt.axis ≡ holes[k].axis`). No 3-D pose
is constructed from an index; a profile's own points and directions may
be, since the coordinates that they are written with are expressions. So an `Axis` mate with `spin =
scalar(k)·turn/N` is a ring and a slide of `scalar(k)·pitch` a row, and
lockstep is one binder over a family's keys. `Count` arithmetic is exact
and includes `mod`, so a ring's neighbour relation is one statement
(`assert(gap(c[k].r, c[(k + 1) mod N].l) = −b)`). A ring stepped by
`turn/N` whose member spans its step meets each neighbour, the last the
first among them, structurally ([coincidence.structural]).

**Members.** Copies of one body are built once and mapped; a
construction whose scalar inputs read an index is built per member. A
member's names are `Member { (i, j), of }`, keyed by the binder's index
ids and the integers. A definer that refuses at one index refuses the
whole family, naming the index; a read whose index leaves the range is
unresolved and typed, never re-pointed.

**A mirror image is a construction, not a copy**, because a reflection
is not a pose and every pose is proper. `Mirror { body, plane }` defines
a new `Body` in its source's space, its plane a pose of that space. A
symmetric part is `union(body, Mirror { body, plane })`, whose seam is
the plane's face read twice, and a chiral twin elsewhere is a placement
of the image.

**The document stores no preset.** Linear, circular, grid and
bolt-circle patterns and mirroring are the façade's functions, which
write this program, and the GUI recognises one from the program for
display only.

### Spaces and placement `[placement]`

*From:* [intent.statements], [intrinsic], [one-way].

**A part has no location**, so how two parts relate is always stated
explicitly. Every construction is built in coordinates of its own, which
are its space, and **only a placement relates two spaces**. A body on a
face is a construction placed into the space the face's body is in,
against the face by mates and values, then combined; which side of the
face its material lies on is the mates' to say. How `editor-core` solves
a placement is `crates/editor-core/ASSEMBLY.md`.

**A sketch on a face is drawn, not placed.** It is a profile on a frame
read off the face's own geometry, and it and every sweep of it are in
the face's body's space. That frame is the chart a plane placement onto
the face gives, computed by the placement's own code, so the two cannot
differ. Nothing about the face's cells chooses it: a sketch that should
sit at a corner says so in its slides. The sketch may trace faces of
that space ("Constructing a coincidence"), and a sweep of it is tangent
to a traced face by construction where the face's plane and the traced
face's sweep are one construction.

**Spaces.** `[placement.spaces]` A **space** is a coordinate system: a
construction's own, the world, or one `new_space()` mints. The three are
one kind and differ only in what is written in them. A space holds
nothing (no pose, no number, no member list) and offers no origin, axis
or plane to read as a pose; only the values of placements into it read
its axes.

- **Which space a body is in is derived from the recipe alone.** A
  construction is in its own space or in that of the poses it reads, a
  copy in its placement's target, an operator's result in its operands'
  and a one-input operation's in its input's. So every body is in
  exactly one space.
- **An operator's operands share one space**, decided from the recipe as
  a dimension mismatch is. A door that writes a node refuses the
  mismatch (`SpaceMismatch`). An edit or a file that brings one about
  elsewhere leaves the document valid and loadable: the reads are
  unresolved and typed, and each such node refuses at evaluation, naming
  both spaces.

**A placement** `[placement.placement]` reads a **source**, a **target**
space and a bundle of constraints, and defines one body: a copy of the
source in the target under the one rigid motion its constraints state.

- **The source is a body**, of this document or another document's
  product (an instance), read through a `Body` variable that is also
  called a source (`bracket = B`). Several placements share one only by
  its name, and re-pointing them is redefining it (VARIABLES VR4). So a
  sub-assembly is a body written with `⊔` in its own space and placed as
  many times as it is wanted, and no placement's data is repeated.
- **A copy is a body like any other.** It carries every pose, name,
  contact record and census decision of its source, and what reads it
  never sees the placement. An operation reading two copies of one
  source keys each operand's names by the read it came through.
- **Nothing moves a body.** A copy is defined by its one placement, and
  an operation that would move one is a placement. A pattern is a binder
  around one placement ([repetition]).
- **A pick** is a `Body` variable defined as one piece of a copy. It has
  one spelling: the placement and the piece's variable in the source,
  through the placements inside the source down to the first variable it
  reaches. It is a definition like a selection, and unresolved like one
  when the source no longer has the body.
- **Every placement is pinned.** Its mates and values together set every
  freedom, a bundle that leaves one unset is refused at the door, and so
  an unwritten freedom cannot be represented. Zero is always a valid
  value, so the façade writes the constant `0` for each freedom a
  gesture leaves unnamed, and a bundle with no mate is legal. A body's
  symmetry pins nothing: a written value it makes unobservable, a
  placement's or a pose move's, is reported, never refused.
- **A copy's frame is the construction its bundle states**, not a
  variable. The coincidence door reads it by what its mates state and
  replays where they state nothing.
- **Constraints are on equal footing.** One any of whose equations the
  others already fix refuses as an overconstraint, whether or not the
  bundle is otherwise pinned, decided by subgroup algebra (A11 (1))
  without measuring. An equation that the rest already fix says nothing of
  where the copy stands: it relates the shapes of the two bodies. Where
  that relation can fail, to admit it would be to check it
  ([placement.mates]). Where it holds by construction, to admit it for
  that would let a proof decide whether a body builds, and a proof may
  only quiet a finding ([coincidence.structural]). What such a mate would
  add is said by making the first one finer ([variables.poses]).
  Where two copies meet beyond what their mates fix is a coincidence like
  any other, and its recourse is an assertion: a relation the placement
  can still carry is a mate, and one the mates already fix is built from
  a shared variable or claimed, never mated twice.

**Mates.** `[placement.mates]` A mate states a physical relation: it
equates two poses of one kind, modulo that kind's symmetry. One is read
off the source's geometry; the other is a pose that something placed or
built in the target space defines and that does not read this placement.

- **A mate places and never checks**, and holds no number of its own. A
  standoff along a plane's normal is a construction on the target.
- **A plane, axis, pivot or direction mate holds its sense**, same or
  opposed, so there is one place to say it: a side flipped an odd number
  of times in this document is refused, naming the variable and the sense
  to write. A flip inside a copied source is that pose's own. A point mate
  has no sense to hold, and a frame turned over is a `Flip`, which is
  another pose. (A flag's `Flip` keeps its side: the half-turn about the
  line in its plane perpendicular to its own.)

**Values.** `[placement.values]` A **value** sets one freedom the mates
leave, a slide or a spin, to a `Length` or `Angle` variable. Each is
measured so that no reference axis is chosen on either side, and so that
zero says the two spaces agree, up to the orientation, as far as the
mates allow.

- **Where the mates fix one direction and leave the turn about it**, the
  placement writes an **orientation**: one of the 24 ways the source's
  axes lie along the target's, saying where the copy's mated direction
  should point. The **least turn** carries that onto the mated direction,
  and every value beside the mate is read through it. The **spin** is
  about the target's own direction, whatever the contact's sense. A
  **slide** runs along the mated direction, along a target axis as the
  least turn carries it, or along a direction read off a body in the
  target space. A flag mate fixes every turn, and its slide runs along
  the target's line.
- **Where none is fixed**, the rotation is a written chain of at most
  three spins, no two in a row about one axis. Turns do not commute, so
  the author writes the order.
- **Slides sum, in no order.** The copy stands where its mates and spins
  seat it plus the sum of its slides, which are admitted only where they
  are independent and span what the mates leave.
- **What has no answer refuses.** The least turn has none where the
  mated direction is opposite to where the orientation puts it; within
  the band about that one pole the chart refuses, naming the orientation
  to write. So no edit that keeps the target outside that band changes
  what a held value means. A slide along a read direction refuses where
  its value would leave the copy more than the band off what the mates
  leave.

**Datums.** `[placement.datums]` A placement whose source is nothing is
a **datum**: what it places is a bare frame, its one output, and its
mates' near sides are that frame's own roles. The rules of spaces,
bundles and values hold of it as written. A datum is a recipe object the
author places, like a body; a face read in place needs none.

**A turn is decided where it is used.** A datum's frame, like a face's,
decides only its pole, over the session box. Each reader decides the
turn at the points it uses it at, as a placement does over the copy it
carries, and a reader that carries nothing passes the decision on.
Slides bear on no reader's reach, since a slide moves every point alike,
so a datum decides them itself, as any placement does, and never what
reads it.

**The world** `[placement.world]` is a space like any other, the one
every document holds and cannot delete. It has no datum plane, origin or
axis of its own to read: setting a part on the world's xy is written as
values, and axes or a grid a viewer draws are a display aid. Export and
the viewer's drawing compose a body into a space's coordinates through
one door that nothing else calls, and what they produce never re-enters
the model. The **product** is the body the product slot reads in the
world. One document enters another as an instance, a placement of its
product, whose contact records and census decisions are carried with it
and reported once, as that document's.

A plate with a pocket, a rib and a hole, held by a bolt and a nut:

    base   = extrude(profile, t)                       -- in base.space
    pocket = place pocket_tool {target base.space; plane ≡ base.top (opposed);
                                x = px, y = py, spin = 0}
    rib    = place rib_body    {target base.space;
                                plane ≡ (base − pocket).From{pocket}.floor (opposed);
                                x = rx, y = 0, spin = 0}
    hole   = place drill       {target base.space; axis ⟂ base.top;
                                x = hx, y = hy}
    part   = fillet((base − pocket) ∪ rib, edges, r) − hole
    p      = place part     {target world; zeros}
    bolt   = place bolt_doc {target world; pivot ≡ p.From{hole}.rim (opposed);
                             spin = 0}
    nut    = place nut_doc  {target world; axis ≡ bolt.axis;
                             face ≡ p.bottom (opposed); spin = 0}
    product: p ⊔ bolt ⊔ nut

The rib mates to the floor of `base − pocket`, a body in the target
space that does not read the rib, and the `∪` glues it there,
structurally by that mate. The bolt's head on the plate and the nut
under it are each one face pair the `⊔` records, structural by the
mates, and the thread inside the nut is an interference finding that an
assertion quiets. Writing `p ∪ bolt` instead welds the head to the
plate.

**The computing frame.** `[placement.frame]` An operation computes in a
frame chosen so its arithmetic is well conditioned near the geometry it
builds, never in the world's. The frame is a function of what the
operation reads and of nothing else, and is keyed with its inputs, so an
edit that leaves those bodies where they stand in their space moves none
of its bits ([determinism]).

- **The frame is no part of the meaning.** The body up to that rigid
  map, its names and every verdict outside the sliver band are the same
  in any frame. A minted reference direction is a function of the
  inputs, not of the axes, and a census verdict at a `⊔` is the same in
  either operand's frame, or the sliver band refuses.
- **A part's data is what was recorded in the frame it was built in.**
  An operand in another frame is read through their relative motion,
  which is composed through the nearest frame they share and moves none
  of its data. So a reading within one operand is made in its own
  coordinates, and only a reading between two goes through the motion. A
  copy of the data moved into another frame is a cache, and answers a
  reading only where it gives what the record would.
- **A point minted between two operands is held as the claim it is**
  ([scalars]): the carrier it was found on, its parameter there and the
  reading that found it, in that carrier's frame, or in the operation's
  where it lies on no single carrier.
- Where conditioning does not decide, a construction computes in its own
  coordinates and an operation over copies in its first operand's.

### Coincidence `[coincidence]`

*From:* [intent.geometry], [intent.checked], [intent.structural],
[intrinsic], [one-way].

**A coincidence is a margined verdict.** Whether two cells coincide is
decided like any other question ([verdicts]): a margin decided Zero
glues them, a definite one keeps them apart, and one in the sliver band
refuses. Structure decides something else: whether the coincidence holds
across the family of the variables' values.

**Structural.** `[coincidence.structural]` Two cells are structurally
one when the document establishes them as one. Two rungs decide it, at
one door and nowhere else, and a rung may only turn a finding quiet
([intent.structural]).

*The first rung is one construction read twice*, directly or as
projections of it. Being one construction is the equivalence the
document's constructions and statements generate:

- **A mate** states that the two poses it equates, read with its sense,
  are one construction, wherever the placement evaluates. So a wall each
  part builds through the edge of a mated flag, at one angle to it by
  construction, is one construction read over both. A pose a value moves
  off the mate's target (a standoff) is not one with it.

  *Not yet:* a corner that such a wall lays on the mated edge, and a wall
  of a part from another document where an operator reads the two
  (`work/coincide/a-corner-on-a-mated-edge-is-unproven-where-two-parts-are-glued.md`).
- **A traced profile** states a tangency: a piece drawn along a face's
  trace and swept by a motion in the symmetry that face's construction
  states is tangent to the face along the swept curve. One whose frame's
  plane contains an axis of that symmetry is tangent at the crossing.
- **A relation of a sketch** that makes two poses one, or puts one at a
  stated distance or angle from another, states that they are so built,
  as a mate does, wherever the profile builds. One that equates two
  lengths makes no two poses one. *Not yet* ([sketches]).

*The second rung is an identity in the variables.* It evaluates the
construction's own code with every variable a symbol, so each output
carrier is read as the function of its inputs that the code computes,
and no operation describes its outputs a second time. A coincidence is
structural there when the kernel's own carrier-pair verdict on the two
symbolic carriers, or the margin that decided it, is zero as a
polynomial with exact rational coefficients: a theorem for every value
at which the construction takes the decisions it took here (E12).

- **What a proof rests on must hold across the family too.** A decision
  that read a definite sign holds at nearby values; one that read Zero
  holds only where the values make it so. So a proof may rest on a Zero
  only where that Zero is itself such an identity, or is a coincidence
  the lint reads, whose own finding speaks for it. That includes every
  Zero that chose a form the proof reads, even one the margin no longer
  shows, since a form can have a symmetry its construction lacks.
- **Each kind is read modulo its own symmetry**, so the reduction is
  written once and a projection reduces to what it was built from.
  Polynomial identity is an equivalence, so a chain of blocks each built
  on its neighbour's floor closes into a loop with nothing more said.
- **A computed value never re-enters as a constant**: a numerical
  routine's output is one opaque symbol per call.
- It decides only whether a Zero is structural. A margin in the sliver
  band is indeterminate under exact arithmetic too ([verdicts]).

**Constructing a coincidence.** An author gets a structural coincidence
by reading one construction twice. Coaxiality is one `Axis` read twice.
Tangency is a profile that reads another surface's trace in its plane
and continues tangent to it.

**The door and the lint.** `[coincidence.door]` Every coincidence the
kernel infers from values (a boolean's glue, a split's ON verdict that
makes pieces of one result touch, a contact the at-rest census finds) is
recorded at the one door where structure is decided. The
**`unproven-coincidence` lint** checks whether each holds structurally.
One that does not holds only at the current values: the `f64` build
glues it all the same, so no setting changes a built body, and the lint
reports it with the edit that would make it one construction. An
analysis lane, running over a parameter box, sees such a coincidence as
the point it is and escalates there.

- **A row names its cells as the reads they entered the operation
  through**, and their names there, never by a stamp the kernel carries.
  A contact record cites the coincidence that backs it.
- **A reading that only chooses a form** (a lane choice,
  [verdicts.consumers]) infers no coincidence and is no finding.
- **A glued face keeps a record that holds.** Several faces become one
  only where some record they wear holds, within ε, every operand cell
  the faces came from and the record each wore, over the region each
  covers. That record is kept and none is fitted; a verdict decided from
  values moves a face only onto a description it read that face against.
  Two distinct records at rest are two surfaces.
- A table of a construction's output forms is only ever a cache of the
  symbolic evaluation, checked against it, never written by hand.

**Booleans.** `[coincidence.booleans]` The booleans are the four
operators ([operations.operators]), and their operands are already in
one space ([placement.spaces]).

- **Each decides every meeting between its operands at the coincidence
  door**, and a meeting inside one operand is that operand's decision,
  carried. Cells that are one construction read twice meet by the first
  rung, with nothing measured. So `A ∪ A` and `A ∩ A` are `A`, `A − A`
  is ∅, and `A ⊔ A` is an interference finding; and a split's halves
  meet structurally, so `h1 ⊔ h2` records the cut and `h1 ∪ h2` glues
  it.
- **On Zero**, a union, a cut or a meet glues where an arm exists for
  the carrier pair ([topology]'s frontier), keeping one operand's
  description, chosen by a rule that reads keys and never values. An
  assemble records the touch ([topology.records]).
- **In the band it refuses**, and its result holds no pair of cells
  whose one census number lies in band. The finished-body gate decides
  this on the result alone and refuses with the list of what it found
  (`ResultInvalid`), each finding with its own family's text and
  recourse ([topology.tiers]).
- **A shell's role is read from outside it**: off a ray aimed at one of
  its faces, and off the certified sign of its volume where no ray
  reads. A ray that meets an edge within the band counts half a crossing
  for each face the edge bounds ([verdicts]). *Not yet:* it reads nothing
  where one of those faces crosses it past the band from the edge
  (`work/attempts/a-ray-that-meets-an-edge-refuses-where-one-face-crosses-its-carrier-past-the-band.md`).
  It refuses only on two
  faces that do not meet whose crossings lie in band of each other, and
  one that meets a corner or a wedge reads nothing. The volume's sign is
  certified by its enclosure alone, so how thin a result is gets judged
  by its pairs alone. A solid's only shell is its outer shell, which
  only the at-rest gate reads.

### Assertions `[assertions]`

*From:* [intent.statements], [intent.checked].

**An assertion checks and never places.** `Assert { measure, relation,
bound }` (`≤`, `≥`, `=`, the bound a variable) states a relation the
author claims and the kernel checks. It is reported, and never refuses
the build. Its subject may be `min distance(a, b)` between two selections,
decided by ERROR-DESIGN E7's sweep at the bound without computing the
minimum.

**What a part is for is said by its author, and by nothing else.** Some
questions about a part have no answer until its author says what is
meant: which way it leaves its mould, and how much its walls must lean.
Each is an assertion that carries what was meant, and on a part where
nobody asserted it nothing is said, since a direction guessed for a part
that nobody moulds is a finding about nothing ([intrinsic.no-guess]).
Such a requirement is decided as it stands, with no value computed that
arithmetic could then read. Today these are a clearance, and DRAFT-DESIGN
DR6's two: that a body releases along a pull, and that faces have a
least draft.

**Existence is a claim.** Every body seat takes ∅ as a normal body
([topology.conventions]), so that a body exists is something an author
asserts. `solids(x)` counts the solids in `x`: `assert(solids(x) ≥ 1)`
states that it exists and `assert(solids(x) = 1)` that it is one piece.

**The at-rest census is each `⊔`'s door.** It examines the meetings
between that operator's operands, and nothing it finds refuses. An
**arrival** is one operand at one value of its indices, so each member
of a family is its own. Inside one arrival the census decides nothing:
those verdicts are its source's or its door's, carried with it. Between
two it decides each pair once, at the highest-dimensional cells that
touch, a touch of cells bounding those being part of the pair where it
lies in their overlap's closure. It finds:

| Finding | When |
|---|---|
| contact, an `unproven-coincidence` | two cells touch (the gap is zero) and it is not structural; a mate-placed face is |
| flush pair, an `unproven-coincidence` | two faces on one carrier face the same way and share boundary but no interior, and nothing establishes it (a flag mate, or offsets written with one variable, would) |
| interference | the two materials overlap (the gap is negative over one connected region) |
| could not look | the census has no lane for the pair, or reads it in the sliver band |

So no outcome of the census is silence. A finding belongs to the `⊔`
whose census decided it and is reported once there, however many times
its body is placed or read, and a `⊔` the product does not read is
checked all the same.

**What quiets a finding.** `[assertions.quiet]` A holding assertion
quiets a finding when it says the same thing, and speaks for nothing
else, so a new contact or overlap is loud until something says
otherwise. Saying the same is, in the measures of
ERROR-DESIGN E3:

| Finding | A holding assertion that says it |
|---|---|
| contact | between the finding's two cells as its record carries them, whatever their dimension and wherever they lie: `offset = 0` over two flat faces, and `min offset = 0` where one is round, or an edge or a vertex (`max`, where the far side is what touches, as between two rods nested) |
| flush pair | `offset = 0` over the two faces, read on their sides |
| interference | `offset ≤ b` or `= b`, `b` negative, over an opposed pair of faces that bound the overlap (for a round one, the `min` or `max` that its contact is said by), where every face bounding it lies between the carriers of an asserted pair |
| poses that coincide (a centre on an axis, a vertex on a split's plane) | `offset = 0` between them |
| two axes that are one | `offset = 0` of either face's stretch of its own axis from the other axis |
| two axes that meet | `min distance = 0` between the axes |
| more pieces than stated | `solids(x) = n`, `n` the count found |

- An assertion about two bodies meeting reads the offset's output
  directly and admits only values of the finding's sign. A contact, a
  flush pair, coinciding poses and meeting axes are quieted by `= 0`
  alone: a bound there is a tolerance, not the statement. A distance between
  parts has no sign, so it quiets no contact.
- Over two flat faces only the bare offset says a finding. A face that
  leans can have a `min offset` below 0 beside the other, where nothing
  overlaps.
- An offset reads each face's material side, so a tangency between opposed
  faces (a rod resting on a plate) is a contact it can state. It reads
  bodies of one space, so it quiets only findings between those.
- An overlap the kernel cannot bound is loud, and nothing quiets it.

**Families.** An assertion about each member is written once, inside a
binder over the family's keys ([repetition]). An overlap between two
members is quieted by one reading two of them: `c[k]` and `c[(k + 1) mod
N]` for neighbours in a ring, or a binder over two indices for all
pairs.

### Identity and naming `[identity]`

*From:* [pure-model], [intrinsic].

Every topological entity carries a typed **birth record**, the operator
and its argument keys, from the moment it is created. Kills remove it
with the entity, survivors keep theirs, reparenting is not a re-birth,
and the validator enforces it both ways. The parametric layer builds its
stable references on top of it (NAMING-DESIGN).

**Naming is localized to reified predicate flips.** Topology is a
function of the recipe, and can change only where a structural parameter
([recipe]) changed or a trilean predicate ([verdicts]) flipped. Within a
flip-free region, replay is history-identical and lineage-scoped keys
make name resolution provably trivial. At a flip, the predicate itself
names what changed and why. So resolution is trivial where provable and
a loud typed failure carrying the flip's diagnosis where not; cleverer
re-binding exists only as ratified opt-in policy.

### Assemblies and document identity `[assemblies]`

*From:* [one-way], [intrinsic.meaning], [pure-model].

The rules here bind every component. How `editor-core` keeps them is
`crates/editor-core/ASSEMBLY.md` and `crates/editor-core/IDENTITY.md`.

- **An assembly is a document.** `[assemblies.document]` Its leaves
  instantiate other documents, it uses the same node, edit, naming, undo
  and memo machinery as a part, and its evaluation is one kernel `Body`,
  generally multi-solid: the kernel has no assembly type. Which solids
  are one part, and which mates hold, is recipe structure, never body
  state, and fusing copies is an explicit boolean, never implied.
- **A reference pins content.** `[assemblies.pins]` A cross-document
  reference is a `DocRef`: a `DocumentId`, which says which document and
  survives every edit, and a `ContentPin`, the SHA-256 of the document's
  canonical semantic bytes, which says which version. So an edit to the
  referenced document never retargets a reference: a document is served
  only when its bytes hash to the pin, and moving a pin is a recorded
  edit. The memo is then a pure function of the document. Whether a
  store still holds the pinned bytes is the mounting session's question,
  and a folder's store only grows, so a pin it served once it always
  serves.
- **A held value names the document it came from.**
  `[assemblies.pairing]` An evaluation, a solve or a pick carries the
  identity of the document it is of, and a door that takes it together
  with a document refuses a mismatch, typed, before reading anything of
  it. Node ids cannot decide this: they are minted from the edits that
  inserted them, so two documents built from one recipe carry the same
  ids. Whoever holds a bare node id asks the document in hand whether it
  is foreign, deleted or live.
- **Saving keeps identity; forking is its own act.**
  `[assemblies.saving]` Identity is the document's, not the file's.
  Saving at a path keeps the id, and refuses where that directory
  already holds the id under another filename. Saving as a new document
  mints a fresh id, and every inbound reference stays on the original.
- **Split and inline are pure.** `[assemblies.split]` Moving content
  into a document of its own, and back, is a pair of refactors that
  compute no frame and return values plus edit lists.
  Split-then-evaluate equals the unsplit evaluation at structural
  identity, and at name-resolution identity up to the instance's mark.
  Inline-of-split, with the identity placement it lands flattened into
  its target, returns the document split was given, up to minted ids and
  order.

### Units `[units]`

*From:* [intent.stored], [unrepresentable].

**Inside the kernel, numbers are raw `T` in metres and radians.** The
public API takes newtypes (`Length`, `Angle`, …, the `quantity` crate)
that convert on entry. They are hand-rolled because about five
quantities are needed, not the SI lattice, and `uom`'s generics fight
the scalar parameter.

**A stored value always names its notation.** A document records what a
person *wrote*, so it can be read back that way. Every free continuous
variable's value therefore carries a display unit, a row of
`quantity::UNITS`, which is presentation metadata: no part of expression
identity, keys or evaluation. It is not optional, so a value never
declines to say: a `Scalar` names the dimensionless row (`ONE`), and
`Count` needs none, being an integer and not a quantity. A value
crossing into a document carries the unit it was written in, spelled
`quantity::WrittenLength` or `WrittenAngle` in the library.

## Failure, determinism and engineering

### Failure `[failure]`

*From:* [loud-failure], [unrepresentable].

**The kernel panics on kernel bugs, and only on kernel bugs.** Those are
two rules over disjoint states:

- **A state only a kernel bug can reach MUST panic**, as loudly and as
  early as it is detectable. Downgrading one to silence, or to a typed
  error, launders a bug into a supported outcome.
- **No input should be able to lead to a known panic.** Bad input is not
  a kernel bug, so every failure a correct kernel lets input reach is a
  typed error.

So a panic is never a refusal: it reports that a bug has already
happened. Read a *firing* panic as evidence of a bug, never a panic in
the source as a defect to remove. A check that fails on the kernel's own
result reports a bug even though some input triggered it.

**Every search ends: never a hang.** A limit on work belongs where the
length of the work cannot be told from its input. Such work is a
**search**: it refines, or goes on trying, until something settles. A
**question** is a search that runs inside no other, with all that it asks
on the way, and it has one limit on its work, its **cap**. A loop that
asks questions, and whose length the input does not fix, is itself a
search. Work whose amount the input fixes has no limit, such as reading
each face once, and nor has the number of questions that a model raises,
so a model is not refused because there is much of it. (One question may
be about a whole body, as whether it passes through itself is, and a
large enough body can still reach that cap.) A question that ends neither
answered nor with its reading wholly in the band says which of two things
stopped it:

- **A cap was reached**: the allowed work ran out while refining still
  narrowed the question, so more work may answer it. The refusal names
  the cap and carries what was reached.
- **Refining had stopped narrowing it**, so more work would not help.
  This is a limit of the kernel's own approximation
  ([tolerance.recourse]). A search that cannot tell the two apart says
  this one.

**A cap decides whether there is an answer, never which.** Nothing is
built from what a capped search had reached, and nothing is built
differently because it was capped. So raising a cap can turn a refusal
into an answer or narrow an enclosure, and can do nothing else. A bound
whose spending picks a value, a route or a construction, or sends a
search on another way, is part of the construction, and is no cap: its
docs say so, it is a constant in that search's own steps, and no work
factor scales it. So a spent cap ends the operation, as a stop does, and
nothing goes on another way because of it.

**Whoever asks a question states its cap.** The kernel states one amount
for every question that it asks itself, times one work factor, which the
call states and the document does not record. A caller who asks for a
measurement states that question's own ([tolerance.measure]), and no
factor reaches it. Two questions share no cap, so none is refused for
another's work.

**Work is counted where it is done, in one unit**, so that no search can
leave out what it does and a cap stands for time, to about an order of
magnitude. It is a count and never a clock, so whether a question is
answered does not depend on the machine. It depends on the question alone:
a result kept from before is charged once in a question, known by its
content, at what it costs from nothing.

**How long a run may take is its caller's to say**, by stopping it or by
stating a total of work. Either leaves the run unfinished and refuses
nothing ([engineering], Cancelation).

*Today's means:* one for an operation on intervals, two for a test of a
number against the tolerance, and at least one for each round of a search;
4 billion for a question of the kernel's own, which is about 100 seconds
on the machine that it was measured on.

*Not yet:* each cap is still a constant of its own, in its search's own
steps. A stop is heard only between a document's nodes
(`work/doctail/a-long-operation-reports-no-progress-and-cannot-be-cancelled.md`),
and no caller can state a total. The offset surface's fit is the one
question whose caps read the factor and whose refusal says that a cap was
reached. The other caps
are constants: some refuse by a name of their own, and some leave a
question undecided for the caller to refuse or to read another way. Some
of them can still move an answer once spent, or may:
`work/scalar/a-reached-cap-has-no-typed-refusal-of-its-own.md` ("What the
reading finds") keeps the list, as far as it is read. Among them is the
reading of an edge's contact, which the check at rest passes undecided
(`work/scalar/a-body-stands-whose-edge-check-4-ran-out-of-work-on.md`).

**Every public mutation path preserves tier 1, checked at every
observable boundary**, which is what makes "no known panic" hold on a
stored body. The check runs once per public door ([topology.operators]).
How each kind of mutator meets it is `crates/topo/src/euler.rs`, and
what holds a surgery scope closed is `crates/topo/src/surgery.rs`. An
instance's graft, which can be refused part-way, transplants into a
fresh body and commits only on success, so a refusal leaves the caller's
body as it was.

There is essentially no unsafe Rust outside vetted dependencies.

**The bug-vs-invalid-state taxonomy.** `[failure.taxonomy]` Silent
discard is never an answer: a state that cannot occur is announced, not
swallowed.

| # | State class | Mechanism |
|---|---|---|
| **0** | **Can this state be made unrepresentable?** Asked of every state, before the rows below | **change the type** |
| 1 | Reachable by input, **invalid** | typed error |
| 2 | Reachable by input, **valid but unbuilt** | typed error, standing `Refusal::Unbuilt` |
| 3 | **Value-domain degeneracy** | poison: NaN / empty |
| 4 | **Kernel bug**, observable in a branch | `unreachable!` |
| 5 | **Kernel bug**, detectable only by re-derivation | `debug_assert` |
| 6 | Reachable by input, **still open when its allowed work ran out** | typed error, standing `Refusal::Capped` |

- **Row 0 is a question, not a class**, and a state filed under any
  other row owes the reason row 0 did not apply. The answer is yes when
  the change is local to the type and its constructors, and no when it
  propagates into signatures that do not otherwise care (a brand
  lifetime on `Body` would reach every signature naming a body). A "no"
  is a complete answer.
- **Row 1 takes what the input decides**: an invalid value, a file's
  contents, and a key the caller passed that does not resolve, which is
  never the variant a torn body would raise. It also takes a precision
  limit the model controls, which ends on its own lever, and the
  *terminal* indeterminates: a `Value` margin in band, or an `Enclosure`
  wholly inside it, is a statement about the input and takes its
  decision's recourse ([tolerance.recourse]). An indeterminate that a
  smaller box may cure (a straddling `Enclosure`, an `Invalid` from a
  domain clamp, but never a NaI) unwinds to the subdivision driver and
  is not reported as invalid input.
- **Row 2 is a typed standing.** Each refusal type a valid input can
  reach states every variant's class in one exhaustive method of the
  shared `Standing` trait; names carry no class. Where only a payload
  field tells two classes apart, that field is the cause, or the variant
  splits. `Limit` is row 1's, a precision limit no tolerance moves. *Not
  yet:* the code has neither the trait nor `Unbuilt`, and row-2 arms
  stand `Limit` (`work/standing/row-2-is-a-typed-standing-in-code.md`).
- **Row 3's poison flows through values**, never through decisions
  ([scalars]).
- **Rows 4 and 5 split on re-derivation, not on cost.** `unreachable!`
  is for a state that, on the best current understanding, only a kernel
  bug reaches: a failed lookup of a key minted or proven live in the
  same call, or a failed read through a record a tier-1-valid body holds
  (a torn body). Its message says why the state cannot occur and carries
  the values a reader debugging it would want. `debug_assert` is for a
  check that *re-derives* an invariant.
- **A row-5 check's absence never changes what ships.** A check whose
  removal would ship a wrong result (a validate over a boolean's result)
  is therefore row 4: it runs in release and panics.
- **Row 5 also serves as a tripwire**, a check whose failure *probably*
  indicates a bug. An input-reachable failure still gets its row 1, 2 or
  3 answer, and preferably a reported value instead of a tripwire. Each
  such assertion documents its calibration in-file (the population
  measured and the margin observed), so that a firing one reads as
  evidence.
- **Row 6 is not row 2**: the way through is built, and more work takes
  it. However high a cap is, some input reaches it, so the row never
  empties.
- **At the Python boundary**, `pncad-py` validates anything the Python
  layer can trigger into a typed error before the kernel call, so
  nothing a caller passes reaches a kernel panic.
- **The lints hold this**: `panic`, `todo` and `unimplemented` are
  banned across the workspace, and `unreachable` is not.

### Determinism `[determinism]`

*From:* [pure-model], [intrinsic].

**Same build and same inputs give bit-identical outputs.** A body's
storage (the order of its arenas) is part of the input: outputs are not
promised identical across two storages of one solid, and claims across
storages are made on the structure, or as computed bounds.

- **No hash-map iteration order may influence geometry.**
- **Transcendentals come from the pure-Rust `libm` crate.** System libm
  differs across platforms in the last ulp, which is enough to flip a
  marginal predicate.
- **Replay holds with kills in the history.** Identical histories replay
  bit- and key-identically, kills included. Two different histories
  converge per arena: a balanced kill/make pair re-converges its arenas
  (`crates/topo/src/euler_ring.rs` says when), and an unbalanced one
  offsets the killed arenas' cursors for good, while untouched arenas
  stay aligned.
- **A bit-key is a proof.** Any derived artifact keyed by the bit
  content of its inputs transfers across rebuilds by equality, with no
  dirty flags.

**Deterministic parallelism** comes in two shapes, so that no thread
schedule reaches a result:

1. **Indexed parallel map**: results are written to slot *i* of a
   pre-sized buffer. Combination is positional, not arithmetic.
2. **Fixed-shape reduction**: the map, then a *sequential* fold in the
   slots' own order, or, where that fold profiles hot, a fixed-arity
   block tree with a named chunk size and a documented combine order.
   Floating-point sums and minima never go through
   `par_iter().reduce()`, whose tree depends on the schedule.

Euler-operator sequences stay serial.

**The GPU draws and never decides.** Rendering, LOD, ID-buffer picking
and uncertified preview evaluation may run there, because nothing they
produce re-enters the kernel. Certified tessellation, export meshes,
booleans, SSI, predicates and everything on arenas stay on the CPU, for
rounding control, `f64` and portability (PERF-PLAN §3.2, re-checkable
facts).

**Semantic equivariance where it is free.** `[determinism.equivariance]`
Kernel constructions and selection rules should commute with rigid
motions *and reflections* in ℝ, unless that is provably impossible or
costs something real. So a designed rule has no left hand and no
absolute-orientation tie-break, and prefers intrinsic quantities (arc
lengths, distances, angles) over enumeration order. Where a symmetry
that swaps the candidates makes equivariance impossible, fall back
deterministically and document the residual. This is not bitwise `f64`
equivariance, which fixed evaluation orders forgo. *Not yet audited:* do
not cite the kernel as equivariant without checking the claim at the
site in question.

### Engineering conventions `[engineering]`

*From:* [one-way], [unrepresentable].

1. **Encodings are tagged, without sentinels.** An internal byte or key
   stream that mixes kinds is a tag byte plus a typed payload, never an
   in-band magic value, so collisions are unrepresentable.
2. **Save and load share one validator.** Every document check that does
   not depend on direction lives in `persist::check::validate_document`,
   invoked by both doors, so a document that would refuse to load cannot
   be saved. The wire keeps only what is load-only (parse and position
   errors, the canonical-set rule).
3. **A stale shorter matrix never gates a merge.** A merge-gating checks
   watcher asserts a minimum green-row count equal to the current full
   CI matrix, bumped in the PR that grows it. The change filter that
   scopes a run (`scripts/ci-filter.py`) fails closed: anything it does
   not recognise runs the whole matrix.

## Layering

Each layer depends only on the layers below it. What a crate holds in
detail is its own README's or its crate docs' to say.

| Crate | Contents |
|---|---|
| `test-utils`, `source-scope`, `speed-reference` | Test and CI scaffolding, never in what ships: the fuzz harness and shared lexer, scope questions about Rust source, and the runner's speed reference |
| `interval-transcendentals` | The interval scalar's backend: proven per-function libm error pads, certified against MPFR. A separate workspace on purpose, so its gmp-backed oracle never enters the kernel's graph |
| `geom-core` | The `Real` scalar trait and its scalars, points, vectors and transforms (written here, fixed-dimension), the predicate vocabulary, `Tolerance`, root finding and bisection, spline hulls |
| `bvh` | A deterministic AABB tree. It prunes and exact predicates decide. Below the geometry crates so that SSI can use it |
| `geom` | Analytic and NURBS types, their evaluators, and the readings of one carrier ([one-way.readings]) |
| `geom-brep` | The B-rep geometry layer: edge descriptions and certified caches ([edges]), pcurves, SSI and the carrier-pair tables, mass properties, offset surfaces |
| `profile` | 2-D sketch profiles: the PATHS authoring algebra, the program it records, and its validation |
| `topo` | Arenas, entities, Euler operators and surgery, the validation tiers, the readings of a body, splitting, booleans, the census and contact records, shell, draft |
| `sweep` | Solids from profiles (extrude, revolve, loft, sweep, tube) and the blend family (fillets, chamfers) |
| `verbs` | The kernel's verb vocabulary as data: one payload type per run door. A layer guard keeps serde and recipe types out |
| `mesh` / `stl` | Certified tessellation with source-`Face`/`Edge` back-references; STL export |
| `step-export` / `step-import` | STEP (AP214) analytic-subset export, and its import as adoption ([import]) |
| `quantity` | Typed quantities at the API boundary ([units]) |
| `text-outlines` | A string in a font as outlines, by the published font readers, which it carries as files and runs in an interpreter ([variables.text]). It depends on no other crate here |
| `font-readers` | The sources of those readers, and the call between them and the kernel (`font-readers/CALL.md`). A separate workspace on purpose, so no font library enters the kernel's graph |
| `editor-core` | The headless document and parametric layer: the document as a value, typed edits, expressions, DAG evaluation, naming and selection, assemblies, distributions and the subdivision driver, checks. No rendering dependency |
| `pncad` / `pncad-py` | The authoring façade, one crate to depend on (LIBRARY-DESIGN U1), and its Python bindings, which speak the document layer |
| `viewer` | The interaction layer over `editor-core`, renderer-free and headless-tested; the application itself is behind the non-default `app` feature |

Every layer below `viewer` *is* the product, exercised by tests and
code-driven models: mass properties against closed forms, watertightness
validation, and randomized parameter fuzzing.

## Milestones

Milestones M0–M9 are complete, and each has a note in
`docs/doc-ledger/`. Open work is the tracker's (`work/STATUS.md`), and
the modeling verbs the kernel lacks are registered in
`docs/KERNEL-VERBS.md`.

## Beyond the kernel: the usability gap

The work between "the kernel exists" and "a person can actually use
this", named so that none of it is invented ad hoc or discovered late.
This is a scope, not a plan.

**"Usable as a library" ships before GUI work.** Parametric models, mass
properties, STEP in both directions and Python bindings make a usable
code-first tool without an interactive application. The GUI is a second
project of comparable size to the kernel (Fornjot's postmortem and Zoo's
app-team scale are the evidence), and its architecture is
`crates/viewer/GUI-DESIGN.md`.

### Band 1 — kernel-side services an interactive client requires

"Any GUI is a thin client" is true only if the layers below it offer
these. `editor-core` ships all of them, except where a *Not yet* says
otherwise.

- **Incremental recompute**: evaluation is memoized per node on content
  and naming keys, so an edit recomputes only what is downstream of it.
  Tessellation is memoized per face the same way
  (`crates/mesh/src/memo.rs`). The results outlive the run that made
  them, in a store of bounded size that the caller holds for the document
  (`KeptResults`), and an operation that one run is working out no other
  starts again.
- **A cheap result does not wait for a slow one**, and no result, record
  or refusal depends on what finished first. Today a node starts once
  everything it reads has its result, and is handed out as it settles
  (`evaluate_seen`); what each recorded is put together in the document's
  order (`crates/editor-core/README.md`, "The schedule").
- **Picking**: tessellation carries source-`Face` and source-`Edge`
  keys, and one service turns a ray into a `StableName`
  (`editor_core::resolve::pick::pick_face`). Each target is read under
  the map it is drawn with, and its crossing is computed at `f64` as if
  exact ([simple.conditioned]). Which crossing is in front is a margined
  verdict at the run's band, on how far a crossing point lies from the
  other's triangle, never a difference of two ray parameters. Crossings
  the band does not order are a tie: one face where they all name one,
  and a refusal listing them otherwise. Nothing else decides a pick.
- **Cancelation**: a run can be stopped, and one that stopped is never
  taken for an evaluation of the document. It stops by a `CancelToken`,
  read between nodes and family members, or by exhausting its
  member budget. Either way it returns the run in progress, a type of its
  own (`Underway`), in which each node is settled or says why it is owed,
  and a family stopped part-way holds no result. The budget counts index
  values as families are listed, before anything is built, and no document
  caps a family. *Not yet:* progress reporting, and yield points inside one
  long operation
  (`work/doctail/a-long-operation-reports-no-progress-and-cannot-be-cancelled.md`).
- **Selection stability across edits**, the user face of [identity]: one
  `StableName` type for recipe references and selections, with
  resolution, a diagnosis ladder, and `Rebind`, which offers and never
  repairs on its own.
- **Appearance attributes**: per-face and per-body display attributes
  live in the document keyed by stable names, survive recompute, report
  losses loudly, and recompute nothing when edited.
- **Node labels**: a node's human label is document data, kept beside
  the node and never inside it, so it is in neither the id's mint nor
  any content key, and a rename re-evaluates nothing. It is not unique
  and never identity: references hold ids, and nothing resolves a label.
  The kernel mints none.
  - A node is spoken as its label and tag, `"base plate"
    (3fa9c1d2a0b1)`, or as its kind and tag when it has no label,
    `Extrude 3fa9c1d2a0b1`. How the viewer draws one is GUI-DESIGN G4's.
  - A sentence carries each node it names as a mention (its id, kind and
    label, and the document its id is spelled in), so a viewer can link
    it.
  - A spoken label is never one its value can outlive. A memoized value
    holds a label only when its memo key fixes that label, which a
    part's pin does. A document's own labels are read off the document
    when the sentence is made.

### Band 2 — the interactive application

GUI v1 is built (`crates/viewer/README.md`) and delivers part of each of
these, which keep their full size here because that is what they still
cost.

- **Viewport**: LOD, silhouettes, section views, snapping, navigation.
- **The interactive sketcher**, the largest single item: dragging,
  dimensions, constraint inference and over-/under-constraint feedback.
  What it draws is ruled in [sketches].
- **Recipe graph UI**: rollback, reorder, suppress, edit in place.
- **Error UX**: a typed error ([tolerance.typed-failure]) must become
  "this fillet fails *here*", with the entity highlighted.
- **Direct manipulation** (drag a face to change a parameter) is an
  inverse problem on top of everything above, and optional except for
  sketch dimensions.

### Band 3 — the subsystems beyond the kernel proper

- **Assemblies** ship at v1 scope (`crates/editor-core/ASSEMBLY.md`).
  Solving mates numerically needs witnesses and interval contraction on
  SE(3), not ℝⁿ.
- **Engineering drawings** need projection and hidden-line removal,
  which on curved B-reps is as hard as surface intersection. Until then:
  export STEP and draw elsewhere.
- **Feature breadth**: what the kernel lacks that daily use assumes is
  `docs/KERNEL-VERBS.md`.
- **Interchange breadth**: 3MF, DXF in and out, OBJ. Each is small.

### Band 4 — product-grade infrastructure

- **Versioning starts with the first released file** (Ev, 2026-09-01).
  Before release there is no hand-maintained schema version, no
  migration chain and no bump coordination, because every checked-in
  document can be regenerated. One door stays: a file this build cannot
  read refuses typed, by the deserializer's own rejection of unknown or
  missing vocabulary, with the regenerate recourse. Versioning returns
  the day a document ships to someone.
- **Autosave, crash recovery, and embedded derived caches**, so that
  opening a model is not a full rebuild.
- **Performance at scale**: hundreds of features and thousands of faces.
- **A real-model corpus** as the usability regression suite: "these N
  parts rebuild in < T seconds with identical topology."
- **Docs and onboarding** for the API as the product: `docs/GUIDE.md`,
  examples, and the Python bindings.

## Open questions

### Are findings part of the model's output? `[open.lint-output]`

The checks that report findings (the `unproven-coincidence` lint, the
at-rest census's findings, and checks from outside the tree, CHECKS DS9)
are meant to be pluggable: the central pipeline should not know which
checks are in place, and findings should not travel through a side
channel. A report is a second pure function, `run_checks(document,
evaluation, config)`, over an evaluation that knows of no check; it is
never persisted and enters no content key.

What keeps this open is what the evaluation carries *for* the checks:
each node's value holds the coincidences its op decided from values
(`NodeValue::coincidences`). Those a contact record cites are part of
the body's own validity. Some (a merge's glue, a split's ON verdict)
back no record, and the lint is their only reader. Is that record part
of the model's output, or lint evidence the pipeline should not be
producing?

### The project's name `[open.name]`

Pending (`docs/NAME-CANDIDATES.md`); a placeholder is acceptable,
because renames before publishing are cheap. The license is dual MIT OR
Apache-2.0.

### Before publishing (listed so they don't get lost)

Nothing goes red if the project publishes with one of these still as it
is.

- **The name** ([open.name]).
- **Roll the version numbers.** Every crate is cargo's default `0.0.0`,
  and `[workspace.package]` says `publish = false`.
- **Decide whether release builds keep their debug assertions.** The
  root `Cargo.toml`'s `[profile.release]` sets `debug-assertions =
  true`, so a release build runs every row-5 check. That is right for a
  kernel nobody depends on yet, and removing it is a real reduction in
  what a release build checks (`work/honeone/S65.md`).
- **Freeze the document's tags.** After publication a tag that
  `verb_content_tag` or the `Node` tag space uses is never reused or
  renumbered (VERB-SEAT-DESIGN §2 V2). Before it they are pinned by the
  tag censuses and move by a deliberate re-baseline.

## Companion documents

Ratified design lives in this document and in per-topic companions,
beside the code they govern, or in `docs/` where that is several crates
or is not built. A citation such as `CURVED-DESIGN C3` resolves to that
clause in the row that names the family. The design conversations these
pages condense have notes in `docs/doc-ledger/`. Live work is on
`work/STATUS.md`, never here.

**Ratified** (the PRs or date that did it, where recorded):

| Document | Clause families and subject | Ratified |
|---|---|---|
| `crates/geom-core/README.md` | SPLINE-DESIGN S1, a spline door takes one structure; "Float rounding", "Levers and extents" and "The session box" ([simple.conditioned]); DUAL-DESIGN DL5, "Numbers in and out of a scalar" | 2026-09-05; PR 6329; PR 7155 |
| `crates/geom-brep/README.md` | CURVED-DESIGN C1–C12, curved geometry; OFFSET-DESIGN O1–O6, offset and shell | #85; #907 |
| `crates/topo/README.md` | CONTACT-DESIGN C1–C8, contact census, glued contact and the routing of a tangent rim (C7); the CENSUS-REST-CLOSURE-DESIGN clauses, at-rest identity | #178; #965 |
| `crates/profile/README.md` | PROFILES-V2-DESIGN V1–V8, profiles as programs; ENCLOSING-TANGENCY-DESIGN, the ρ < 0 fillet tangency nothing reaches | V1–V8; #1210 |
| `crates/sweep/README.md` | ARMS3-DESIGN A3-1…A3-3, the sphere×sphere fillet and run-outs; the blend vocabulary V1–V4 | #992 |
| `crates/verbs/README.md` | VERB-SEAT-DESIGN S1–S4, V1–V4, P1, one verb vocabulary | #1388, #1870, #1983, #1997, #5457 |
| `crates/mesh/README.md` | `[mesh.sizing]`, the mesher's sizing rule | #5708 |
| `crates/editor-core/README.md` | SOLVER-DESIGN W1–W9, how [sketches] is kept; PROFILE-LIFT-DESIGN PP1–PP6, the profile-parameter lift; GROUP-BOOLEAN-DESIGN, a union over copies | #79; #1151, with a recorded hedge; #496, option A′ |
| `crates/editor-core/src/names/README.md` | NAMING-DESIGN N1–N7, persistent naming | #74 |
| `crates/editor-core/VARIABLES.md` | VARIABLES-DESIGN VR1–VR9, how a variable is represented | yes |
| `crates/editor-core/REFERENCES.md` | DM1–DM8, what a recipe reference may be | 2026-09-04, amended to 2026-09-16 |
| `crates/editor-core/ASSEMBLY.md` | ASSEMBLY-DESIGN A1–A13, AQ1–AQ8, how [assemblies] and [placement] are kept | #333 |
| `crates/editor-core/IDENTITY.md` | DI1–DI5, how [assemblies.pairing] and [assemblies.saving] are kept | 2026-09-04 |
| `crates/editor-core/CHECKS.md` | DISCIPLINES-DESIGN DS3, DS6, DS8, DS9, checks and their severity | 2026-10-18 |
| `crates/viewer/GUI-DESIGN.md` | G1–G7, GQ1–GQ7, GUI architecture. `crates/viewer/README.md` beside it is the implementation record, which the program maintains itself | yes |
| `docs/ERROR-DESIGN.md` | E1–E12, error propagation and the subdivision driver | #110 |
| `docs/DUAL-DESIGN.md` | DL1–DL6, a dual is tangent transport and never certifies | #1146 |
| `docs/PATHS-DESIGN.md` | The path authoring algebra | #124 |
| `docs/PCURVE-UNIFY-DESIGN.md` | One (surface, `Pcurve`) form for the chart variants | #514 |
| `docs/LIBRARY-DESIGN.md` | L1–L7, usable as a library | #229 |
| `docs/RECIPE-DOORS-DESIGN.md` | D2–D5, recipe doors for the surgery verbs | yes |
| `docs/MIRROR-DESIGN.md` | P1–P6, patterns and mirror | #909 |
| `docs/DRAFT-DESIGN.md` | DR1–DR6, draft; its table says what is not built yet | #908 |
| `docs/SELECT-DESIGN.md` | Selection | yes |
| `scripts/gates/README.md` | The CI gate directory | 2026-09-06 |
| `tools/README.md` | CC1–CC5, the instrument crates' shared rule | 2026-09-08 |

**For reference**, binding nothing:

| Document | What it is |
|---|---|
| `docs/KERNEL-VERBS.md` | The modeling verbs the kernel lacks, and the limits of those it has |
| `docs/K-REPORT.md` | The evidence behind K = 10 |
| `docs/predicate-dimension-audit.md` | Which predicates compare dimensioned quantities; its *Findings* section is live |
| `work/perf/plan.md` | The performance plan (PERF-PLAN); what is ratified of it is in [determinism] |
| `docs/CURVO-AUDIT.md` | The audit of `curvo` |
| `docs/LONGTERM-IDEAS.md` | An idea bank, with a graduation rule |
| `docs/NAME-CANDIDATES.md` | Names to re-check before one is chosen |

## Crate landscape

Dependencies are for the *substrate*, not the modeling core. The kernel
is copyleft-free in every build configuration, and kernel crates stay
serde-free (`scripts/gates/kernel-serde-free.sh`).

| Area | Crate | Standing |
|---|---|---|
| ID arenas | `slotmap` | **Adopted** |
| Interval arithmetic | `interval-transcendentals` (in-house) | **Adopted** as the `Interval` backend, libm-only. `inari` and its LGPL stack are only its own workspace's optional test oracle |
| Mesh refinement | `spade` | **Adopted** (`mesh`): constrained Delaunay and Ruppert refinement in UV; which triangles are outside is ours. Insertion is quadratic for nested near-cocircular loops |
| Serialization | `serde`, `serde_json` | **Adopted**; its `float_roundtrip` feature is load-bearing |
| Hashing | `sha2` | **Adopted** (`editor-core`) for content pins, which *are* version identity. The in-process FNV `ContentKey` is a separate, weaker vocabulary |
| Text | `wasmi` | **Adopted** (`text-outlines`): interprets the font readers, with `portable-dispatch` and `deterministic`, so that it runs alike everywhere, a browser included |
| Fonts | `harfrust`, `skrifa` | **Adopted** inside a font reader's file alone (`font-readers`), never in the kernel's graph |
| OS randomness | `getrandom` | **Adopted** (`pncad`, and `viewer` on wasm32) for document ids, so `editor-core` stays deterministic |
| GUI | `egui`, `eframe`, `egui-wgpu`, `winit`, `egui_tiles`, `bytemuck`, `rfd` | **Adopted** (`viewer`), all behind the non-default `app` feature |
| Python bindings | `pyo3` | **Adopted** (`pncad-py`), optional, so a kernel build never links Python |
| Dual numbers | `num-dual` | Test oracle only; duals are the in-house `Dual<T>` |
| NURBS | `curvo`, `nalgebra` | Test oracle only, git-pinned at the audited commit |
| STEP | `truck-stepio`, `ruststep` | Test oracles only: they parse back what the in-house writer emits |
| Sketch constraints | `ezpz` | Test oracle at most ([sketches.solve]) |
| Persistent collections | `imbl` or `rpds` | Candidates; nothing has needed them. Not `im`, which is unmaintained with an open soundness advisory |
| Polygon booleans, display triangulation | `i_overlay`, `earcut` | Candidates |

**Why no kernel is vendored.** The core invariants (certified residuals,
trilean predicates, generic `T`, no hidden tolerance) live *in the
algorithms*, so in any candidate the part that matters is what a
retrofit would rewrite. `curvo` was audited on this ground
(`docs/CURVO-AUDIT.md`) and serves as an oracle for evaluation,
derivatives and interpolation; it has no surface intersection.

Read, don't depend on: **truck** (the living Rust B-rep kernel, its
booleans demo-grade), **vcad** (a young half-edge kernel), **Fornjot**
(archived after several rewrites without robust booleans; its postmortem
is required reading) and **opencascade-rs** (production-grade booleans
at the cost of LGPL and a C++ build; a possible test oracle).

## Prior art / references

Local copies live in `references/` (git-ignored): the NURBS Book (2nd
ed.), Mäntylä complete, Hoffmann complete, the GSD06 discrete
differential geometry notes, and Vida–Martin–Várady 1994 (the canonical
blending survey; source for the fillet's scope and [edges]'s
`TangentIntersection` treatment).

- **Mäntylä, *An Introduction to Solid Modeling*** — the Euler-operator
  B-rep reference; `topo` is essentially this book (with the mirrored
  orientation hazard `crates/topo/README.md` notes). One erratum on
  record: Program 11.6's `lmev` `addhe` order (PLUS-half first) breaks
  both `he1 == he2` cases; MINUS-first is coherent.
- **Hoffmann, *Geometric and Solid Modeling*** — intersections,
  robustness.
- **Piegl & Tiller, *The NURBS Book*** — canonical NURBS algorithms.
- **Grinspun–Schröder–Desbrun, DDG course notes** — the
  discrete-exactness philosophy framing how stackup design treats
  kinks/subdifferentials ([scalars]).
- **Fornjot** and **truck** — the two serious Rust B-rep attempts; study
  the topology/geometry split.
- **Open CASCADE** source — a catalog of what every subsystem must do,
  and a cautionary tale on tolerance philosophy.
- **Parasolid XT format spec** — the cleanest picture of a production
  kernel's data model.
- **Shewchuk's robust predicates** + CGAL literature — for the
  polyhedral/predicate corners where exactness is achievable.

## Old numbering

Where the clauses of this document at commit `95c77e152a` now live.

| Old | Now |
|---|---|
| The central commitment | [pure-model] |
| D1 | [topology]; D1's frontier (c)–(f) moved to `docs/KERNEL-VERBS.md`, where (c) and (f) stand and the others are discharged |
| D2 | [edges] |
| D3 | [surfaces]; "One reading per question" is [one-way.readings]; "What a consumer does with the answer" is [verdicts.consumers] |
| D4 | [tolerance]; ¶1 is [tolerance.epsilon] with [tolerance.recourse] (the two-tolerance principle and its (i)–(iv)), [tolerance.chordal], [tolerance.measure] and [tolerance.margins]; ¶2 [tolerance.residuals]; ¶3 [tolerance.typed-failure]; ¶4 [tolerance.units]; ¶5 [tolerance.boundary] |
| D5 | [identity] |
| D6 | [units] |
| D7 | [import] |
| D8 | [recipe]; "The recipe keeps the form that was written" is [recipe.forms] |
| D9 | [failure] (the never-panic rule and the bug-vs-invalid-state taxonomy, [failure.taxonomy]); [determinism] (bit-identity, libm, replay with kills, deterministic parallelism, the GPU boundary, equivariance as [determinism.equivariance]); [engineering] (the other engineering conventions) |
| D10 | the principle is [intent]; "Variables" is [variables]; "Operations" is [operations]; "Repetition" is [repetition]; "Spaces and placement" is [placement]; "Coincidence" is [coincidence]; "Booleans" is [coincidence.booleans]; "Assertions" is [assertions]; the clauses it superseded are retired (`docs/doc-ledger/intent-leaves-the-tracker.md`) |
| Q1 | [scalars] and [verdicts] |
| Q2, Q4, Q6, Q7, Q8 (resolved) | [tolerance], [tolerance.units] and [units], [recipe], [determinism], OFFSET-DESIGN O1–O6 |
| Q3 | [sketches.solve] |
| Q5 | the `curvo` paragraph under [Crate landscape](#crate-landscape) |
| Q9 | [open.name]; the license is dual MIT OR Apache-2.0 |
| Roadmap | [Milestones](#milestones); its standing outcomes: bit-identity coincidence checking's retirement is dropped as long settled (the `bit-identity-consumer` gate keeps it), and K = 10 is in [verdicts] |
| Banked principles | naming localized to predicate flips → [identity]; content-keyed cache transfer → [determinism]; coincidence is a margined verdict → [verdicts]; the evaluation service generic over `Real` → [scalars]; ε and persistence → [tolerance]; fillet validity → [verdicts]; SSI completeness → [edges]; non-manifold results → [topology]; the total expression sublanguage and bit-exact persisted floats → [recipe]; sketch DOF diagnosis → [sketches.fixed]; flags → [Beyond the kernel](#beyond-the-kernel-the-usability-gap) |
