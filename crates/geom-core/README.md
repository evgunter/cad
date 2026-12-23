# geom-core

`geom-core` is the scalar substrate: the [`Real`] ring the kernel evaluates
in and its instantiations (`f64`, `Dual`, `Interval`, `Sym`, the `Probe`
recorder), the certified decision door (`Decide`, `Band`, `Tol`), linear
algebra, and the **B-spline/NURBS structure layer** in `src/spline/`.
Nothing here knows about topology; nothing here decides anything a caller
did not ask it to.

What this page holds:

| Section | The question it answers |
|---|---|
| Numbers in and out of a scalar (DL5) | When an `f64` may be read off a scalar, when one may become a scalar, and where a dual is admitted |
| Asking a scalar's expression (E12) | Who may ask whether a value is zero as a function of the document, and what a `Sym`'s number is |
| Choosing among spellings of one quantity (W1) | Which of two formulas for one value is used |
| Float rounding | What is assumed about rounding, and what a formula or a stored form owes for the assumption to hold |
| Levers and extents | At what length a tilt is held against ε, and what region that length is read off |
| The session box | What region is asked whether it is in the box, and who asks |
| A stored frame | What twelve rounded numbers mean as a rigid motion |
| The recourse rules at each door | How a refusal ends, at a build, at the import door and over a body at rest |
| A number told to a person | How a number in a sentence is held and spelled |
| The spline layer's pairing rule (S1) | Why a span or a window cannot be used with the wrong structure |

## Where in the code

| Area | Modules |
|---|---|
| The ring and its instantiations | `src/real.rs`, `src/dual.rs`, `src/interval.rs`, `src/sym.rs`, `src/k_stats.rs` (the `Probe` recorder) |
| Decisions and tolerance | `src/predicate.rs`, `src/tolerance.rs`, `src/bit_identity.rs` |
| Refusal text | `src/told.rs` (`Told`, the told quantity a refusal's payload holds and a sentence quotes, and `Compared`, two of them told in their order: "A number told to a person" below), `src/readable.rs` (`Readable`, an `f64` spelled exactly, for text that must read back) |
| Exact arithmetic | `src/exact.rs` (`two_sum`, the error-free transform a structural door decides a real identity with; `Expansion`), `src/exact/dd.rs` (`Dd`, double-double arithmetic, each operation a double-word algorithm with its error bound cited), `src/exact/dyadic.rs` (`Dyadic`, an exact `m · 2^e`, and `decompose`, the home of an `f64`'s decode; the readers still on their own bits are listed in `work/tesslane/test-only-f64-decodes-read-their-own-bits.md` and `work/tesslane/quantitys-f64-decode-sits-below-its-home.md`), `src/exact/ring.rs` (`ExactRing`, the ring an exact predicate is evaluated in, and `det3`, the one body of every orientation determinant) |
| Linear algebra | `src/linalg.rs`, `src/linalg/` |
| The planar arc carrier | `src/arc.rs` (`Arc2`: centre, radius and signed sweep, the one arc value `profile` and `geom-brep` share, and its one evaluation) |
| Two coplanar circles | `src/arc/pair.rs` (`Circles`: the identity, external, reach, internal, nesting and secant margins and the radical foot and half-chord, from one `d`, `r₁ + r₂` and `r₁ − r₂`; `CirclesAt`, and `Circles2` in the plane: the foot and the chord's ends placed at the centres) |
| Knot structure | `src/spline/knots.rs` (`KnotVector`, `Span`, `InteriorKnot`), `src/spline/locate.rs` (`SpanLocate`, `SpanSet`) — the S1 clause below |
| Knot algebra | `src/spline/algebra.rs` (insertion, refinement, removal, degree elevation, the union-and-refine routine) |
| Evaluation and bounds | `src/spline/basis.rs` (basis values and derivatives), `src/spline/hull.rs` (the C2.2 sup-norm mechanism), `src/spline/blossom.rs` (the certified blossom of a span window, every level through `Certification::between`), `src/spline/compose.rs`, `src/spline/net.rs` |

## Numbers in and out of a scalar (DUAL-DESIGN DL5)

A *bracket read* is `Bounds::lo`/`hi`: it turns a scalar `T` into an
`f64`, and so drops whatever else the scalar carries, a dual's tangent
or `Sym`'s symbols. A *lane door* is a bound that keeps such a scalar
out (`CertifiedBounds`). *Re-entry* is a computed `f64` turned back into
a `T`. Three clauses say when each is right, and every other statement
of them (`real.rs`, `dual.rs`, the bounds census) cites these and
restates neither.

### DL5.1: the read

At a dual a bracket read returns the base scalar's bracket, bit for bit.
A read that is legitimate at the base scalar therefore needs no lane
door, provided the `f64` it yields never re-enters `T`. That `f64` ends
one of two ways:

- it **leaves**: an error field, a box, a report;
- it is **only compared**: a branch, an index, a flag, the pick of
  which candidate is built or reported.

Neither owes a tangent. The branch taken carries `T` values computed at
`T`, with their own tangents, exactly as `min` returns its winner's. A
read that mints a certificate object or feeds a `CertifiedEnclosure`
consumer is never exempt: it takes a lane door. Whether a bracket may
decide anything at all is not this clause's question; that is the
`Bounds` scope rule's ("brackets never decide", `real.rs`), at every
scalar.

### DL5.2: re-entry

A runtime `f64` does not become a free `T` because a `T` was the only
spelling to hand. Structure is still found at `f64` (a search, a
subdivision, a comparison), and what that hands back is sorted by what
the `f64` is:

| The `f64` is | What the code does with it |
|---|---|
| a bound to decide against: a floor, a rounding pad, a lever arm, a hull bound | decides at `f64`, or carries it as an `f64` allowance term of the margin. It never becomes a `T` |
| a place the code chose to evaluate at: a sample, a station, a cell corner, the point a cell is subdivided at | hands it to the evaluator as an `f64` argument, and gets the point back on the value channel ("A place" below) |
| data the model determines, built whole at `f64`: a wall skinned through its sections, a profile's arcs | builds it at `T`. The construction is the data's definition, so there is nothing to check a lifted copy against |
| a constant: a number no valuation of the document's unknowns moves, the structure the run selected held fixed (`[scalars]`' continuous choice) | enters through the door that shows why it is one ("A constant" below) |

The table sorts an `f64` that re-enters. It governs generic `T`: code at
a concrete scalar answers for that scalar's contract alone, and at the
concrete `Interval` an embed claims only that the `f64` is exact.

#### A place

A place is an `f64` chosen from values. The code hands it to the
evaluator as an `f64` argument, and gets the point back on the value
channel (`T::Value`: the scalar with its tangent removed, `f64` at
`Dual<f64>`, `Interval` at `Dual<Interval>`, the scalar itself
elsewhere). Inside the evaluator a place is a `T` that moves with
nothing, a zero tangent at a dual, and no caller holds it as one; what
is evaluated there can be decided on, and is not a `T` a body can hold.

A place may be read off a value only inside an operation whose result is
the same set at every place it could have been, and it leaves that
operation only inside that result (an anchored axis point carries its
place).

In the expression graph a number the code chose (a sample of a schedule
fixed in advance, a split point, an anchor's middle) is a node of its
own carrying that number (today `Real::from_place`): it is the same
number at every member, so a read of the expression over the box that
chose it, by either of its methods, takes that number as its enclosure,
and the identity test and the re-valuation instrument take it as an
unknown, since a build at other values would choose another place.

A solved value that is only evaluated at (a foot, an iterate of a
search) is a place too and takes this rule, but it stands in for each
member's own root, so it enters the expression as an unknown, which the
expression's read does not take at its number (E12); the value channel
still reads it at its point.

A station along a span whose ends are held at `T` is formed at `T` by
the span's own method from those ends and two integers (`i` of `n` along
it): it re-enters nothing and is no place, and the method can make
nothing but a point of its span.

#### A constant

A constant enters through the door that shows why it is one:

- a literal through a door that takes only a compile-time constant;
- an integer (a count, an index, a degree, a rational's part) as an
  integer;
- a share that `f64` structure holds bit for bit (a knot, a break) as
  the pair of integers it is the quotient of, through a door that takes
  that pair and never an `f64`;
- a setting of the run (its tolerance, an evaluation option) as the
  setting's own type, whose door builds the claim at `T`;
- an authored value through the document's parameter door;
- a test's number or setting (a fixture's coordinate, a second computing
  frame) through the test's door, which only test builds compile.

No door enters a quotient as a bare number. A number another formula
must agree with exactly (a joint's angle, an authored rational) is
computed at `T` from its integers and literals, never entered as their
rounded quotient. A count of the structure the run selected is a
constant however that structure was selected (a refinement, a banded
decision); an integer that encodes a value is that value. A door shows
the source at the call and cannot check it: the source is what review
reads.

#### A proposed value

A proposed value the result is built on is admitted by its check. A
value is proposed only where nothing else will do: it has no closed form
to hold in `T`, so an `f64` routine picks the number that is stored, and
there is a description to check it against other than itself. A root, a
foot or a crossing with no closed form is one number proposed for a
value the model does determine, its root: what the search chooses is
which number stands for the root, not where the root is. A curve fitted
through measured feet (an edge's image in a spline wall's chart) is a
net of numbers, one of many that would serve.

A proposal is `f64` by type until one door admits it: the candidate and
its check go in, the door enters the candidate in `T` and runs the check
there (for a number, that it lies within the bracket its search closed
on, inside the enclosure of the model's root its search proved, and that
the residual of the equation it solves reads zero within the band: for a
crossing, its point read against the face; for a foot, its offset along
the carrier; for a fitted image, the certificate that the wall composed
with it stays within the band of the carrier), and the admitted `T` with
what the check produced, or the refusal, comes out.

At `f64` a search for a crossing proves which root a number stands for,
not how near it lies: the number's residual reads zero within the band,
but rounding over the crossing's sine can carry the sign change the
search closes on more than the band from the model's root along the
curve. So at `f64` the enclosure a crossing's search proves is the piece
of the curve shown to hold that one root and no other (today, a monotone
piece whose ends read past the band on opposite sides), and the bracket
the door admits a number within (today, two adjacent floats where the
walk proves each end's sign, longer where the band decides an end) says
which number is stored, not how far it lies from the root.

A caller cannot have the `T` without its check, so what the value claims
is what was checked: this number lies within that enclosure of the true
root and its residual reads zero, this curve serves, never that it is
the true root or the true image. Whether the point at an admitted value
meets a further condition (a corner within ε of the carrier it is
re-anchored to, two solved corners agreeing) is a decision read at the
admitted value with its bound, not part of its admission. Where the
value has a closed form it is not proposed: it stays in `T`. At `Sym` an
admitted value is an opaque unknown and claims nothing. The admitting
doors are bounded `Certifies` (DL5.3), so no number carrying a
derivative reaches them.

The rule admits three callers of `Real::from_computed`: the doors, a
scalar's own impl, and the private step of an evaluator that is handed a
solved value it only evaluates at (a place, which enters as an unknown).
A step for a number the code chose calls `Real::from_place` instead. A
call the rule does not yet admit is owed to a work item and marked where
it stands (today `scripts/gates/from-computed-sites.sh` holds the list).

A stored crossing parameter's door has a dual side beside the admit
door: at a dual the base scalar's admit door runs on the value channel,
in the same build, and the dual side keeps the admitted value's bits and
adds the tangent of the equation the root solves (`dt/dp =
−(∂F/∂p)/F′(t)`, or `−J⁻¹·∂R/∂p` against a chart); the dual side makes
no finding of its own (DL5.3), and refuses where the tangent it owes has
no bound (DUAL-DESIGN DL3). A dual's value reaches the admit door and
its tangent never does; where the lift is not built, the dual side
refuses as not implemented.

#### What is decided from an admitted value

Nothing is decided from an admitted proposal beyond what its check
bounded. Another candidate the same check would admit could have been
drawn, so a reader that reaches a decision (a point at an end or clear
of it, inside a trim or on its edge, two roots apart or one) gives the
answer every admissible candidate gives: it asks its question of the
model's own description, the proposal only saying where to look, or it
carries the check's bound as an allowance, and where it can do neither
it refuses as unresolved at the band. The door therefore returns the
admitted value with that bound: how far another admissible candidate
could lie from it, in each direction a reader decides on (for a fitted
image, the certificate's envelope; for a crossing parameter, the length
along the edge of the bracket its search closed on, which at `f64`
bounds which number was drawn and not where the root lies, as well as
the distance across the face). A check that bounds less than its readers
decide on is widened, or the reader re-posed.

A decision about where a crossing's root stands against a feature (an
end, a trim edge, another root), searched or closed form, is asked of
the model in a form the crossing's sine does not enter (today: whether
the curve comes within the band of the trim edge; whether the end's
point lies within the band of the surface; whether the curve between the
two roots stays within the band; whether a fillet ended at its leg's
end, tangent there, stays within the band of the other leg). Where the
model puts the two within the band of each other, the root and the
feature are one meeting, which is the answer and where the body is
split. Where it shows them apart, the side is read at the stored number,
which stands on the root's side, since the curve between the stored
number and the root stays within the band of the surface, and so cannot
pass the feature without meeting it. Where it can do neither, the reader
refuses as unresolved at the band.

The check is the one decision a proposal may change, and its refusal
says which it is: no candidate passes, which a person can act on, or the
one drawn did not, which is the kernel's own frontier.

#### Which values the door is for

The door is for a value the body stores: a parameter an edge is split
at, an end an edge is re-anchored to. A solved value that is only
evaluated at, to decide (a normal read at a foot, an iterate of a
search), is a place, and enters the expression as an unknown, not at its
number, since it stands in for each member's own root.

At an enclosure scalar the admitted value is one number, or one net, for
the whole family: a parameter or an image the construction states, the
same for every member, with every member's point there, or every
member's wall composed with it, checked within the band. The number is
not an enclosure of each member's own root; its bound is: the enclosure
its search proved holds every member's root, so a reader answers for
every member or refuses. Where no one number reads on for the whole
family, the site refuses. A parameter solved in closed form is an
enclosure of each member's own root held in `T`, and a searched one is a
number with that enclosure beside it: both are read as every member's
root.

### DL5.3: where a dual is admitted

A dual belongs where the build and its measurements run. Whether it
reaches a read is said by what the read's verdict ends in:

- **A certificate the body holds, or a finding** (the build refuses).
  This is certification. It is closed to a dual by type, on its
  interior as well as at its doors: no number carrying a derivative
  enters it. In a dual build a finding is made by the base scalar's
  own code, on the base body a finish copies out or, at a door, on the
  value channel (DL3); the dual makes none.
- **A selection** (a side, a sign, a count, which of two constructions
  is built). This is a decision, and a dual takes it on its value
  alone (DL1). A selection is piecewise
  constant in the inputs, so it has no tangent to get wrong. Code a
  dual reaches through its value view returns a selection and nothing
  else, by its return type: no `T` comes back, since a number solved on
  the value and re-entered as a `T` would claim a zero tangent. A
  selection reached through the value view may rest on certifying
  arithmetic at the value scalar: it holds no certificate, and its
  refusal refuses the build.

A certificate's verdict never selects a construction: its refusal is a
finding, or the gap of its lane. A door that both builds and certifies
is two functions (derive, generic over every deciding scalar; certify,
over `Certifies`), so a dual derives what the model determines and holds
no certificate.

#### How construction reaches a certify half

Construction that runs at every scalar reaches a certify half only
through the scalar. `Real::certified` takes the half as a value whose
one method is bounded `Certifies + CertifiedBounds`, runs it where the
scalar certifies, and holds its record as the scalar holds one
(`Real::Carries`); at a dual it runs nothing and holds `Uncertified`.
The dual's side is that one impl and is written for no door. A record is
opened only by code bounded on a certifying trait. The refusal of a
certify half is a finding: construction propagates it and never branches
on it. What a certificate measured is read only by certification: a
construction or a decision that needs an allowance from a check takes
the bound the check decides against (the band), never the number it
measured. A door whose dual side builds something (a stored crossing's
tangent) is not a certify half: it is a per-scalar trait with a body on
each side.

#### An admitted value at a dual

A proposal (DL5.2) has no derivative the model determines, so the
variants that hold one hold it in a type that is the value where the
scalar certifies and has no values at a dual (`Real::Admits`). Only the
door that admits a proposal makes one; its readers are written for every
scalar, a dual's arm being unreachable because there is nothing to reach
it with; and nothing at run time says so. Nothing maps one. A body keeps
an admitted value as it was admitted, or derives it again through that
door. On another sheet of its chart it is read beside its deck element
(C4 in `crates/geom-brep/README.md`), and at another scalar only where
that scalar certifies; what a reader computes from it there is held in
no `Admits` and is never stored in a body, and takes the stored value's
band as its allowance, with the rounding of that computation beside it.
The door's entry returns the value already held, so no other code makes
one. A solved value the model does determine (a crossing parameter a
body stores) is owed to a dual with the tangent of the equation it
solves; where that construction is not built, the dual build refuses
there as not implemented.

#### What closes certifying code to a dual

Code that certifies is closed to a dual by these:

- `Certifies` is the bound that says a scalar certifies and nothing
  else. It grants no bracket read, so it is free to write: no list,
  no ratification. Only a bracket read is gated. A dual does not
  implement it.
- Every lane type is declared over `T: Certifies`, so every function
  that names a lane carries the bound.
- A scalar's lanes are an associated type with no values at a dual,
  never an `Option` a dual answers `None` to. This is said of a lane
  absent because the scalar does not certify. A lane absent because
  its derivation is written at some scalars only (the offset fit, at
  `f64`) is a different fact, and refuses as not built.
- In a file listed as certification code, a generic item without
  `Certifies` fails the gate.
- A bound says which scalars the code has a meaning for. It is not
  widened to every scalar the body happens to compile at, and no work
  is done to support a scalar the code has no meaning for.

## Asking a scalar's expression (ERROR-DESIGN E12)

**EX1 — the expression is a type, and the question is its method.**
`Real::Expression` is what a scalar carries beside its value: at
`Sym<T>` the node its value was computed as, and at `f64`, `Interval`,
`Dual<T>` and `Probe` a type with no values (`NoExpression`), as a
dual's lanes are (DL5.3). E12's structural question, whether a value
is zero as a function of the document's variables, is
`Expression::proves_zero`: a method of the expression, so it cannot be
written against a number or against a generic `T`. Generic code
reaches it through `Real::expression`, and at a numeric scalar the arm
that asks is unreachable by type; no impl answers "no". Code whose
whole meaning is symbolic takes the expression, or a bound only the
symbolic scalar meets. `Real::register_equal` and
`Decide::free_identity` are methods every scalar answers: a numeric
scalar's `register_equal` checks the claim at its value and records
nothing, and its `free_identity` drops the identity
(`work/decide/register-equal-and-free-identity-are-answered-by-every-scalar.md`).

**EX2 — a `Sym`'s number is its node evaluated.** The build is generic
code that branches on numbers, so a `Sym<T>` run records a trace: each
op computes `T`'s number, so the run takes the plain run's branches,
and mints a content-hashed node beside it. A `Sym`'s number is its node
evaluated at `T` under the run's inputs. Inputs are leaves whose number
comes from outside: a literal, π, a parameter, an opaque value, a
place (a number the code chose, held on its node), the free variable. Every other number is made by one function from the op
and its operands' numbers, which re-valuation also calls; a reading of
`Real` that is more than one operation (`difference_dot`,
`harmonic_belly`, `quartic_sign_algebra`, `sin_of_a_twelfth`) and
division are entries of it. `Sym`'s fields are private to that
function's module, so a number its node does not compute is written
only by the named exceptions there, each with its reason:
`meet_readings`, `free_identity`, the change-of-scalar lift (a sealed
`Lift` carries a number to another scalar on the same node), and the
enclosure hull, numbered from its operands' enclosures and not their
reals, which re-valuation declines. The node table holds no numbers: one node is read
at several scalars and over several boxes, so a number belongs to a
`Sym<T>` value and not to its node.

## Choosing among spellings of one quantity (W1)

**W1 — a spelling is chosen by what its width and its error scale
with.** When two spellings of one value disagree at some scalar (a
point turned about an axis, a point on an arc, a restricted range of a
description's parameter):

- **Scale.** Width or error proportional to the geometry's own scale (a
  radius, a chord, the split parameter's own rounding) is the floor.
  Width proportional to the distance from the world origin, or
  inherited width multiplied at each restriction, insertion or cut a
  value goes through, is a defect: it rejects the spelling at every
  scalar. Rounding added once per step is the floor.
- **Among spellings that pass:**
  - a difference of a few ulps of the coordinates at f64 decides
    nothing;
  - prefer the spelling that is the quantity's definition;
  - break a remaining tie on Interval width at the input widths real
    producers hand it, since a width no producer makes is not evidence;
  - and on f64 error against an exact reference, never against a
    carrier, whose agreement is not accuracy.

## Float rounding

DESIGN `[simple.conditioned]`: every computation is posed
well-conditioned where its result is decided, and at `f64` is then
computed as if exact. One check, on the run, says how much rounding
there can be; no site charges any.

### The run's admission rule

The run is admitted or refused at one door (`Tolerance`). The *admission
floor* (`ADMISSION_FLOOR`, `SHORT_CHAIN_ULPS · u · box`) is the rounding
of a short, division-free chain of operations on in-box coordinates: a
fixed count of unit roundoffs times the session box. The *headroom* is
`(K − 1)·ε`, the room between "the same point" (within ε) and
"definitely apart" (beyond Kε). A run is admitted only where ε is at
least ε_min(K), the larger of the admission floor over K's headroom,
`ADMISSION_FLOOR / (K − 1)`, and a coordinate's spacing at the box edge,
`u · box`. The check is a comparison against a constant, so the least
admissible ε follows from K: a smaller K costs a larger least ε. K must
exceed 2 (DESIGN `[verdicts]`). *Not yet enforced:* the door admits any
K > 1 (`work/onecopy/ks-admitted-floor-rises-above-2.md`). This is the one statement about rounding, and no site
charges it.

### Re-posing, never charging

A quantity a formula would divide by that can vanish (a sine, a radius,
a determinant) is a pose decided first (coaxial, parallel, tangent), and
the formula divides only on the pose's definite arm.

**An arm of a pose** is owed what its reader acts on it as. An arm read
as where geometry stands (parallel, so nothing meets inside; tangent; in
the plane; crossing) is a claim over the extent it is used over and is
decided as one. An arm that only lets the formula divide is the band's
verdict on the divisor, and what the quotient yields is proved by its
own reading where it is used. Today the divisor is held at the
quotient's budget, read from below; a loss of digits in it is re-posed
away, and an arm that fails the budget is refused in band and names no
pose.

**Where what is decided is singular at that pose** and no re-posing
removes it (the least turn's pole), the pose's band also reaches as far
as the quotient's lever passes the run's *rounding reach*, `R = box ·
(K − 1)·ε / ADMISSION_FLOOR`: the admission rule read as a length, the
longest lever over which a short chain's rounding still fits the
headroom (a run is admitted exactly where `R` is at least the box). `R`
is read through one `Tolerance` door, never a site's own constant.

**A crossing's root's place along its curve**, searched or closed form,
is a quotient of this kind, its residual over its crossing's sine, but a
re-posing removes it: what is decided from that place is asked with none
of that crossing's sine in it (DL5.2), so the pole's reach does not
apply to it. A tangent joint is a place of the same kind as a crossing's
root: it lies along two of the body's curves where they agree within ε,
it claims nothing along them in any frame, and what is decided from it
is asked with none of its lever in it (today: a fillet's fit asks how
far its arc would move if the fillet ended at the leg's end). What is
built from a place is not decided from it: where the place's lever moves
the body's own points (today: a fillet's centre, which carries its arc,
as the sweep nears a half turn), no re-posing removes it, and the pose's
band reaches to the rounding reach as the least turn's pole's does.

**A read made before the extent it is consumed over exists** (a trace
read through a face chart's turn before the profile's loops resolve, a
datum's turn before its readers) is a selection: its pose is decided
over the session box, and its conditioning by the carriage that consumes
it.

**A formula that loses digits** where its result is decided (a squared
residual over a small `2r`) is re-posed (as a distance).

### Conics

A stored form that loses digits is re-minted in a well-conditioned form:
a conic is one of a family of placements behind the one `Conic` reading,
held about its centre or about a point of the arc it serves with its
parameter zero there; its construction fixes which, the same at every
size, and a construction whose centre runs off at a pose it can reach
holds the arc.

A conic is the curve its stored numbers state, and no reading replaces
it with a rounded copy: one held at its centre is read from its centre,
and so fixes a point of its arc only to the rounding of the centre's
distance and directions. A conic's position is the point it stores plus
two vectors times two functions of its parameter, and every reading of
where the conic is (at a parameter, along it, or of a point against it)
is read from that position. Its centre is a datum of the whole conic,
stored or derived.

**What a walk along a conic reads** at a point is the conic's own
position against the surface, as a distance, and the store and every
reader take the same read. On a torus the walk steps the surface's
polynomial, formed at the point from that distance; today its
fourth-derivative bound comes from 16 values round the turn. Its roots
are crossings' roots, and nothing tests their steepness.

### No site holds a rounding bound

A rounding bound is not a value a site holds: at `f64` nothing reads,
combines or decides one. What must account for rounding is evaluated at
`Interval`, whose enclosure is the bound. No `Margin` door takes
hand-written slack. At `Interval` an ill-posed formula is loud: its
enclosure lands in the band, which is terminal. The lane does not
certify around it.

The backstop is a tree gate on bare `f64::EPSILON` and on every use of
`running`'s charge doors (its `pub` items, and every call of a `with_…`
method that adds a charge to a `Rounded`'s bound) outside this crate, in
production code. Every site carries a marker with its class and reason:
a formula or a stored form owed a re-posing, a pose read at rounding's
zero, a conic charged from its far centre, an error-free transformation,
or a door that forms no charge of its own. A marker whose site has gone
must be removed. A test's reading of the unit roundoff is its oracle,
and is not scanned.

### Where an iteration stops

An iteration whose progress the spacing of floats ends stops on its own
progress, read off its iterates; its refusal names the stop that ended
it. The spacing of adjacent floats at a coordinate is a fact about
representable numbers, which a site may hold and compare exactly; a
count of spacings standing for a computation's error is an estimate,
which no site holds.

## Levers and extents

A tilt means something only through the displacement it causes at a
length (DESIGN `[tolerance.epsilon]`). This section says what that
length is, and what region it is read off.

### A verdict's lever arm

A lever arm (`Lever<T>`) is the arm of `Margin::levered`. It is the
length at which a tilt (a sine, a cosine, an angle between directions)
displaces the geometry it governs, and a reading is levered only where
that displacement is what is held against the tolerance. It is a length
of the geometry the verdict governs, never one a caller vouches for.
Today it is built from three sources: a read of the consumed extent, a
curvature arm `1/κ_rel`, or the session box where no geometry is in
hand. A question none of them answers to within ε gets the source or the
reading it needs.

The read runs one way: a length that places or sizes geometry is a read
of that geometry, not of a lever. Rates are not levers: they go through
`levered_inv` and the metric doors. A length a quotient's result must
stay within is its budget, read from below off the geometry consumed; it
is no arm of a width, and proves nothing about a point. A length that is
the reading itself (a residual, an offset, a stand-off) is the margin,
and a tolerance is the band's: neither is an arm. A dimensionless factor belongs to the
reading, not the arm. The point-level reads (two points' distance, a
point set's reach from a pivot) live beside `Lever` in `geom-core`;
covers and `Reach` stay in `geom_brep`.

A lever is never shorter than the region its verdict governs and no
longer than the site's own measure of it. A verdict is served only where
it holds at every length between the two. Where the two disagree the
reading is in band and is refused as one. A tilt times a lever is a
width, and a value at a point only where the consumed extent says: what
it proves is said there.

### The consumed extent

The consumed extent (`geom_brep::Reach`) is the region a verdict is used
over. It is one type, built only from the geometry consumed (an edge
over its span, a face's region, two faces' meet, a bounded carrier, each
read as its cover), never from a length a caller vouches for.
`ExtentBall` is its ball payload. A reach holds its region as a cover,
and the points known on it, and no carrier.

**A point is known on it** only where what places it shows it lies there
(a vertex, a point of an edge's carrier inside its span, a point of the
whole carrier of a face with no boundary, or a point of a face's carrier
decided to lie in the face), never on a caller's word.

**Where a verdict reads its datum** is derived from the extent, never
chosen: a datum fixed by a carrier's form (an apex, a centre) is read
there, and a datum free along an axis is read at the middle of the
extent's window along it.

**A verdict over the extent** is a claim about a function on it, a
point's stand-off: its distance from the other carrier, the plane,
surface or line the extent is held against. A claim about every point is
proved on a set that holds the extent, its cover, by any bound that
holds there, and stands over any part of the extent. A claim about some
point is proved at a point the extent is known to hold, as the stand-off
there, and stands over any extent that holds that point. Zero and a
definite sign are what one number decides. A verdict over an extent is
quantified over its points, and its name says how.

- `AllZero`: every point's stand-off is Zero, proved by a bound from
  above over the cover, decided Zero.
- `AllOnSide`: every point's is past the band on one side, proved by a
  bound from below over the cover, decided past it.
- `AllOnSideOrZero`: every point's is on one side or Zero, so none
  stands off the other way by more than ε, proved by a bound from above
  over the cover on how far the extent stands the other way, decided
  Zero or on the side.
- `SomeNonzero`: a known point's is past the band.

Each is a type that holds what proves it: an All claim its cover,
`AllOnSideOrZero` its side besides, and `SomeNonzero` its point and a
bound from below on that point's stand-off. `AllOnSide` proves
`SomeNonzero` at any known point; `SomeNonzero` proves no All claim and
refutes `AllZero`. `AllZero` is `AllOnSideOrZero` of both sides,
`AllOnSide` proves it of its own side, and a `SomeNonzero` on the other
side refutes it. An `AllOnSideOrZero` alone proves neither a contact nor
a definite sign. `SomeZero`: a known point's is Zero. It proves no All
claim, refutes `AllOnSide`, and is no type of its own. A number decided
past the band that is neither a bound from below over the cover nor a
known point's stand-off proves none of them. At one point the claims are
the band's Zero and definite sign. Where none of the claims a verdict
acts on is proved, the reading is refused, and its refusal says which:
in band where a number it read lies in the band, unread where no point
it needs is known.

**What a tilt proves.** A tilt moves a point by the tilt times its
distance from the line it turns about, which passes through the site the
datum is read at, and only the part of that motion across the other
carrier is stand-off. Two bounds hold over the cover, and either proves
a claim about every point. One is the cover's own range of the stand-off
against the other carrier, read without the tilt. The other, coarser, is
the tilt times the cover's far distance from that site, whichever it is:
the half-width of an interval about what the datum reads there. A
point's own stand-off is what the datum reads at the line plus the tilt
times a length only where the point is known to stand at that length
from the line and to move squarely across the other carrier (straight
out of a corner, against another direction out of it; in a plane face,
against a plane through a line edge of it). A definite sign of a datum
that turns about a known line is levered from that line, and so is its
Zero. Today: a dihedral along an edge, over the narrower face's run
(`crates/topo/README.md`, tier 3). A record holds a lever, read
from below and from above, in place of its region only where its
verdicts all read from one site over one extent; a record whose verdicts
read from different sites, or are used over different extents, holds its
region.

A lever read from one point is known from another only to within the
distance between the two, and a datum read at the first has their offset
as a term of its reading at the second, in metres.

- *Two edges out of one point.* One lies on the side of the other, about
  the normal of the face they are read in, on which it first stands
  clear of it, going out over the part where both run: as far as the
  lesser of their two far distances from the point. Two vertices within
  ε of each other are one point here, and each edge is read where it
  stands. The side is proved on a part of that, from the point out to a
  point known on the shorter edge: the known point is `SomeNonzero` off
  the other edge on that side, and the part is `AllOnSideOrZero` there.
  Such parts are nested, so no two can disagree, and the verdict says
  nothing past its part. The two run together only where the whole part
  where both run is `AllZero`; a shorter one says nothing, since any two
  curves out of one point are within ε near it. Where the two bound no
  common face, what is read is that they stand clear, and in which
  direction.

  The stand-off is from the other edge itself: a surface through that
  edge stands in for it only where it is shown to cut the face squarely
  enough. The tilt between their tangents proves a side only where the
  edges' bend is bounded over the part. Between straight edges the known
  point is the shorter one's far end, and its stand-off is the tilt
  times that length.
- *A direction drawn between two such edges* has no extent of its own.
  It is a line that an edge out of the point is held against. A verdict
  on the direction itself, against a surface, reads the extent it is
  used over, as far as that runs along the direction. Inside the wedge
  of two extents that is the segment joining their far points, each read
  from below and from above, and not their lesser; turned outside it (a
  corner past half a turn), that same part; else the face the direction
  lies in, or, for a cone's axis, its rulings.

## The session box

The session box is one predicate over the region a piece of geometry
occupies, never a carrier's stored terms. The region is read from
outside as its cover, and from inside off points known to lie on it. The
box bounds each coordinate (`[tolerance.units]`), so it is a cube. A
region is in the box only where its cover is. One with a point past it
is refused as past the box. One whose cover alone reaches past it is
refused as a limit. The door at which a region comes to exist asks it,
before anything is decided on that region: certification asks it of an
edge with its ends, the finished-body gate of a body's faces, and the
door that stands a body by a map of that body where it stands.

## A stored frame

A rigid motion stores three axes and an origin, and at `f64` the axes
are never exactly orthonormal. The frame means the rotation nearest them
(the orthogonal factor of their polar decomposition), and nothing
measures how far they sit from it: at `f64` a reader reads the stored
axes as that rotation, and at `Interval` the frame is the enclosure of
it. A mint whose arithmetic can add stretch (a product of two motions, a
carrier's frame moved by one, a spin) takes one step toward that
rotation, `M − ½·M·(MᵀM − I)`, which over the reals leaves it where it
was. A mint that rounds nothing (a translation, a product with a factor
whose entries are each exactly 0 or ±1) stores what it computed, and at
an enclosure scalar a product is kept as computed. No slot of a frame is
its axis more than another, so two frames that stored one direction bit
for bit need not after a move: that they share it is held by their
construction, or decided at the band. No door takes twelve numbers for a
rigid motion. One is made by a construction (an axis and an angle; an
origin, an axis and a reference direction; an aim), so a mirror, a scale
or a shear has no spelling.

## The recourse rules at each door

DESIGN `[tolerance.recourse]` holds the rules: one message and one
recourse per decision, the recourse following from the decision and its
verdict. This section says how each door applies them. For every arm
added to a decision, name which ε_input story it belongs to, or say why
it belongs to none.

### Which ending a refusal offers

| The ending | Where it is offered |
|---|---|
| *Make the two one construction* | only where the refused side is a coincidence a shared construction would decide ([coincidence]) |
| *Move the geometry*, in the decision's own lever | always |
| *Tighten the tolerance* | only where the refused margin is a size the user may intend and a smaller ε decides it: the band-decided arms (in band, or Zero where Zero does not pass) of a decision that passes on a nonzero sign. It is conditional and carries the value the margin gives: "if this size is intended, tighten the tolerance below m/K". Never on a sign-certain arm, and never on a decision that passes only at Zero (a residual), whose refused margin is a miss and not a size |
| *Loosen the tolerance* | only where a refusal would otherwise name no recourse at all: a kernel approximation limit (an offset fit that stalls, a quadrature budget spent, a built curve's residual). It is a last resort, and the refusal says it may indicate a kernel bug worth reporting |

The first three together are the sentence of a decision whose refused
side is a coincidence a construction could decide
(`COINCIDENCE_RECOURSE` is what coincidence decisions compose). An
`unproven-coincidence` finding refuses nothing, and its recourse is one
construction or an assertion at its site ([assertions]). A change to a
document's ε reports what it flips at the change itself.

### The decision is a type

The decision is a closed type at its site (as `CertCheck` is), so its
recourse is an exhaustive match, never a lookup by predicate name. A
decided predicate is named by a variant of a closed enum its deciding
module declares (`geom_core::decisions!`, one enum per reading family,
and in topo per home), never by a string. A decide door takes any such
variant and returns the escalation typed by it, a token only the decide
funnel mints, so a site cannot re-key an escalation after its decide
call. Only where an escalation leaves its family does `Indeterminate`
hold it as one erased token that compares by enum and variant. A higher
crate that asks its own question maps the lower crate's typed key
totally onto its own decision. The K stream and the verdict channel
carry that token, not a string; a decision's one text key,
`<crate>::<Enum>::<Variant>`, is derived from its type and written only
where a decision leaves the process (a probe CSV, a serialized summary,
a script). The key routes nothing; what a refusal says is its door
decision's.

Error variants may stay distinct as data; their user stories converge
per decision. `Indeterminate` carries data, not a recourse: its Display
renders the payload, and the site that knows the decision appends the
one ending.

### At the import door

At adoption, certification runs at ε and a refusal ends at the import
door, as the table of refused sides below gives. ε_in is the file's own
coincidence distance ([import]): it governs interpretation — what the
file's data is evidence of, where healing may move geometry by up to
O(ε_in) — and its refusals are the import door's, named in ε_in with the
value the margin gives; a size below ε_in is not one the file intends,
so no refusal offers to keep it. A certification refusal whose miss lies
within ε_in but beyond ε names re-exporting the file more precisely and
offers no tolerance: adoption builds every cache at ε from what the file
is read to describe at ε_in ([import]), so ε_in is never a setting to
certify at instead.

Within ε_in the import door ends every band-decided reading in its one
sentence and the lever, whatever the side.

### How a definite reading ends

The definite readings of `[tolerance.recourse]` (iv) end at each door by
the decision's refused side (`geom_brep::recourse::RefusedSide`), read
by every reading that shows no size — an exact zero, a zero the symbolic
tier proved, a reading in band wholly on the refused side, and one past
the band there (`Shows::NoSize` and `Shows::Refused`), on whichever arm
carries it; a reading that may still show a size (an offer, a floor, an
unresolved enclosure, a straddle) ends in the lever whatever the side.

| Refused side | At a build | At the import door, past ε_in | Over a body at rest |
|---|---|---|---|
| `Lever` | the lever and the note | the lever and the note | the lever and the note |
| `StoredContradiction` | the lever and the note | `DAMAGED_FILE_ENDING` | `KERNEL_OR_FILE_DEFECT_ENDING` |
| `Unminted` | the lever and the note | `DAMAGED_FILE_ENDING` | `KERNEL_OR_FILE_DEFECT_ENDING` |

One chooser names the culprit of every defect ending read through
`geom_brep::recourse`, sized or not
(`geom_brep::recourse::ReadAt::culprit`), by the door alone. At a
build it names the kernel and at rest the kernel or the file. At the
import door past ε_in it names the file: a bad file reaches every
defect ending there, whether the reading compares a value the file
stored or one adoption derives from it (an edge's carrier parameters,
a carrier the import mints, the witness at the carrier's mid-parameter,
a chart image, a fit, the description the build chose). A
sound file such an ending reaches is a kernel bug to fix, not a reason
for the words to hedge. An unreadable margin's note follows the same
chooser (`geom_brep::recourse::unreadable_margin_note`):
`UNREADABLE_MARGIN_NOTE` at a build, `UNREADABLE_STORED_MARGIN_NOTE` at
rest, `UNREADABLE_FILE_MARGIN_NOTE` at the import door. Defect endings
spelled as a constant at their own site (`KERNEL_DEFECT_ENDING`,
`KERNEL_OR_FILE_DEFECT_ENDING`) do not read the chooser: elsewhere in
`geom_brep` (`offset`, `offset_fit`, `patch_bound`, `props`) and in
`topo`, `sweep`, `profile`, `editor-core`, `pncad` and `viewer`, each
names the culprit its own door gives; a refusal of theirs the import
door renders takes the door instead (`topo::JoinRefusal::render`,
`topo::TransformError::render`, `topo::PcurveMintError::render`).

**The span checks.** No public door returns a refusal on an unminted
side read at a build: every public certification door
(`geom_brep::EdgeCurve::certify`, `EdgeCurve::recertify` and their
`_via` forms) reports a span check's reading certainly on its refused
side as its input's (`geom_brep::CertifyError::StatedInterval`, at a
build in the check's own lever): a caller's interval, or a stored arc
re-certified at a band finer than the one it was minted at, since the
winding decision passes a headroom its band reads as zero. Where that
input is an edge the kernel holds, re-minted or re-certified at the
run's one band (a rigid motion, a graft, a re-description in place, a
split child, a re-based run), the call names that origin (`topo`'s
`policy_lane::Origin::Kernels`, which every certification in `topo`
names one of) and panics: a kernel bug. Only a refusal built by hand
reaches `CertCheck::ParamSpan`'s or `CertCheck::ParamWinding`'s own
ending at a build; rendering it is input, so it ends there as the door's
own refusal does, in the lever, and the kernel-bug panic is
`Origin::Kernels`'s alone. So the `Unminted` build cell keeps clause
(iv)'s panic where the kernel constructs, the only place such a reading
arises; the cell names what a hand-built value renders.

**The table departs from clause (iv)** in one cell, typed until the door
that would keep input from it exists, and scheduled by its row: the
at-rest column, which the validator also reads at the import gate
(`[import]` step 4) and so a damaged file reaches until adoption checks
everything the validator does
(`work/encl/at-rest-stored-contradictions-and-unminted-sides-panic-once-import-validates-everything.md`).
The same row holds the one departure from (iv)'s names-the-file
sentence: the verdicts that gate returns (`step_import`'s `TierInvalid`)
are read at rest, so at the import door they still name the kernel or
the file.

## A number told to a person

**A number a sentence quotes is a told quantity, and the told quantity
says it.** A refusal, a recourse or a readout never formats a scalar
itself. The payload field that carries the number is one opaque type
in `geom-core`, built where the payload is built, while the scalar is
in hand. It holds the *reading* (a value, an enclosure, or unreadable),
the *dimension* (length, angle, dimensionless) and the *role*, and it
renders the number and its unit word. It offers no arithmetic, no
ordering and no way to read a computed number back, so nothing decides
on a payload (DESIGN [verdicts]). A refusal type declares no bare `f64` or `T`
field.

The role is where the number came from, and it fixes how the number is
spelled:

| Role | What the person reads |
|---|---|
| **Given**: the caller's or the file's own number | exactly what was received: the shortest digits that read back |
| **Computed** length | the shortest spelling within the finer of ε/10 and four significant figures, and never finer than the spacing of adjacent floats at that value |
| **Computed** angle or ratio | four significant figures; ε is a length and caps neither (DESIGN [tolerance.epsilon]) |
| **Compared**: two numbers whose order the sentence states, or a reading beside its own threshold | each to the first precision at which they read in the stated order |
| **Offered**: a bound the person is asked to type back | the shortest spelling on the computed grid that lies on the side that works when typed |

An enclosure reads `[lo, hi]` with each end rounded outward, a scalar
that is not an `f64` reads as its value or its enclosure, and a zero of
either sign reads `0`. Text that must be exact (an editable field, a
serialized form a content key hashes, a dump) is not told text and is
spelled exactly. An editable field over a written value shows that
value's exact spelling in the unit it was written in, positionally and
never in exponent form, because it is edited one character at a time;
a driven value is a readout and is told text.

Two told quantities are equal when their role, dimension and reading
are equal, and a dump shows the reading exactly. A test that means "the
person reads this" compares the telling in a named notation.

**A refusal is said in the notation of whoever reads it.** A sentence
is written through a teller that carries the notation, and a told
quantity has no `Display` of its own, so a number cannot be said
without its notation; a refusal's `Display` is its telling in metres
and radians. A failure is told in one notation, chosen per dimension
by the first of these that names a unit: the written unit of the slot
its lever edits, the unit the failing node's own written values share,
and the working notation the GUI passes. So a person who wrote a 60 mm
radius reads its failure in millimetres, whatever the working notation,
and a sentence that compares two numbers says both in one unit; an
offered bound reads in the unit of the field it is typed into. Editor-core
chooses the notation, because it holds the written units; the told
quantities reach it unformatted.

**A unit says every quantity.** The number written in a unit is a
decimal, and it reads back as the exact decimal times the unit's exact
factor (1/1000 for mm, 254/10000 for in, π/180 for deg, with true π),
rounded once. That is the reading of every door that takes a number in
a unit: the text door, and the Rust and Python doors, which read a
float by its shortest decimal. So the unit a number is told in depends
only on the reader's notation (for a failure, the one chosen above) and
the number's dimension, never on its value. The tolerance is the one quantity told in metres whatever the
notation: it is set in metres, and a recourse that names it says it in
metres.

## The spline layer's pairing rule (SPLINE-DESIGN S1)

**S1 — a proof about a structure travels with that structure.** A span
index is only meaningful for the knot vector it was located in; a control
window is only meaningful for the curve or surface whose net it selects
from. Each is therefore a **borrow, not a plain value**:

```rust
pub struct Span<'a> { kv: &'a KnotVector, index: usize, first_control: usize, degree: usize }
```

and, one level up in `geom`, `CurveWindow{2,3}<'a, T>` holds
`&'a NurbsCurve{2,3}<T>` beside its `Span<'a>`, and `SurfaceWindow<'a, T>`
holds `&'a NurbsSurface<T>` beside two of them. The consequences are the
clause:

- **A door restricted to a span takes exactly one structure, and reads
  everything from it.** In this crate that is the span:
  `basis_funs(span, t)`, `ders_basis_funs(span, t, n)` read their knots
  through `Span::knots`, and the hull doors read through a
  `CoeffWindow` (below). In `geom` it is the window: evaluation lives on
  `CurveWindow::{eval_in_span, ders_in_span, ders1_in_span,
  deriv_in_span, deriv2_in_span}` and `SurfaceWindow::{eval_in_span,
  ders_in_span, ders3_in_span}`, each reading its basis from its own
  span and its control net from the curve or surface that span was drawn
  from. A door taking `(structure, proof)` has two arguments nothing
  relates; a door taking only the proof has nothing to relate.
- **The mints are `&self`, and they are the only ones.**
  `KnotVector::{span, span_at, span_of, span_range}` for a `Span`;
  `KnotVector::with_coeffs` for a `SplineCoeffs` and
  `KnotVector::with_rational_coeffs` for a `RationalCoeffs`, each
  pair's `{span, span_at}` for its window;
  `NurbsCurve::{span, span_at}` and `NurbsSurface::{window, window_at}`
  for a window. So a window names the curve or surface that minted it,
  and that is the one it answers for.
- **No pairing guard, and no poison route for one.** The state a guard
  would test is not representable, so no door checks that a span,
  window or coefficient array belongs to the structure beside it, none
  has a refusal for a mismatch, and D9's "the kernel never panics on
  any input" holds for the pairing by construction rather than by
  check. There is no `admits` predicate on
  `KnotVector` or on `NurbsSurface`.
- **Equality on all three types is address equality on the borrow**,
  plus the indices. A proof is about *that* structure; two bit-equal
  knot vectors at different addresses are two structures. (None of
  `KnotVector`, `NurbsCurve` or `NurbsSurface` is `Eq` — a carrier's
  data is held in a scalar that has no equality — so a by-value
  equality is not available in any case.) `Debug` prints the borrow as an **address** and never follows
  it: the alternative dumps a whole control net at every `{:?}`.
- **A borrow cannot be held across a rebinding of what it borrows.**
  That costs nothing here: every knot-algebra door in this crate and in
  `geom` is `&self -> Self`, so a refinement is a new value and a proof
  about the original goes on naming the original. Compile-fail doctests
  pin it — on `Span` (an escaped borrow, a rebinding, and a second knot
  vector that has no parameter to arrive through) and on
  `geom::curves::nurbs` (a span of one curve against another curve, and
  a window outliving its curve), each with a legal twin.

**Coefficients against knots take the same shape, one level down.** A
coefficient array — whatever a fitting or composition pass produced,
`f64` or `Interval` brackets — is a proof about the knot
vector it was fitted against, so `hull`'s doors read it through a pair
that borrows both, and the pair is one of **two types** according to
the claim it licenses:

```rust
pub struct SplineCoeffs<'a, E: CertifiedEnclosure>   { knots: &'a KnotVector, coeffs: &'a [E] }
pub struct RationalCoeffs<'a, E: CertifiedEnclosure> { knots: &'a KnotVector, coeffs: &'a [E], weights: &'a [f64] }
```

minted only by `KnotVector::with_coeffs` and
`KnotVector::with_rational_coeffs`, where the count relation
`coeffs.len() == control_count()` (and the weights' count) is checked
**once** and a wrong length is `None` — the one relation a length can
state, and the bound that keeps every window inside the array. A span of
that vector is taken FROM the pair: each type's `{span, span_at}` mint
its window (`CoeffWindow<'a, E>`, `RationalWindow<'a, E>`) holding the
pair beside a `Span<'a>` of its own vector, and every door reads
everything from the borrow. `SplineCoeffs` carries the **nonrational**
doors and no other — per span `CoeffWindow::{hull, derivative_hull,
sup_norm_bound, blossom, restrict}`, over the domain `SplineCoeffs::{domain_hull,
derivative_coeffs, derivative_domain_hull, sup_norm_bound}`;
`RationalCoeffs` carries the **rational** doors and no other — per span
`RationalWindow::hull_rational`, over the domain
`RationalCoeffs::{domain_hull_rational, sup_norm_bound_rational}`. So a
rational claim on a pair minted without weights, and a nonrational bound
on a pair minted with them (one that would ignore the weights it was
handed), are unrepresentable rather than refused — D2 addendum row 0
in both directions — as is a span of another vector beside the pair;
each is a `compile_fail` doctest with a legal twin on the type it
concerns. No free function in `hull` takes a coefficient array; the one
door beside the mints that takes one, `KnotVector::difference_coeffs`
(the knot-differencing step or a one-element poison vector), mints
first; it is also the line step a tensor pair differences with, so a
line of the wrong count refuses whole. An array that is a consumer's
own construction is minted by construction instead —
`KnotVector::with_coeffs_from_fn` builds it at the vector's count — and
a derivative that is differenced again travels as a `SplineCoeffsBuf`,
the owned pair `SplineCoeffs::derivative` answers with the derived
vector. `TensorNet` stays the unpaired tensor storage; a net held
beside the clamped vectors it is a proof about is a `TensorCoeffs`
(one channel, its partial nets as doors) or a `TensorChannels` (the
channels of one surface over one pair of vectors, refined only by
chains it builds from those vectors). The `compile_fail` rows on
`TensorCoeffs` pin two retired spellings — a grid beside two vectors
at `PatchSpans::decompose`, a struct literal of another extent — and
not the shape: a new door taking a net beside two vectors would
compile, and only a sweep finds it. Weight positivity stays a per-window check at the rational
door: it is a *value* precondition of the claim on exactly the weights a
window reads, where the count is a *pairing* fact and the mint's
business. The count relation at `NurbsCurve::new` and
`NurbsSurface::new` is the same relation one level up, checked once at
construction; a curve's `certified_coords()` channels mint against its own
`knots()` by that fact.

The family is closed, with one deliberate exception: `InteriorKnot` — a
value proved interior to one vector's domain, carried without that
vector — stays crate-private for it, the type being a guard only in
combination with the privacy of its two consumers, argued at its doc.

## Related pages

`docs/DESIGN.md` (D2's addendum on refusal design, D4 poison, D9
determinism, Q1 on the comparison-free `Real`); `crates/geom-brep/README.md`
(CURVED-DESIGN C2.2, the sup-norm certificate this layer's hulls feed);
`crates/topo/README.md` (C2's per-knot-span identity clause).

## Open

- What a dihedral along a curved edge holds each face against (the other
  face's tangent plane at a station, or its carrier), and the site and
  region of the joint turn at a pole. The joint turn is levered from the
  span's middle, which proves only claims about every point.
- What a section's class holds its reach against, where a tilt's
  definite arm decides the class (a plane and a cylinder's rulings or
  conic, two cylinders' parallel or crossing axes, a plane through a
  cone's apex), and which points of it are known.
