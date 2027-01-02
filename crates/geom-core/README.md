# geom-core

The scalars the kernel computes in, the one door that decides a sign,
linear algebra, and the B-spline structure. Nothing here knows about
topology.

| Section | The question it answers |
|---|---|
| Numbers in and out of a scalar (DL5) | When an `f64` may be read off a scalar, when one may become a scalar, and where a dual is admitted |
| Asking a scalar's expression (E12) | Who may ask whether a value is zero as a function of the document |
| Choosing among spellings of one quantity (W1) | Which of two formulas for one value is used |
| Float rounding | What is assumed about rounding, and what a formula owes in return |
| Levers and extents | At what length a tilt is held against ε, and what region that length is read off |
| The session box | What is asked whether it is in the box, and who asks |
| A stored frame | What twelve rounded numbers mean as a rigid motion |
| A stored direction | What three stored numbers mean as a unit vector, and what a line's parameter is |
| Where a carrier is held | Which of its points a curve or surface is stored about, and who chooses it |
| The recourse rules at each door | How a refusal ends |
| A number told to a person | How a number in a sentence is held and spelled |
| The spline layer's pairing rule (S1) | Why a span cannot be used with the wrong knots |

## Where in the code

| Area | Modules (`src/`) |
|---|---|
| Scalars: `f64`, `Dual`, `Interval`, `Sym`, and the `Probe` recorder | `real.rs`, `dual.rs`, `interval.rs`, `sym.rs`, `k_stats.rs` |
| Decisions and tolerance | `predicate.rs`, `tolerance.rs`, `bit_identity.rs` |
| Allowed work | `work.rs`, the cap, its counter and the call's factor; `descent.rs`, the stop rule of a loop that refines, and what a reached cap claims: the claim is no literal, and that it came of the loop's own rounds is a rule that no type holds |
| Refusal text | `told.rs`; `readable.rs`, for text that must read back exactly |
| Exact arithmetic | `exact.rs`, and `exact/`: double-double, dyadic, and the ring of exact predicates |
| Where a plane or a line is stored | `stored_point.rs` |
| Linear algebra | `linalg.rs`, `linalg/` |
| The planar arc, and two coplanar circles | `arc.rs`, `arc/pair.rs` |
| B-splines: knots, knot algebra, evaluation, hulls | `spline/` |

## Numbers in and out of a scalar (DUAL-DESIGN DL5)

A scalar `T` may carry more than a number: a dual its tangent, `Sym` its
expression. Reading an `f64` off it (`Bounds::ends`) drops the rest,
and turning an `f64` back into a `T` claims that there was nothing to
drop. These clauses say when each is honest.

### DL5.1: the read

**An `f64` that never goes back into `T` may be read at any scalar.** At
a dual the read gives the base scalar's answer, its ends bit for bit or
the refusal. What it yields either leaves (an error field, a box, a report) or only picks
what is tried or built (a branch, an index, a candidate), and neither
owes a tangent. The branch taken carries `T` values with tangents of
their own, as `min` returns its winner's.

A read that makes a certificate, or feeds arithmetic that certifies, is
different, and is closed to a dual by its bound (DL5.3). And picking
what to try is not a verdict: a sign is decided by `Decide`, and by no
bracket, at every scalar (`real.rs`).

### DL5.2: re-entry

**An `f64` becomes a `T` only by a door that shows why it may**, never
because a `T` was the only spelling to hand. Structure is found at
`f64`, by a search or a subdivision, and what that hands back is sorted
by what it is:

| The `f64` is | What the code does with it |
|---|---|
| **a bound** to decide against: a floor, a lever arm, a hull bound | stays a bound, and so does what is computed from it: it is decided, or kept as an `f64`, and never becomes a `T`. It answers only on the side that it bounds: an upper bound past the band shows nothing. *Today's means:* a decision on a bound by itself holds the two ends of the quantity (`Margin::at_most`, `at_least`, `between`, `between_with_identity`, `less_between`, and `levered_between` for an arm over a box), answers the sign on which both agree, and is otherwise undecided over the ends, for good where both lie in one sliver of the band; a lower bound asked only whether it shows two things apart is a `DistanceFloor` (`k_stats::decide_apart`, `[verdicts.apart]`), an `f64` or computed in `T`, less the error it names, and a floor in `T` read for one definite sign is decided with its zero as read (`Margin::zero_as_read`: no proof is asked of a zero its number reads, and the record is what it would be without the mark), and a bound beside a distance that can be measured at one place is one decision of the two (`k_stats::decide_measured`); a bound that was computed in `Held<T>` is decided from its one side (`Margin::upper_bound`, `lower_bound`); a margin carries one as its allowance, or in `Held<T>` where it meets several readings; a kept one is that value's end, read through the read door. *Not yet:* [a reading less one bound](../../work/scalar/a-margin-less-a-bound-answers-the-side-the-bound-does-not-show.md) (`Margin::less`), [a volume's ends](../../work/scalar/volume-bracket-ends-are-t-fields-built-from-f64-bounds.md), [a clearance's chart window](../../work/scalar/a-measured-chart-window-is-widened-at-t-by-an-f64-bound.md) |
| **a place** the code chose to evaluate at: a sample, a station, a point to subdivide at | hands it to the evaluator as an `f64`, and gets the point back on the value channel |
| **data** the model determines, built whole: a wall skinned through its sections, a profile's arcs | builds it at `T`. The construction defines the data, so a copy lifted from `f64` would have nothing to be checked against |
| **a proposal**: a number searched for because nothing else will do | enters by the door that checks it, below |
| **a constant**: a number that no value of the document's unknowns moves, the selected structure held fixed (DESIGN `[scalars]`) | enters by a constant's door, below |

This governs generic code. Code at one concrete scalar answers for that
scalar's contract, and at the concrete `Interval` an embed claims only
that the `f64` is exact.

**A place** claims a zero tangent. So what is evaluated there may be
decided on, on its value, but is not a `T` that a body can hold. The
value channel (`T::Value`) is the scalar without its tangent. A place
may be read off a value only inside an operation whose result is the
same set wherever the place had been, and leaves only inside that
result.

In the expression graph a number that the code chose is a node carrying
that number (`Real::from_place`). A read over the box that chose it
takes the number, since it is the same at every member. A graph valued
at any other inputs has no value there. The identity test takes it as an
unknown, since a build at other values would choose another. A margin's
bound is formed at its decision (`Real::from_bound`) as the same kind of
node, one number for the box. A *solved*
value that is only evaluated at, as an iterate of a search, is a place
too, but it stands for each member's own root, so an expression takes it
as an unknown throughout.

A station `i` of `n` along a span whose ends are held at `T` is formed
at `T` from those ends and the two integers. No `f64` is turned back
into a `T`.

**A constant** enters by the door that shows why it is one: a
compile-time literal; an integer; a share that `f64` structure holds bit
for bit (a knot, a break), as the pair of integers it is the quotient
of; a setting of the run, in the setting's own type; an authored value,
through the document's parameter door; a test's number, through a door
only tests compile. No quotient enters as a bare number: what another
formula must agree with exactly is computed at `T` from its integers. A
count of the selected structure is a constant, and an integer that
encodes a value is that value. A door names the source and cannot check
it, so the name is what review reads.

The run's rounding reach is a constant, a setting read off its tolerance,
and no bound: it is a `RoundingReach`, and enters by `RoundingReach::at`.

#### A proposed value

**A value is proposed only where it has no closed form to hold in `T`,
and where there is a description other than itself to check it
against.** A crossing's parameter is one number standing for a root that
the model does determine. An edge's image fitted in a spline wall's
chart is a net of numbers, one of many that would serve.

**One door admits it, by its check.** The candidate and the check go in.
The door enters the candidate in `T`, runs the check there, and returns
the admitted `T` with what the check bounded, or a refusal. For a number
the check is that it lies in the bracket its search closed on, inside
the enclosure proved to hold the one root, and that the residual of its
equation reads zero within the band. For a fitted image it is that the
wall composed with it stays within the band of the carrier.

So a caller cannot have the `T` without the check, and **the value
claims what was checked and no more**: never that it is the true root. A
further condition on the point there, such as a corner within ε of its
carrier, is a separate decision. At `Sym` an admitted value is an opaque
unknown and claims nothing.

At `f64` a crossing's search proves *which* root a number stands for,
not how near it lies. Rounding divided by the sine of the crossing can
carry it further than the band along the curve. The enclosure is
therefore the piece of the curve shown to hold that root and no other,
and the bracket says which number was stored.

At a dual a crossing's door runs the base scalar's on the value channel,
and the dual side keeps its bits and adds the tangent of the equation
solved, `dt/dp = −(∂F/∂p)/F′(t)`. It makes no finding of its own. Where
the tangent has no bound it refuses (DL3), and where the lift is not
built it refuses as not implemented. A proposed value moves with the
inputs, so a zero tangent in that place would be false of it, where a
place's and a constant's are true. *Today's means:* `Real::from_computed`
answers at the value channel (`T::Value`), so what it hands back at a
dual is no dual.

*Which values:* those the body stores, as a parameter an edge is split
at. A solved value that is only evaluated at is a place.

*Over a box* the admitted value is one number for the whole family. The
enclosure its search proved holds every member's root, and a reader
answers for every member or refuses. Where no one number serves the
family, the site refuses. A parameter solved in closed form is itself an
enclosure of each member's root, held in `T`.

`Real::from_computed` has three callers: these doors, a scalar's own
impl, and the private step of an evaluator handed a solved place, which
is read on the value channel, so nothing asks for its tangent. *Not yet
everywhere:* `scripts/gates/from-computed-sites.sh` lists the calls
still owed, and `scripts/gates/from-f64-allowlist.sh` the computed
numbers that still enter as constants, which at a dual would have a zero
tangent: [an edge's parameter
ends](../../work/inlane/an-edges-parameter-ends-enter-a-carrier-piece-as-constants.md)
and [the
rest](../../work/scalar/from-f64-sites-the-split-left-on-the-bare-door.md).

#### What is decided from an admitted value

**Nothing beyond what its check bounded**, since another candidate the
same check admits could have been drawn. So a reader gives the answer
that every admissible candidate gives. It asks the model's own
description, the proposal only saying where to look; or it carries the
bound as an allowance; or it refuses as unresolved. The door returns
that bound in each direction a reader decides on: a fitted image's
envelope, and for a crossing the length of its bracket along the edge
and the distance across the face. At `f64` the first of a crossing's two
bounds which number was drawn, and not where the root is (above). A
check that bounds less than its readers need is widened, or the reader
re-posed.

How far along another candidate lies has one type, `solved::Reach`, which
every such reading takes. It is a bound, so only a margin's term reads its
number. A place with no other candidate has none, which is not a reach of
zero: over a bound no margin is proved zero. A
reading over a reach is one decision over both its ends (`Margin::within`,
`either_way`), whatever is asked: a sign, or a claim
(`k_stats::decide_bound_reaching`). A smaller box has a shorter reach and draws
its place anew, anywhere within this one. So a refusal under a reach is final
only where every reading within it leaves the question open: in one side of the
band, and for a claim in the side past its bound.

**Where a crossing stands against a feature** (an end, a trim edge,
another root), its root searched or in closed form, is asked in a form
without the sine of the crossing. Does the curve come within the band of
the trim edge? Does the end lie within the band of the surface? Does the
curve between the two roots stay within the band? Where the model puts
the two within the band of each other they are one meeting, and the body
is split there. Where it shows them apart, the side is read at the
stored number: the curve between that number and the root stays within
the band of the surface, so it cannot pass the feature without meeting
it. Otherwise the reader refuses as unresolved.

The check is the one decision that a proposal may change, and its
refusal says which of two things happened. That no candidate passes is
something a person can act on. That the one drawn did not is the
kernel's own limit.

### DL5.3: where a dual is admitted

**A dual belongs where the build and its measurements run, and never in
certification.** What a read's verdict ends in says which it is:

- **A certificate or a finding** is certification. It is closed to a
  dual by type, inside as well as at its doors. In a dual build the
  finding is made by the base scalar's own code, on the value channel or
  on the base body copied out.
- **A selection** (a side, a count, which construction is built) is a
  decision. A dual takes it on its value alone (DL1), and since it is
  piecewise constant it has no tangent to get wrong. Code reached
  through a dual's value returns a selection and no `T`, by its return
  type: a number solved there and re-entered would claim a zero tangent.
  It may rest on certifying arithmetic, whose refusal then refuses the
  build.

**A certificate's verdict never selects a construction.** So a door that
both builds and certifies is two functions, one that derives, at every
scalar, and one that certifies, over `Certifies`.

**Construction reaches a certify half only through the scalar.**
`Real::certified` runs it where the scalar certifies, and holds
`Uncertified` at a dual. No door writes a dual's side of its own. The
record is opened only by code bounded on a certifying trait. The refusal
of a certify half is a finding: construction propagates it and never
branches on it. What a certificate measured is read only by
certification: a construction or a decision that needs an allowance from
a check takes the band the check decides against, never the number it
measured. A door whose dual side builds something, as a crossing's
tangent, is not a certify half but a trait with a body on each side.

**A fitted image has no derivative that the model determines**, so the
variants that hold an admitted proposal hold it in a type with no values
at a dual (`Real::Admits`). Only the door that admits one makes one, and
nothing maps one. A body keeps an admitted value as it was admitted, or
derives it again through that door. What a reader computes from it, on
another sheet of its chart (`crates/geom-brep/README.md`, C4) or at
another scalar that certifies, is not stored in a body, and takes the
stored value's band as its allowance with its own rounding beside it. A
crossing's parameter the model *does* determine, so it is owed with its
tangent.

**What closes certifying code to a dual** is the bound `Certifies`. It
grants no bracket read, so writing it needs no allowlist entry. Every
lane type is declared over it. A scalar's lanes are an associated type
with no values at a dual, never an `Option` answering `None`. In a file
listed as certification code, a generic item without `Certifies` fails
the gate. A lane that is missing because it is written only for some
scalars is a different fact, and refuses as not built. A bound says
which scalars the code has a meaning for, and is not widened to all that
it happens to compile at.

## Asking a scalar's expression (ERROR-DESIGN E12)

**EX1 — the expression is a type, and the question is its method.**
`Real::Expression` is what a scalar carries beside its value: at `Sym`
the node, and at the numeric scalars a type with no values. "Is this
zero as a function of the document's variables?" is
`Expression::proves_zero`, so it cannot be put to a number, and no
numeric scalar answers "no". Code whose whole meaning is symbolic takes
the expression, or a bound that only the symbolic scalar meets.
`Real::register_equal` and `Decide::free_identity` are answered by every
scalar: a numeric one checks the first at its value and records nothing,
and drops the second
(`work/decide/register-equal-and-free-identity-are-answered-by-every-scalar.md`).

**EX2 — a `Sym`'s number is its node evaluated.** A run at `Sym<T>`
takes the plain run's branches, because each operation computes `T`'s
number and makes a node beside it. A number comes from outside only at a
leaf: a literal, π, a parameter, an opaque value, a place, a margin's
bound, the free variable. Every other is made by one function from the operation and its
operands' numbers, and re-valuing a node calls the same function.
`Sym`'s fields are private to that module, so the few numbers its node
does not compute are named exceptions there, each with its reason. The
node table holds no numbers, since one node is read at several scalars
and over several boxes.

**EX3 — a `Sym` carries the Zeros its form was taken on.** A
construction that takes a closed form because a margin read Zero holds
the form only while that margin is zero, and the form's expression does
not say so. A proof that reads the form answers for the Zero (DESIGN
`[coincidence.structural]`). Today the construction marks the form's
numbers with it (`Decide::resting_on`), only in a deferring session:

- The mark (`sym::resting::Rests`) is held beside the node and is no
  part of the expression, so it moves no node, no normal form and no
  verdict, and outlives a term that cancels.
- Every number computed from a marked one carries its mark, and a number
  that leaves the lane and enters again carries none.
- A Zero is marked where the margin's other answers give another form. A
  gate whose other answers refuse marks nothing: at those values there is
  no body. Nor does a Zero the construction records as a coincidence,
  which the lint reads.
- `sym::deferred::rests_or_why` discharges a value's marks, or names one
  that is no identity.

A `Sym` carries a second mark, on which real its number is a reading of
(`NumberOf`, `sym/scalar.rs`). A `Decide::free_identity` margin's number
bounds another real than its node, and a value computed from one is read by
its number alone.

## Choosing among spellings of one quantity (W1)

**W1 — a spelling is chosen by what its width and its error scale
with.** Width in proportion to the geometry's own size (a radius, a
chord) is the floor, as are the split parameter's own rounding and
rounding added once per step. Width in proportion to the distance from
the world's origin, or inherited width multiplied at every restriction
or cut that a value goes through, is a defect and rejects the spelling
at every scalar.

Among spellings that pass, a few ulps at `f64` decide nothing. Prefer
the quantity's definition, then compare the rest on width at `Interval`,
at input widths that a real producer hands it, and on `f64` error
against an exact reference. A carrier is no such reference, since
agreeing with it is not accuracy.

## Float rounding

**Every computation is posed well-conditioned where its result is
decided, and at `f64` is then computed as if exact** (DESIGN
`[simple.conditioned]`). One check on the run says how much rounding
there can be, and no site charges any.

### The run's admission rule

The run is admitted or refused at one door (`Tolerance`). A *posed
reading* is a straight run of sums, differences, products and square
roots of lengths and of pure numbers no larger than one, dividing by
nothing that can vanish. Its `f64` value is held to stand within the
run's *rounding budget* of its exact value: a distance in proportion to
the reading's longest length, today 32 unit roundoffs of it. The
*admission floor* (`ADMISSION_FLOOR`, today `32 · u · D`) is that budget
at the session box's diagonal `D` (`2√3` times the box), the farthest
two in-box points stand apart. The *headroom* is `(K − 1)·ε`, the room
between "the same point" (within ε) and "definitely apart" (beyond Kε).
A run is admitted only where ε is at least ε_min(K), the larger of the
admission floor over K's headroom, `ADMISSION_FLOOR / (K − 1)`, and a
coordinate's spacing at the box edge, `u · box`. The check is a
comparison against a constant, so the least admissible ε follows from
K, and a smaller K costs a larger one. K must exceed 2 (DESIGN
`[verdicts]`). The rule holds a
reading against the numbers it reads: no posed reading is decided on
the wrong side of the band. It does not hold that a coincidence is
decided: where ε is under a reading's rounding at the geometry's own
size, a coincidence can read in the band, and is refused. A reading is
inside the rule by its form, and its family's test shows it, today by
reading the same generic formula at `Interval` on inputs a diagonal
apart and holding the `f64` value within the floor of both ends of the
enclosure, or of its exact value where the reading turns on a stored
direction's last bits, which an enclosure does not keep. A reading
outside the rule is re-posed. This is the one statement about rounding,
and no site charges it.

### Stored lengths

A reading takes the difference of what two carriers store and adds
their radii, so a carrier is admitted only where every reading it can
enter with another admitted one fits the headroom. The run's *rounding
reach*, `R = D · (K − 1)·ε / ADMISSION_FLOOR`, is the admission rule
read as a length: the longest length whose posed readings' rounding fits
the headroom, so a run is admitted exactly where `R` is at least `D`.
Today's means: where the session box is asked of a piece, its carrier's
*stored extent*, each point it stores out to its radii along each axis,
is asked to lie in the session box scaled by `R/D`, the box whose
diagonal is the reach. At the least admitted ε that is the session box
itself. A carrier held about a point of the piece it serves is asked
that point alone. A carrier past the scaled box is refused as a limit of
the kernel, by the recourse of one (DESIGN `[tolerance.recourse]`). *Not
yet*: a cone's apex is not asked (Where a carrier is held, below).

### Re-posing, never charging

**A divisor that can vanish** (a sine, a radius, a determinant) is a
pose decided first, and the formula divides only on the arm where it is
definite.

**An arm of a pose is owed what its reader acts on it as.**

- An arm read as *where geometry stands* (parallel, so nothing meets
  inside; tangent; in the plane; crossing) is a claim over the extent it
  is used over, and is decided as one.
- An arm that *only lets the formula divide* is the band's verdict on
  the divisor, and what the quotient yields is proved by its own reading
  where it is used. Today the divisor is held at the quotient's budget,
  read from below. A loss of digits in it is re-posed away, and an arm
  that fails the budget is refused in band and names no pose.

**A question that is singular at the pose** needs more. Some questions are singular at the pose however they are put,
as the least turn is at its pole. There the pose's band also reaches as
far as the quotient's lever passes the rounding reach `R` (Stored
lengths, above). (So a pose that is merely near-singular is taken as singular
wherever its quotient would be multiplied by more than `R`.) It is read
from `Tolerance`, never from a site's constant.

**A crossing's place along its curve**, searched or in closed form, is
such a quotient, but its readers can be re-posed without the sine
(DL5.2), so the reach does not apply to it. A tangent joint is the same:
it lies somewhere along two curves that agree within ε, claims nothing
about where, and is asked nothing that its lever enters. What is *built*
from such a place is another matter. Where the lever moves the body's
own points, as a fillet's centre moves near a half turn, no re-posing
removes it and the reach applies. *Not yet:* a drawn leg that ends where
its heading meets a line at a shallow angle
([its end is fixed only as well as its pen](../../work/lever/a-shallow-drawn-legs-end-is-fixed-only-as-well-as-its-pen.md))
is asked nothing at `f64`, and may end more than ε from where the written
numbers put it.

**A pose read before its extent exists**, as a datum's turn before its
readers, is a selection, decided over the session box. Its conditioning
is the business of whatever carries it.

**A formula that loses digits** is re-posed too. A squared residual over
a small `2r` becomes a distance.

### Conics

**A conic is the curve that its stored numbers state.** Its position is
the point it stores plus two vectors times two functions of its
parameter, and every reading of where the conic is (at a parameter,
along it, or of a point against it) is read from that position. No
reading swaps in a rounded copy. Its centre is a datum of the whole
conic, stored or derived.

It is held about its centre, or about a point of the arc it serves with
its parameter zero there. Its construction fixes which, the same at
every size, and a construction whose centre can run off to infinity
holds the arc. One held at its centre fixes a point of its arc only to
the rounding of the centre's distance and directions.

A walk along a conic reads the conic's own position against the surface,
as a distance, and the store and every reader take the same read. On a
torus it steps the surface's polynomial formed at the point from that
distance.

### No site holds a rounding bound

**What must account for rounding is evaluated at `Interval`, whose
enclosure is the bound.** So at `f64` nothing reads, combines or decides
one, and no `Margin` door takes slack written by hand. An ill-posed
formula is loud at `Interval`: its enclosure lands in the band, and
nothing certifies around that.

A gate holds this outside the crate, on bare `f64::EPSILON` and on
`running`'s charges, in production code. Each site it allows carries a
marker with its class and reason, and a marker whose site has gone must
go. A test reads the unit roundoff as its oracle, and is not scanned.

### What an enclosure lets a reader claim

A reader claims only what is true of every value an enclosure holds. An
enclosure of one value, met with an exact value, is certainly below it,
certainly above it, or holds it. Where it holds it the reader says
neither, and takes the claim that stands wherever in the enclosure the
value is. An enclosure is met as it is: not widened, not replaced by a
count of roundings, and not flattened to one outward `f64` bound. A hull
of many values is not an enclosure of one, and is never read as one.

Today's means, in the embedding certificate's walk (`topo::injective`),
which meets the lines and ends that a body stores with the exact sides of
the cells it cuts:

- *A boundary line against a cell's side.* The line is on the side where
  no value of it lies inside the cell and its bound nearest the cell is
  the side. The cell holds none of the face where every value of the
  line is at or past the cell's far side, away from the face, an edge
  of the line certainly runs beside some of the cell, for longer than
  its joint and that of an edge facing it concede together, and no line
  that faces it may stand between the two. Where any value may lie
  inside, it is a line in the cell, read as its enclosure.
  The walk cuts a cell at a line's near bound, so that all but the
  enclosure itself is read with the line on its side.
- *A cell at a vertex.* A joint concedes what lies inside its vertex's
  enclosure along both axes of the chart, and nothing that runs past it
  along either. So a cell that lies whole inside a vertex's joint
  enclosure is read at that vertex, by the joint concession: the two
  faces meet in it at most where the joint already concedes that they
  do. Both edges end at the vertex and the partner face holds it, by
  key; the partner's cell is its part at that vertex; and the enclosure
  holds one vertex's joint, no wider than the joint concedes. A corner
  of two lines whose box is a joint's stands for its vertex in a cell of
  any length: the cell is read out to both lines' far bounds, so nothing
  of the face goes unread, and what is conceded is a crossing no deeper
  than ε, as it is of two exact lines.
- *An edge two faces share, near its end.* The two faces meet at most
  where the edge possibly runs. A cell names the edge where it certainly
  runs. Past that, up to the end's far bound, a cell names it only where
  the cell's run along the edge, and whatever the edge's line cuts off
  the cell, lie inside the end vertex's joint enclosure, and what is read
  along the edge holds past any
  end: where the edge is itself the whole line or circle its chart line
  is the image of. A meeting inside the joint's enclosure is the joint's
  own concession; one past it is never excused as the shared edge. An
  end enclosed wider than a joint concedes puts the face in every cell
  the end may lie in, and names nothing there.
- *How deep the walk goes* is counted in the cuts taken to make a cell,
  whatever share of the face the cell is.

*Not yet* read this way, each with its row:

- on a face that spans a whole turn with no seam, a line in the strip by
  which the window's end overlaps its start is read at both ends, and
  whether that is sound is not shown
  ([row](../../work/embedchart/a-line-in-a-full-turn-windows-strip-is-read-at-both-ends.md));
- the ask of an edge's cover allows a few roundings at each end
  (`inward`; [row](../../work/embedchart/the-covers-want-is-taken-few-ulps-in-at-each-end.md));
- a line in a sphere's re-posed chart is a hull, and is read as one
  line's enclosure, though part of its edge may run
  through the cell ([row](../../work/embedchart/a-posed-line-is-read-as-past-a-cell-where-any-point-of-its-hull-is.md));
- on a sphere, a box that ends a few roundings to either side of a pole's
  latitude is read as ending at the pole, and boxes of one meridian a few
  roundings apart as one; on a spindle's sheet, a face a few roundings
  past an apex's latitude is read as short of it (`chart_slack`;
  [row](../../work/oneround/on-canonical-sheet-reads-a-pole-slivers-boxes-past-the-pole-through-chart-slack.md));
- a curve's side that stops a few roundings short of its edge's end is
  read on to it (`misses_by_a_rounding`;
  [row](../../work/embedchart/a-curve-sides-end-is-run-on-to-its-edges-by-a-count-of-ulps.md)).

### Where an iteration stops

An iteration whose progress the spacing of floats ends stops on its own
progress, read off its iterates, and its refusal names the stop that
ended it. The spacing of floats at a coordinate is a fact, which a site
may compare exactly. A number of spacings standing for a computation's
error is an estimate, which no site holds.

## Levers and extents

A tilt means something only through the displacement it causes at a
length (DESIGN `[tolerance.epsilon]`). This says what length, and what
it is read off.

### A verdict's lever arm

**A lever arm (`Lever<T>`) is the length at which a tilt displaces the
geometry that the verdict governs.** It is a length of that geometry,
never one that a caller vouches for. Today it is a read of the consumed
extent, a curvature arm `1/κ_rel`, or the session box where no geometry
is in hand. A question that none of these answers to within ε gets the
source or the reading it needs. A reading is levered only where that
displacement is what is held against the tolerance.

- **What is not a lever:** a length that is itself the reading, such as
  a residual, is the margin. A length that places geometry is a read of
  that geometry. A length that a quotient's result must stay within is
  its budget, read from below off the geometry consumed: it is no arm of
  a width, and proves nothing about a point. A rate goes through `levered_inv` or the metric doors,
  and a pure number belongs to the reading.
- **How long it is**: no shorter than the region governed, and no longer
  than the site's own measure of it.
- **What it is known to**: from below and from above. Each length is
  measured from the site that the datum is read at, from below off points
  known to lie on the region and from above off its cover. A verdict is
  served only where it holds at every length between the two. For a
  reading multiplied by its lever, that is a definite sign at the bound
  from below and a Zero at the bound from above. Where the two disagree
  the reading is in band, and is refused as one. *Not yet* everywhere:
  the carrier ladder and two readings at a cone's apex act on one bound
  (`work/lever/the-per-datum-carrier-ladder-claims-distinct-on-an-arm-read-from-above.md`,
  `work/lever/a-fan-nappe-reading-takes-a-bound-at-its-extent-from-below.md`).
- **What it proves**: a tilt times a lever is a width. It is a value at
  a point only where the consumed extent says so (below).

### The consumed extent

**The consumed extent (`geom_brep::Reach`) is the region a verdict is
used over.** It is built only from the geometry consumed (a bounded
carrier, an edge over its span, a face's region, the meet of two faces,
each as its cover), never from a length a caller vouches for. It holds
the region and the points known on it, and no carrier.

**A point is known on it** only where what places the point shows that
it lies there, and never on a caller's word: a vertex, a point of an
edge's carrier inside its span, a point of the whole carrier of a face
with no boundary, or a point of a face's carrier decided to lie in the
face.

**Where a verdict reads its datum follows from the extent.** A datum
fixed by the carrier's form, as an apex, is read there. One that is free
along an axis is read at the middle of the extent's window. A lever read
from another point is known only to within the distance between them, and
the datum's offset is then a term of its reading, in metres. This is
about verdicts. A number that is reported is not read at a point chosen
for its lever (ERROR-DESIGN E3).

**A verdict over an extent is a claim about its points, and its name
says which.** What is claimed is each point's **stand-off**: its
distance from the other carrier, the plane, surface or line that the
extent is held against.

| Claim | It says that | It is proved by |
|---|---|---|
| `AllZero` | every point's stand-off is Zero | a bound from above over the cover, decided Zero |
| `AllOnSide` | every point's is past the band on one side | a bound from below over the cover, decided past it |
| `AllOnSideOrZero` | every point's is on one side or Zero, so none stands off the other way by more than ε | a bound from above over the cover on how far the extent stands the other way, decided Zero or on the side |
| `SomeNonzero` | a known point's is past the band | a bound from below on that point's stand-off |

- **A claim about every point** is proved on the cover, by any bound
  that holds there, and stands over any part of the extent. **A claim
  about some point** is proved at a point known on the extent, and
  stands over any extent that holds that point.
- **Each is a type that holds what proves it**: an All claim its cover,
  `AllOnSideOrZero` its side besides, and `SomeNonzero` its point and
  the bound there. That a known point's stand-off is Zero (`SomeZero`)
  refutes `AllOnSide`, proves no All claim, and is no type of its own.
- **What follows from what.** `AllZero` is `AllOnSideOrZero` of both
  sides. `AllOnSide` proves it of its own side, and proves `SomeNonzero`
  at any known point. `SomeNonzero` proves no All claim, refutes
  `AllZero`, and refutes an `AllOnSideOrZero` of the other side. An
  `AllOnSideOrZero` alone proves neither a contact nor a definite sign.
- **A number decided past the band** that is neither a bound from below
  over the cover nor a known point's stand-off proves none of them.
- Zero and a definite sign are what one number decides, so at one point
  the claims are the band's own.
- **Where no claim that a verdict acts on is proved, the reading is
  refused**, and the refusal says which: *in band* where a number that
  it read lies in the band, *unread* where no point that it needs is
  known.

**What a tilt proves.** A tilt moves a point by the tilt times its
distance from the line it turns about, which passes through the site the
datum is read at. Only the part of that motion across the other carrier
is stand-off.

- *Every point.* Either of two bounds over the cover proves such a
  claim. One is the cover's own range of the stand-off, read without the
  tilt. The other, coarser, is the tilt times the cover's far distance
  from the site, whichever site that is: the half-width of an interval
  about what the datum reads there.
- *One point.* Its stand-off is what the datum reads at the line plus
  the tilt times a length, only where the point is known to stand at
  that length from the line and to move squarely across the other
  carrier. That is so straight out of a corner, against another
  direction out of it, and in a plane face, against a plane through a
  line edge of it.
- *A known line.* So a definite sign of a datum that turns about a known
  line is levered from that line, and never from a point of it, which is
  farther from the extent than the line is. For a dihedral along a line
  edge that is the edge's line. *Not yet*: a dihedral is levered from the
  edge's middle, which counts the faces' run along the edge, and at the
  farther of the two faces
  (`work/lever/a-dihedral-along-a-line-edge-is-levered-from-the-edges-line.md`).
  A wedge that is read for a definite sign at such a lever can read a
  crease, or a side, where the narrower face never leaves the band.
- *A record* holds a lever in place of its region, read from below and
  from above, only where its verdicts all read from one site over one
  extent. Any other holds the region.

**Two edges out of one point.** One lies on the side of the other, about
the normal of the face they are read in, on which it first stands clear
of it, going out over the part where both run. That part ends where the
first of the two edges ends, going out along both: today, at the end of
the edge read, or where a point's foot on the other edge reaches that
one's end. Two vertices within ε of each other are one point here, and
each edge is read where it stands.

- *The side* is proved on a part of that, from the point out to a point
  known on the shorter edge. The known point is `SomeNonzero` off the
  other edge on that side, and the part is `AllOnSideOrZero` there. Such
  parts are nested, so no two can disagree, and the verdict says nothing
  past its part.
- *They run together* only where the whole part where both run is
  `AllZero`. A shorter one says nothing, since any two curves out of one
  point are within ε near it.
- *Where the two bound no common face*, what is read is that they stand
  clear, and in which direction.
- *The stand-off is from the other edge itself.* A surface through that
  edge stands in for it only where it is shown to cut the face squarely
  enough.
- *The tilt between their tangents* proves a side only where the edges'
  bend is bounded over the part. Between straight edges the known point
  is the shorter one's far end, and its stand-off is the tilt times that
  length.

**A direction drawn between two such edges** has no extent of its own.
It is a line that an edge out of the point is held against. A verdict on
the direction itself, against a surface, reads what it is used over, as
far as that runs along it, from below and from above. Inside the wedge
of the two extents that is the segment joining their far points, and not
the lesser distance. Outside it, at a corner past half a turn, it is the
region the verdict is used over, as far as that runs along the
direction, or else the face it lies in, or for a cone's axis the
rulings.

## The session box

**One predicate asks whether the region that geometry occupies is in the
box**. Beside it, the same doors ask the piece's carrier its stored
extent (Stored lengths, above), after the region. The box bounds each
coordinate, so it is a cube. A region is in it only where a bound that
holds it is: its cover, and toward a wall that cover passes, its own
support that way. One with a point known to be outside is refused as past
the box, and one whose bound alone reaches outside is refused as a limit.

It is asked by the door at which the region comes to exist, before
anything is decided on it: certification, of an edge and its ends; the
finished-body gate, of a body's faces; and the door that stands a body
somewhere by a map, of the body where the map puts it.

## A stored frame

**A stored frame means the rotation nearest its three axes**, which at
`f64` are never exactly orthonormal. A reader at `f64` reads the axes as
that rotation, and nothing measures how far off they are. At `Interval`
the frame is the enclosure of it.

The one place that stores a frame's axes is `held::Axes`
(`src/linalg/rigid_motion.rs`), whose doc lists every way in. An
operation that can add stretch, as a product of two motions, takes one
step back towards that rotation, `M − ½·M·(MᵀM − I)`. One that
rounds nothing, a translation or a product with a factor whose entries
are all 0 or ±1, stores what it computed, as does every product at an
enclosure scalar. No axis is truer than another. So two frames that
stored one direction bit for bit need not after a move, and that they
share it is held by their construction, or decided at the band. A frame
read from two stated directions, as a file's or a saved layout's, is
corrected only while that brings it nearer square. So its first reading
can move it by rounding, and written and read again it does not move.

**No door takes twelve numbers.** A motion is made by a construction, as
an axis and an angle, so a mirror, a scale and a shear cannot be
spelled.

## A stored direction

**A stored direction means the unit vector along its three numbers, and
one read, which returns that vector, is the only way to them.** Nothing
can claim that three numbers are unit already, and nothing measures how
far from unit they are. One type serves every direction that is stored
or moved.

Today a direction is made unit where it is made and where it is moved,
and taking its numbers never divides. *Not yet*: some formulas measure
the length of a direction they were handed and divide or multiply by it
([tracker row](../../work/oneround/formulas-measure-a-unit-directions-length-again.md)).
At `f64` a vector is divided by its length for as
long as that brings the length nearer one. The comparison only picks a
form: no decision reads it and nothing keeps it. So a direction that was
made or turned, made again from its own numbers, keeps every bit, which
a file's reader relies on: written and read back, it does not move. A
frame's axis need not, since it was corrected with the other two, nor
need a direction whose numbers a move only permuted: each can move by an
ulp.

At `Interval` making takes each component's range over the box. A move
keeps length over the reals, so at `Interval` and in symbols it stores
the image's own box or form, undivided: the symbolic tier does not know
that a frame's axes are orthonormal, and the root of the image's length
would part a moved line from its moved vertex. A move that only permutes
and signs the axes keeps the numbers at every scalar.

A frame is not three directions. It means the rotation nearest its axes,
which are corrected together (above), and it hands an axis out as a
direction, as it stands.

**A line's point at `t` is its origin plus `t` times that unit vector**,
so `t` is arc length. A rigid motion keeps arc length, so moving a line
changes no parameter on it.

The cost is one motion repeated many times. Its rounded matrix is not
quite a rotation, and the vertices take that stretch at every move where
the line does not, so a 1 km line's end leaves its vertex by about
6e-14 m a move. That decides something only near the least ε
([tracker row](../../work/oneround/a-long-chain-of-baked-moves-decides-true-parallels-apart.md)).

## Where a carrier is held

**A carrier is held at a point that its construction fixes, and that
point is part of the carrier from then on.** Where the geometry has a
point of its own, as a sphere's centre, it is that one. Any point of a
plane, a line or an axis would serve. There it is the point that the
author stated, where there is one, as a sketch's origin, and otherwise
one beside the piece that the carrier is made for. The choice is made
once, because the carrier's chart, and every number stored in it, is
measured from that point. A rigid motion carries the point with the body
and changes no coordinate in the chart, and a copy and a trim keep it.
Two records of one carrier may be held at different points, so whether
they are one is decided, and never read off their numbers.

A file's own point is kept where the session box holds it. Otherwise the
import moves it along the carrier into the box, before anything is
stored in the chart. *Today's means*: to the point nearest the world's
origin, of those the box holds, which reads the carrier alone. It is computed
exactly from the carrier that the import built, and rounded once
(`stored_point.rs`).

A cone is held at a point of its axis, with its radius there and its
slope, and, where no point is stated, at its apex if the piece that it
is made for reaches it. Its apex is otherwise derived, and is asked for
only by a reading over a region that reaches it.

*Not yet*:

- a cone is stored at its apex, which stands far off wherever a wall is
  nearly parallel to its axis. So no apex is asked its stored extent,
  and a reading from a far one is outside what "Stored lengths" promises
  (`work/oneround/a-cone-is-stored-in-steps-form-with-its-apex-derived.md`);
- the plane of a split drawn in the editor is held at its point nearest
  the world's origin, which can be outside the box
  (`work/oneround/a-planes-lines-and-cylinder-axes-are-anchored-at-their-point-nearest-the-box-centre.md`).

## The recourse rules at each door

DESIGN `[tolerance.recourse]` holds the rules: one message and one
recourse for each decision. This is how the doors apply them.

### Which ending a refusal offers

| The ending | Where it is offered |
|---|---|
| *Make the two one construction* | only where the refused side is a coincidence that a shared construction would decide |
| *Move the geometry*, in the decision's own lever | always |
| *Tighten the tolerance* | only where the refused margin is a size the user may intend, and a smaller ε decides it. It is conditional and carries the value: "if this size is intended, tighten the tolerance below m/K". So never where the sign is certain, and never on a decision that passes only at Zero, whose margin is a miss and not a size |
| *Allow more work* | only where a cap was reached (DESIGN `[failure]`), and then first, beside the decision's own lever, since it changes nothing in the model. Never where refining had stopped narrowing the question |
| *Loosen the tolerance* | only where nothing else could be offered: a limit of the kernel's approximation. It says that this may be a kernel bug worth reporting |

A decision whose refused side is a coincidence that a construction could
decide composes the first three (`COINCIDENCE_RECOURSE`). An
`unproven-coincidence` finding refuses nothing, and its recourse is one
construction, or an assertion at its site. Each arm added to a decision
says which ε_input story it belongs to, or why none (ε_input is the
least precision a user might care about, DESIGN `[tolerance]`). A change
to a document's ε reports what it flips at the change itself.

### The decision is a type

**A decision is a closed type at its site**, so its recourse is an
exhaustive match and never a lookup by name. Each deciding module
declares its predicates as an enum (`geom_core::decisions!`). The decide
door takes a variant and returns the escalation typed by it, so a site
cannot re-key one. Where an escalation leaves its family it is held as
one erased token, and a higher crate maps a lower crate's key totally
onto its own decision. The text `<crate>::<Enum>::<Variant>` is derived
from the type, is written only where a decision leaves the process, and
routes nothing.

**A decide door takes a decision and never text**, so a name no module
declares does not compile. Where the question is the caller's own, or is
read back from an earlier verdict, the door is handed the erased token as
`geom_core::Handed` and returns the bare `Indeterminate`.

**The key is held by the escalation, not by what is built from it.**
`Indeterminate` has public fields, so one can be written by hand under a
decision no door took.

**A Boolean site does not write the question of an escalation it raises.**
`topo::BooleanError` holds the question and the reading as one
`topo::AskedReading`, which only the maps of `boolean/refusal_routes.rs` build:
the question follows from the family that decided, or from the variant a
lower error refused with. Two things that does not say. A lower error's
variant holds the reading its own code put there, erased, so whether it is
the right one rests on that code. And a type that two consumers ask
different questions of has a map for each, which the site names. Both are
listed in `work/ciw/census-a-witness-yields-its-own-decision.md`.

`Indeterminate` carries data and no recourse. The site that knows the
decision adds the one ending.

### At the import door

**ε_in says how far a file's own data may be trusted to coincide**
(DESIGN `[import]`). It governs what the data is evidence of, and how
far healing may move geometry. Refusals about that are named in ε_in,
with the value the margin gives. None offers to keep a size below ε_in,
since the file does not intend one. Within ε_in every band-decided
reading ends in the door's one sentence and the lever.

**Certification runs at ε**, on what the file is read to describe. A
miss beyond ε and within ε_in names re-exporting the file more
precisely, and offers no tolerance: ε_in is not a setting to certify at.

### How a definite reading ends

A reading that shows no size, or that is certainly on the refused side,
ends by that side (`geom_brep::recourse::RefusedSide`): the geometry can
be moved (`Lever`), two stored facts contradict each other
(`StoredContradiction`), or no door mints such a value (`Unminted`). A
reading that may still show a size ends in the lever.

| Refused side | At a build | At the import door, past ε_in | Over a body at rest |
|---|---|---|---|
| `Lever` | the lever and the note | the lever and the note | the lever and the note |
| `StoredContradiction` | the lever and the note | `DAMAGED_FILE_ENDING` | `KERNEL_OR_FILE_DEFECT_ENDING` |
| `Unminted` | the lever and the note | `DAMAGED_FILE_ENDING` | `KERNEL_OR_FILE_DEFECT_ENDING` |

**The door alone names the culprit** (`ReadAt::culprit`): at a build the
kernel, at rest the kernel or the file, and at the import door the file,
since a bad file can reach every defect ending there. A sound file that
reaches one is a kernel bug to fix, not a reason to hedge the words. The
note on an unreadable margin follows the same choice. Endings that are
constants at their own site name the culprit their door gives, and one
that the import door renders takes that door's. So do the findings of the
import's at-rest gate: the validator is the same function at the same
tiers, its finding is typed data, and the import ends it as the file's.

At a build the last two reach these words only from a refusal made by
hand, since the kernel's own ends as a kernel bug, or is its input's
fault.

**The span checks.** An interval that certainly does not fit its carrier
is reported by the public certification doors as their input's fault
(`CertifyError::StatedInterval`). Where the edge is one that the kernel
itself holds, moved or split at the run's own band, the caller says so
(`topo`'s `Origin::Kernels`), and the refusal is a kernel bug and
panics.

*Not yet:* a body at rest ends in words where DESIGN's clause (iv) calls
for a panic
(`work/encl/at-rest-stored-contradictions-and-unminted-sides-panic-once-import-validates-everything.md`).

## A number told to a person

**No refusal, recourse or readout formats a scalar itself.** A number
that a sentence quotes is a *told* quantity (`Told`), built while the
scalar is in hand, and a refusal's payload holds that. It holds the
reading (a value, an enclosure, or unreadable), the dimension, and the
role, and it says the number and its unit. It offers no arithmetic, no
order and no way to read a computed number back, so nothing can decide
on a payload. A refusal type therefore declares no bare `f64` or `T`.

The role is where the number came from, and fixes how it is spelled:

| Role | What the person reads |
|---|---|
| **Given**: the caller's or the file's own | exactly what was received, in the shortest digits that read back |
| **Computed** length | the shortest spelling within the finer of ε/10 and four significant figures, and never finer than the spacing of floats there |
| **Computed** angle or ratio | four significant figures. ε is a length and says nothing about these |
| **Compared**: two numbers whose order the sentence states, or a reading beside its own threshold | each to the first precision at which they read in that order |
| **Offered**: a bound to be typed back | the shortest spelling, on the computed grid, that lies on the side that works when typed |

An enclosure reads `[lo, hi]`, its ends rounded outward, and a zero of
either sign reads `0`. Two told quantities are equal when role,
dimension and reading are, and a dump shows the reading exactly. A test
that means "the person reads this" compares the telling in a named
notation.

**Text that must be exact is not told text**: a serialized form, a dump,
an editable field. A field shows a written value's exact spelling in the
unit it was written in, and never in exponent form, because it is edited
a character at a time. A driven value is a readout, and is told.

**A refusal is said in its reader's notation.** A told quantity has no
`Display` of its own, so it cannot be said without a notation. A
refusal's `Display` is its telling in metres and radians. A failure is
told in one notation, chosen per dimension by the first of these that
names a unit: the written unit of the slot its lever edits, the unit
that the failing node's written values share, and the GUI's working
notation. So a sentence that compares two numbers says both in one unit.
An offered bound reads in the unit of the field it is typed into.
Editor-core chooses, since it holds the written units. The unit depends
on the notation and the number's dimension, and never on its value.

**A number in a unit is the exact decimal times the unit's exact
factor**, rounded once. Every door that takes one reads it so, the text
door and the Rust and Python ones, which read a float by its shortest
decimal. The tolerance is always told in metres, because it is set in
metres.

## The spline layer's pairing rule (SPLINE-DESIGN S1)

**S1 — a proof about a structure travels with that structure.** A span's
index means something only for the knot vector it was found in, and a
window only for the curve whose net it selects. So each *borrows* its
structure and is never a plain value: `Span<'a>` holds `&'a KnotVector`,
and `CurveWindow` and `SurfaceWindow`, in `geom`, hold the curve or
surface beside its spans. It follows that:

- **A door restricted to a span takes the span and nothing beside it.**
  It reads its knots and coefficients through the borrow. A door that
  took both would have two arguments that nothing relates.
- **Only the structure mints one**, from `&self`.
- **No door checks the pairing, and none has a refusal for a mismatch**,
  since a mismatch cannot be written.
- **Equality is the address of the borrow**, with the indices. Two equal
  knot vectors at two addresses are two structures.
- **A borrow cannot outlive what it borrows.** Every knot operation
  returns a new value, so a proof about the original still names it.

**Coefficients are paired with their knots the same way**, by two types
according to what may be claimed. `SplineCoeffs` holds the nonrational
doors and `RationalCoeffs`, which has weights, the rational ones. So a
rational claim without weights, and a bound that ignores weights it was
given, cannot be written. The count is checked once, by the mint
(`KnotVector::with_coeffs`, `with_rational_coeffs`). That the weights
are positive is a fact about values, and is checked at each window. A
net beside the vectors it was made for is a `TensorCoeffs` or a
`TensorChannels`. Nothing stops a *new* door that takes a net beside two
vectors from compiling, so review has to.

`InteriorKnot` holds a value proved interior without its vector. It
guards only together with the privacy of its two consumers, so it stays
private to the crate.

## Open

- What a dihedral along a curved edge holds each face against (the other
  face's tangent plane at a station, or its carrier), and the site and
  region of the joint turn at a pole. Both are levered from the span's
  middle, which proves only claims about every point.
- What a section's class holds its reach against, where a tilt's
  definite arm decides the class (a plane and a cylinder's rulings or
  conic, two cylinders' parallel or crossing axes, a plane through a
  cone's apex), and which points of it are known.
