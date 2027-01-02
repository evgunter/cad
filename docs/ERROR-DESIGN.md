# Error analysis: tolerances, sensitivities and checks over a parameter box

Ratified on PR 110, and amended since: E12 and E3's lever on PR 1712,
clearance as a requirement on PR 6261, and later the reading rule of E12
and the attempts of E6.

The question this answers is what happens to a part when its dimensions
vary within their tolerances: what each measurement can be, which
dimension it is most sensitive to, and how much of the tolerance fails
to build at all.

| Term | Meaning |
|---|---|
| **parameter box** | a product of intervals, one per continuous parameter that has a distribution. Every other parameter, and every count, is fixed at its nominal value |
| **analyzed box** | the box one analysis chooses to look at (E2) |
| **leaf** | a sub-box that the driver answers for as one |
| **chamber** | a connected region of parameter space in which no decision flips |
| **witness** | the build at the nominal values, whose decisions every leaf is compared with |
| **certified** | true of every member of the box, by interval enclosure |
| **advisory** | a first-order `f64` estimate. Always labelled, and gates nothing |

| Clause | Code (`crates/editor-core/src/`) |
|---|---|
| E1, E2 | `distribution.rs`, `analysis.rs`, `doc.rs` |
| E3 | `measure.rs`, `eval/measure.rs` |
| E4, E5 | `stackup.rs`, `report.rs` |
| E6, E8 | `drive.rs` |
| E7 | `clearance.rs`; `crates/topo/src/{clearance,injective}.rs` |
| E11's Monte Carlo | `mc.rs` |
| E12 | `crates/geom-core/src/sym/` |

## E1 — Geometry never sees a probability

**A distribution is a note on a document parameter.** The analysis takes
three things from it: the analyzed box, the seeds of a derivative build,
and a measure that prices leaves in a report. No scalar carries a
distribution, and no expression has one as its value.

**Probability lives on the inputs, because only there is dependence
still known.** Interval arithmetic that forgets that two quantities move
together is loose but sound: `x − x` gets a width and still contains 0.
Arithmetic on distributions that forgets it is wrong, with no safe side
to err on. So the box is cut into leaves, each leaf is enclosed by
interval arithmetic, and the measure is applied to the leaves of the
*input* space. That integrates any input measure soundly, and the
correlation of derived quantities never has to be represented.

So a measurement cannot be declared to be normally distributed. Its
distribution would be an output.

## E2 — The box is the analysis's choice, and the mass outside it is reported

A distribution is `Band { lo, hi }`, `Uniform { lo, hi }`, `Normal {
sigma }` or `TruncatedNormal { sigma, lo, hi }`. Offsets are relative to
the nominal, in its dimension, and a bounded form contains the nominal.

- **No cutoff is part of the model.** A normal has unbounded support,
  and each run chooses a bounded box, by default the symmetric quantile
  box of a recorded mass. The choice moves mass between columns and
  never changes a truth.
- **The mass outside is a term of every result**: `P(defect)` is the
  computed bounds plus the tail.
- **There is one budget of unresolved mass**, refused and tail together,
  because with no flips analyzed (E6) both mean the same thing: the
  analysis does not cover this. Where every leaf at the box's boundary
  crosses a flip, the witness's chamber lies inside the box. All the
  tail is then off the branch, and the driver says so: a larger box
  would only move it from the tail to the refused mass.
- **A band has no measure.** "I know the limits and not the shape" is
  information, and uniform is a stronger claim. So a report that needs a
  measure over a band refuses, and never assumes uniform.
- **One distribution per parameter, under the product measure.** A joint
  form could be added later.

## E3 — A measurement is one operation

**`Measure { primitive }` reads the bodies its references name and
defines one quantity**, whose kind is the primitive's: `offset`,
`distance` and `diameter` a length, `angle` an angle, `solids` a count. *Not built:* a
measurement of a mass property
(`work/atrest/a-mass-property-cannot-be-measured-in-a-document.md`). It
is an ordinary step, so it is persisted, named, cached and evaluated at
every scalar as any step is, and a reference that stops resolving is
diagnosed. A side channel for queries would need all of that again.
Arithmetic on measurements is a definition over their outputs (VR4). The
output is observed: only an assertion reads it, directly or through a
definition (DESIGN D10).

**A `min distance` between two parts, their clearance, is a requirement and
not a measurement.** An assertion bounds it from below, from above, or both,
and no node holds the value, so arithmetic over one cannot be written.

- **Each side selects a set of points**: a body its material; a face,
  an edge or a vertex itself. The clearance is the distance between the
  sets. So material the two share is at distance 0, and a core inside a
  cavity is not in the material around it.
- **The verdict comes from E7's sweep at the bound, and the minimum is
  never computed.** A lower bound holds when every pair is certified
  clear of it, and is violated by one pair that is decided closer, or by
  a point of one side decided to be in the other's material. An upper
  bound holds by one pair that is within it at every member of the leaf,
  and is violated when every pair is certified clear. Otherwise the
  assertion refuses, typed.
- **Two bounds are one sweep**, each cell pair classified against both.
  `= c` is the band whose ends are both `c`.
- **A violated clearance carries no depth.** Whether two bodies overlap
  is the census's question, and the signed quantity is an `offset`.
- **It is pairwise.** *Not built:* a selection that means "everything
  but this" (`work/select/no-selection-means-everything-but-this.md`).

**How far one part is from another is a set of numbers, and a measure
says which of them it means.** An operand is a set of points. Write `⟨a⟩`
for `a` carried on past its edges: its whole plane, axis, cylinder or
sphere.

| Family | The numbers |
|---|---|
| `offset(b, from a)` | `s(q, ⟨a⟩)` for `q ∈ b`: how far `q` stands from the nearest point of `⟨a⟩`, positive outside `a`'s material, negative inside it, and unsigned where `a` has no side |
| `distance(a, b)` | `d(p, q)` for `p ∈ a` and `q ∈ b`, the two parts as they end |

**`min` and `max` name the least and the greatest.** The bare word is for
where the two are one number, to within ε, and refuses elsewhere, giving
both. Two flat faces can have a bare `offset`. A bare `distance` is between
two points, since no two larger parts have one.

- **An offset is a height, and does not ask that `b` lies over `a`.** A
  boss's top has a height over the face around it, though that face ends
  where the boss stands, and two faces can be flush side by side. Who means
  nearness writes a distance.
- **It goes one way.** The boss at the end of a beam has an offset from
  the beam, and the beam may have none from the boss.
- **What follows `from` has a side or is an axis**: a face, a plane or an
  axis. An edge bounds two faces and does not say which of them is meant,
  and a point carried on is still that point, so an offset is measured from
  neither. How far something is from an edge or a vertex is a `distance`,
  and a straight edge's endless line is its axis.
- **A round part has a least and a greatest offset**, not one. A rod
  resting on a plate has `min offset = 0`. A round wall is one operand,
  however many faces it was built in.
- **An axis is the endless line, and the stretch of it beside a part is a
  projection**: `project(x, onto axis)` is the points of the line nearest
  to the points of `x`, whether a face or a part. So two struts whose
  axes meet beyond both have `min distance(axis of a, axis of b) = 0`, and
  two bores have `offset(project(bore b, onto axis of b), from axis of a)`.
  No solid is cut, since a bore's axis runs through no material.
- **An offset and a projection are two readings of one map**, which takes
  each point to the nearest point of `⟨a⟩`: a projection is where the
  points land, and an offset is how far each one went, with its sign. An
  offset is not the distance between `b` and its projection, which pairs
  every point of the one with every point of the other.
- **What an offset measures has to end**, so an axis is projected onto
  before it is measured, and only what follows `from` is endless. Over an
  endless line the least lean moves the number without bound.
- **Offsets are values, since a carrier is a formula, and so is a distance
  whose closest points have one.** Today those are the distances between
  points, axes and straight edges, and from a point to a circular edge. Any
  other, as between two parts, is a requirement, as above. `max distance`
  between parts is *not built*.
- **The number of a bare offset is the mean**, so that neither it nor the
  verdict depends on how a face was made or where it was drawn.
- **Where a part meets a face, an offset of 0 from that face says that what
  is measured touches it and does not enter.** A `min distance` of 0 does
  not, since it holds over an overlap too. Two edges, an edge and a vertex,
  or two vertices have no side to enter by. Their `min distance` of 0 says
  that they meet, and no more.
- **A measure speaks for the points that it names, and not for the material
  beside them.** A box can rest its corner on a plate and hang down through
  it. Whether two materials overlap is the census's question.

*Today's means* for a bare offset: the spread, the greatest less the least,
is decided zero, with no floor and no fixed length. Then any number among
the offsets is true of all of them, wherever it is read. That refuses some
faces of which a number is true, by at most a factor of 2 in the tilt, and
a bound on the spread errs towards refusing. The mean is read at `b`'s area
centroid, and on an axis at the middle of the stretch, by length. A `min` or a
`max` refuses where `b`'s extreme point has no formula.

*Not yet:* the code has `gap`, `distance` and `clearance`, and each of the
first two answers now for every point and now for the closest. It levers
the tilt at both faces' reach from where their carriers are stored, and
reads the number there (`work/lever/a-measure-is-read-where-its-faces-carriers-are-stored.md`).

## E4 — A sensitivity says where it holds

**A sensitivity is read off a build at a dual number** that carries a
derivative slot per toleranced parameter (DUAL-DESIGN DL3), or off as
many builds as the slots need. *Not yet:* the code makes one build for
each parameter
(`work/dualfinish/a-sensitivity-request-is-one-gated-build-and-the-record-goes.md`).
Every decision reads the value channel alone. So the derivative is of
the body that the build gated, at fixed topology.

**So it is valid only inside the nominal's chamber, and is never
reported bare.** It carries a certificate, a leaf certified over the box
asked about, or it is marked `local_only`. Extrapolating across a change
of topology is the usual lie of a stackup.

**A bare offset's sensitivity is the rate of its mean** (E3). A parameter
that leans the parts moves their points at different rates, and the
measure ends where the lean passes ε over them. So a rate of 0 is true
while the measure exists, and says nothing of a larger lean. A `min` or a
`max` outlives the lean. Where several points are the extreme it has a
rate on each side (DESIGN `[scalars]`), and both are reported.

A derivative over a leaf may prune (E7) and bound contributions (E5),
and never refuses (E9). *Not built:* any derivative over a box
(`work/boxwidth/a-derivatives-sign-over-a-box-would-be-read-at-dual-interval-which-forgets-shared-parameters.md`).
Today's are taken at the nominal.

## E5 — The stackup report: the certified worst case gates

| Field | What it is |
|---|---|
| `nominal` | the value in the request's build |
| `worst_case` | the enclosure of the measurement over the certified leaves. **The only number that gates** |
| `per_param` | each parameter's sensitivity and contribution. Advisory |
| `rss` | the root sum of squares, linearized. Advisory, and unavailable unless *every* contributor has a measure, since a partial one is still a lie |
| `coverage` | certified, refused and tail mass, which sum to 1 |

The worst case is never the linear sum `Σ|∂m/∂p|·Δp`, which is silently
wrong under curvature. RSS is shown, labelled and second, because a user
who misses it will compute it elsewhere without the label.

*A worked example* (`demos/tour/src/tolerance.rs`). The web between two
holes is 0.600 mm at the nominal, and has to be at least 0.500 mm. Over
the certified leaves it is between 0.440 and 0.760 mm. The requirement
holds on 94% of the tolerance's mass and is violated on 1%, where the
spacing is short and both holes are large. The rest is refused at the
budget.

## E6 — The subdivision driver

`drive(doc, box)` cuts the box into leaves, each certified or refused
with a reason, and accounts for the mass of each reason.

**A leaf is certified when it takes the witness's decisions.** The
recipe is replayed at `Sym<Interval>` with the parameters as symbols
over the leaf (E12). If every question is answered definitely, and as
the witness answered it, then only dimensions move over the leaf, and
every enclosure is true of every member. **An assertion's answer is not
compared**, because it checks and never places (E10): a leaf on which
the assertion definitely fails still certifies, and reports the failure.
A zero-width replay of the witness records what the witness recorded,
which is a rule of the kernel, held by a test.

- **A leaf that decides the other way is refused mass, never analyzed**
  (`FlipCrossing`, naming the decision). A change of topology under
  tolerance is usually the defect being looked for. *Not built:*
  enumerating the far side's branches
  (`work/doctail/the-far-side-of-a-flip-is-refused-and-not-enumerated.md`).
- **A leaf whose record of decisions differs from the witness's, though
  none came out the other way**, is a kernel defect. It refuses as
  `Parted` while a cause of one is known and open.
- **A question left undecided bisects the leaf**, at the variable of
  greatest relative width among those the first undecided node reads. If
  it reads none, no split can help, and the leaf refuses naming the
  node.
- **A leaf is refused as a sliver, and not split, only where no smaller
  leaf could decide its question.** A smaller leaf draws a solved place
  anew, anywhere within its reach (`geom_core::solved::Reach`), so under a
  reach that is only where every reading within it, either way, lies in one
  side of the band. Under a bound that a smaller box may move either way it is
  nowhere
  (`geom_core::Allowance`: the bound's type says which).
- **A spent budget refuses**, naming the node it stopped on.

**A reader that tries several sufficient readings owns its attempts.**
An attempt, abandoned or answering, leaves no step and no escalation on
the node, and the reader records its answer once. An answering attempt
that holds an escalation is a kernel defect. *Not yet:* the code records
it beside the answer
(`work/attempts/the-reader-door-keeps-an-answering-attempts-escalation-where-one-is-a-kernel-defect.md`).
That is sound because an attempt answers only from readings definite
over the leaf, and because the answer is all that the reader hands back.

**A leaf's verdict is a function of its box alone**, so leaves run in
parallel, and a node whose inputs a leaf does not change is served from
an earlier replay, whole. A picture may merge neighbouring leaves, but a
claim is made of each leaf alone, and none is made that they connect.

**The measure enters once, in the report.** An `f64` normal CDF is good
enough there, since reporting decides no topology.

**What the driver samples belongs in the K statistics**, since a margin
driven towards zero is the population that K's value rests on (DESIGN
`[verdicts]`). A margin in band there re-opens the question of K
(`docs/K-REPORT.md`). Today a probe build samples the midpoints of the
certified leaves.

## E7 — Clearance and self-intersection

Over a certified leaf the topology is fixed, and two questions are
asked: is the body's boundary free of self-intersection, and is
`clearance(a, b) ≥ c`? The answer is one of three:

- **`Holds`**: certified over the whole leaf and all pairs of cells.
- **`Violated`**: at one parameter point and one pair of points, decided
  at `f64`.
- **`Refused`**: a sliver or a spent budget. For a clearance the sliver
  is on the violating side alone (DESIGN `[verdicts.bound]`).

Leaves are subdivided in parameters, and inside each the faces are
subdivided in their own domains, candidate pairs coming from interval
boxes. A pair certified at `≥ c` is done, an undecided one is split.
Nothing inside a leaf is probabilistic.

**Derivatives only prune.** Where the distance is monotone in a
parameter over the leaf, the check may be restricted to a face of the
leaf. No answer depends on it, and it is not built (E4).

**A carrier with no interval evaluation refuses**, and is never sampled.

**Self-intersection scope.** *Holds* certifies that the boundary is
injective, and so embedded. Let `M` be the boundary as an abstract
surface: the faces' domains glued along shared edges and vertices. The
carriers map it into space, and that map is injective if and only if

1. it is injective on the union of every two cells that *touch*, that
   is, share a point of `M`; and
2. every two cells that do not touch have images at positive distance.

(2) is the distance test. Between two faces that share an edge or a
vertex, distance can clear a pair but not refuse one, and what it does
not clear is read by a certificate of (1).

(1) is a local certificate: a strongly monotone projection within a
face; departure to opposite sides across a shared edge or vertex; and
second order where two cells leave along a common tangent. A face on an
analytic carrier is injective by its kind, a torus once `R > r` is
decided.

A pair is a violation, with its witness, in two ways:

- a **coincidence**: two points decided within ε, on faces that share no
  edge or vertex;
- a **side change**: a path in one cell from one decided side of the
  other face's carrier to the other, inside its own face throughout, and
  inside the other wherever it can meet that carrier.

Anything else is split, and refuses at the budgets. Under this question,
two faces that share nothing are first read as one bracket of their
least distance. It parts them, or refuses, or leaves them to be split.

**A clearance between two scopes is metric only.** Scopes that meet are
at distance 0, with the witness on the shared cell.

## E8 — The analysis never writes the document

Every leaf replay consumes a sketch's recorded drawing as it stands
(DESIGN `[sketches.drawing]`), so a leaf's result is a pure function of
the document and the box. Nothing is redrawn, however clean the
certificate.

A sketch's certificate, run over the leaf's box, proves that the whole
leaf follows from the drawing to one solution. Where it does not fire the leaf
is bisected, and what remains is refused in the solver's own words. *Not
built:* neither of these refusals is made yet.

- **`Infeasible`**: no solution over part of the box. Its mass is a
  finding about the product: "2.1% of the tolerance has no solution".
- **`Bifurcation`**: the box reaches across a wall between branches.
  This is E6's no-flips rule at its sharpest: the model is undefined
  past the wall until its author says otherwise, so the mass is priced
  and no branch is guessed.

## E9 — A poor derivative never refuses

**Refusal is decided by values alone**, since a derivative decides no
topology. Where a derivative has no bound, as `sqrt` has none at 0, it
loses exactly its uses. It prunes nothing, and its advisory entries say
`UnavailableBecause`. The certified worst case is untouched.

## E10 — What persists

| Persisted | Derived, and never persisted |
|---|---|
| a parameter's distribution | the driver's verdict |
| the measurement | the stackup report |
| an assertion: `{ value, relation, bound }`, for `≥`, `≤` and `=`, or a requirement decided with no value: a clearance with its bounds (E3), a release, a least draft (DRAFT-DESIGN DR6) | the verdicts |

An assertion is a requirement recorded in the document, versioned with
it, as a test suite is. A value and its bound are scalar variables of
one dimension. How a length is held against its bound is DESIGN
`[verdicts.bound]`. A claim on a volume also states its tolerance, a
third variable of that dimension (DESIGN `[tolerance.measure]`). **It
checks and never places**, so a failing one is a report and stops no
build.

What is derived is cached under the content it was read from: the
recipe, the box, ε and K.

**In CI** an assertion of the corpus has to hold with unresolved mass
inside its recorded budget, and the refused and tail mass of a
thin-margin fixture is pinned.

## E11 — What it does not do

1. **Monte Carlo never gates.** It is an advisory lane, reported with
   its sample count and seed.
2. **No correlated distributions** (E2).
3. **No distribution on a count.** "Three to five holes" explores a
   design, and is not a tolerance.
4. **No reverse-mode derivatives.** That would be a gain in speed only.
5. **No GD&T.** A stackup is a fact about parameters. A language like
   Y14.5 could compile to measurements and assertions.
6. **No output densities.** A histogram of leaf mass over output
   enclosures is an advisory picture.
7. **An imported body has no parameters.** It takes part in clearance as
   a constant.
8. **No inverse problem.** "Resize until it clears" is a reader of these
   reports.

## E12 — Certification reads expressions, not only intervals

**The driver has to certify the study's own box, and interval arithmetic
alone cannot.** Most of what a build checks is an identity: this edge
ends on its carrier, these two walls are one surface. The margin is
exactly 0 at every parameter value. But both of its sides came from one
parameter through two intervals, and arithmetic can no longer see that
they are one number. So the enclosure is about as wide as the box, and
only a leaf narrower than about ε/8 would ever be decided.

So the leaf's scalar is `Sym<Interval>`: the interval, and beside it the
expression of the value over the document's parameters, as a node of a
shared graph.

**A margin whose expression is identically zero is `Zero`, at any box
width.** It has to be zero at every parameter value at which the build
takes the decisions that this replay took. Those are the only values at
which this body exists. A coincidence at the nominal, two edges that are
collinear there and nowhere else, is not an identity, and is refined
towards and priced as the flip it is. No enclosure can tell the two
apart.

### How a value is read

- **A value that moves over the box is read through its expression.** It
  moves when its expression contains a parameter whose bracket is wider
  than a point. Every read of it, a sign, a validity, a choice of arm or
  a reported range, goes through one door, which intersects the value's
  own interval with an enclosure of the expression. (The one exception is
  the last item below.) *Not yet:* an arm chosen by a value whose number is
  the meet of two readings, which is taken from the expression alone
  (`work/readreach/an-arm-chosen-by-a-met-value-is-taken-from-its-expression-alone.md`).
  A zero found this way is measured, not proven. An expression that
  contains a value found by iteration (below) gives no enclosure, so the
  value is read on its interval alone, and a read concludes only what that
  value's admission states.
- **A value that does not move is read on its interval.** It is one real
  number.
- **A value found by iteration has no expression**: a marched point, a
  projection's foot, a polished root. Over a box of real width it is one
  admitted number for the whole box, and a read of it concludes only
  what its admission states (`crates/geom-core/README.md`, DL5.2). *Not
  yet:* a certificate for such a quantity over a box
  (`work/tier/param-box-certification-of-implicit-quantities.md`). Until
  then its refusal is typed and priced.
- **A margin whose number is a bound, and whose expression is another
  real, is read on its number alone.** Past that, only a zero that the
  identity test proves settles it: as an enclosure, the expression says
  nothing of the number. A value computed from such a margin has its
  number and no more, for the expression's zero is no zero of it. Today
  that is the margin of `Decide::free_identity`.

### The identity test

The test asks whether the expression's **normal form** is zero: a
quotient, in lowest terms, of polynomials in the parameters with exact
rational coefficients. `sqrt` and `abs` are atoms whose squares are
known, and other functions are opaque atoms keyed by their argument's
form. A form past the term budget is frozen into an atom, which loses
cancellation and never soundness. Forms are computed only for a margin
that reaches a decision.

**It is asked only where the interval does not decide.** A definite
numeric sign is the answer. And where an enclosure at one fixed point of
the box excludes 0, the margin is no identity, and the test stops.

**The two channels are checked where an answer is returned.** A symbolic
zero is a theorem over the reals, so a debug build asserts that the
certified enclosure contains 0. (Not of a margin whose number bounds
another real than its expression, above.) Whether the algebra would have claimed a
zero that the numbers decided against is a question about the kernel,
and a test instrument asks it.

**A symbolic zero is counted as its own outcome** in the K statistics,
so that the population stays whole.

### The structural question

A construction may ask whether a value is zero as a function of the
document's variables, **to choose between two spellings of one real
value and for nothing else**. A branch that changes what is built is a
decision. So the answer is no decision: nothing is recorded or counted,
and it depends on the expression alone, under rules and a budget that
are the kernel's constants. A numeric scalar has no expression, so the
question cannot be put to it, by type, and the general spelling is
taken.

### Registering an identity

Some identities hold by the geometry of a construction, and the algebra
does not find them. **A site that guarantees one may register it**
(`register_equal`): these two nodes denote one function of the
parameters. It holds for the step that made it and for the steps it
feeds.

- **A registration is an axiom.** It rests on the registrant's proof,
  which its doc comment gives, and nothing here can check it. Its
  witness catches only a lie that is visible at a point, or by two
  enclosures that are disjoint. So the call sites are an allowlist
  (`scripts/gates/register-equal-allowlist.sh`).
- **It cannot overrule the numbers**, which are read first.
- **A fact that holds only past a decision is not registered.** The
  construction writes that decision into its expressions as a sign, and
  the fact is then an identity of them.
- **A refused witness is `Contradicted` only where it is exact**: two
  disjoint certified enclosures. At `f64` two sides apart by more than
  the slack may still be a theorem that rounding lost, so that is
  `Disputed`, and is counted and never asserted on.

**An arc registers that its ends are on it**
(`crates/geom-core/src/arc.rs`, `crates/sweep/src/swept.rs`). The two
spellings of its trigonometry need no registration, because they meet by
algebra once the sine and cosine of a multiple of `atan(X)` are written
as rational functions of `X` and `sqrt(1 + X²)`, which the range of
`atan` fixes and no value reads.

### What bounds a certified box now

- **a flip**, which is the answer;
- **a real margin whose enclosure widens** because its terms share a
  parameter (`work/tier/real-margin-dependency-widening.md`);
- **an identity the algebra does not yet reach**: a form past the term
  budget, or with a coefficient outside the exact ring
  (`work/tier/plate-ceiling-is-now-the-scaffold-pushforward.md`).

## Open

- **Whether a clearance's bound carries its own tolerance.** Today it is
  exact.
- **What a change of ε does to coverage.** The mass refused as slivers
  depends on ε, so the report of a change of tolerance should show how
  coverage moves. Today it does not.
- **Whether a violated assertion may stop a build**, as a mode a user
  picks. Today it never does (E10).
