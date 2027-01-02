# Geometric selectors (SELECT-DESIGN)

Ratified (Ev, PR 286). How a caller asks for "the straight edges" or
"every face above this one". The structural selector, which matches on
names alone, is `crates/editor-core/src/names/README.md`'s; the code
here is `names/geompred.rs` and `names/select.rs`, over the kernel's own
tests in `topo::query`.

A selection is answered once and kept. A selector runs against one
evaluation and returns names, and the caller stores them: there is no
live query in a recipe (DESIGN `[identity]`). Everything below follows
from that and from the rule that a numeric decision has a margin.

## §1 — Predicates are exact, decided or kept

- **Exact**: a curve's kind, a surface's kind, the pair of kinds across
  an edge. The stored tag is the semantic kind, since analytic geometry
  has one native representation, so reading it is total, needs no margin
  and is given none. Geometry a recipe spelled as a spline is a spline
  to a selector.
- **Decided**: how far an entity's points are offset from a plane,
  compared with a stated length (below). It is a `k_stats::decide` site
  like the kernel's own, in the K census under a key of the selection's
  own (`SelectionRead`, GS-Q1), and it reads within, above or below: never
  a float equality. So is which way a face leans against a pull direction
  (below).

**Position is measured from the body's own geometry (GS-Q6)**, a planar
face of the body selected from, never from the world's axes. The rule
then moves with the part, where "z ≈ 1" would not. The stated length is
a formula (§5), so it can be written against a named variable.

**An entity is where all its points are**, and only those: a face as its
edges end it, an edge between its ends, a vertex, a whole body. No one
point stands for it, such as the origin that a construction stored for its
plane (DESIGN `[intrinsic.contingent]`). So a rule of position reads the
set of its points' offsets, which is the set that a measure's `offset`
reads (`docs/ERROR-DESIGN.md`), each taken from the whole plane of the
reference face along its outward normal. The author names the end of the
set that is compared:

- `min offset` or `max offset` within, above or below a length. "All of it
  above" is the min above, and "it reaches past" is the max above.
- `offset`, for the length that every point is at. It has no above or
  below, which would leave the end unsaid.

Where a measure of that name has no one number to give, it refuses. A
selection is asked yes or no, and has an answer there: a wall that runs
from the floor to the top does not lie half way between them. It refuses
only where an end that decides the answer is in the band, or is bounded
too loosely to tell. *Not yet:* two bounds that meet on every
entity (`work/refs/an-offset-of-a-spline-or-a-torus-section-is-bounded-loosely.md`).
A face on a spline is bounded from one side by its edges alone, so where it
bulges past them towards the reference, every length across the bulge
refuses, and not only one near its extreme: a vase cut lengthwise, measured
from the cut, refuses 120 of 480 lengths over its width. An edge that is a
spline or a torus's plane section refuses near an extreme away from its
ends.

**A direction is read from the body too (GS-Q6).** A pull is the way one
of the body's own planar faces faces, its outward normal, and never a
world vector, so a rule about it turns with the part. The opposite pull
is asked for as the opposite lean.

**Which way a face leans** (`FaceLean`, DRAFT-DESIGN DR3) is read from
the normal that points out of the material, against the pull:

- **With** it where the two make less than a right angle: the cap that
  the pull is named by, a boss's wall that narrows the boss toward the
  pull, a pocket's wall that widens the pocket toward it, and the
  pocket's floor. These come free as the part is pulled.
- **Against** it where they make more: the cap at the other end, a boss's
  wall that widens the boss toward the pull, and a pocket's that narrows
  the pocket. Such a wall is not freed by the half that is drawn along the
  pull. Whether the part leaves its mould is a question of the whole body
  (DRAFT-DESIGN DR6).
- **Parallel**, a wall that runs along the pull. An undrafted wall is a
  definite answer and never a refusal.
- **Both**, a face that leans each way in different parts, as a rod lying
  across the pull does. No face is left out of all four or in two.

**The atom takes a set of these**, as the kind atoms take sets of kinds,
since what a mould asks is seldom one of them: the walls still to draft
are *parallel*, every face that leans back anywhere is *against* or
*both* (the undercuts, and the cap at the other end), and all that a half
releases is *with* or *parallel*.

**It is decided on how far the face runs sideways while it leans that
way**, since an angle matters only by what it moves (DESIGN
`[tolerance.epsilon]`). The run is a length on the face: along one of
its steepest lines against the pull, how far sideways the line moves
while it leans that way, for the line of the face that moves farthest. On
a plane that is the sine of the normal against the pull times the longest
steepest line in the face. A face square to the pull has a sine of one and
no line steeper than another, so it is read by how far any line goes
across it. A face's width is otherwise no part of it, so a wide wall is
not read as a tall one. Where a curved face's sine falls to zero
along such a line, at a silhouette, a face that overruns the silhouette by
a small angle runs back only by the square of it: a blend tangent to a
wall leans the one way, though its rim is parallel to the pull.

**The whole face answers, and only the face**: not the surface past its
edges, and not a sample of it. The run each way is bounded from below and
from above, two bounds of that one length, and is decided where they
agree. Where they do not, or the run is in the band, that way is
undecided, and the atom refuses (§2) only where it could change whether
the face is in the set asked for. *Not yet:* two bounds near the run on
every face
(`work/demould/some-faces-leans-are-bounded-loosely-and-refuse.md`), so
some of them refuse that lean one way beyond doubt.

**Which way an edge turns** is read from the angle of material at it:
*convex* below a half turn, as at the outside of a box; *concave* above
one, as at the foot of a boss; and *smooth* at a half turn, where the two
faces share a tangent plane and carry on past each other, as a fillet does
into the wall beside it. An edge of a finished body has one answer along
its whole length (DESIGN `[topology.conventions]`). The word is about the
angle and not about contact, so an edge where the material thins to
nothing is convex, though its faces are tangent there, and one where the
gap thins to nothing is concave. The atom takes a set of these: the sharp
edges are *convex* or *concave*.

**An atom that asks what the kernel has already decided of the body reads
that decision**, and only a comparison that the selection itself makes is
a decision of its own. So an edge's turn has no margin here. It is the
class that the body was accepted with (DESIGN `[topology.tiers]`), and an
edge that was accepted with none refuses (§2), naming it. Today that is one
of two. An edge beside a spline face may have a reading that does not carry
along its whole length, and it is ordinary: a loft that wraps one outline
onto another has such seams
(`work/embedsmooth/an-unread-edge-is-left-unmarked-not-refused-at-rest.md`).
And a joint a hair off tangent is accepted with its class undecided (DESIGN
`[edges]`), as where a line was drawn into an arc and typed to a few
decimals.

## §2 — Geometry filters what structure selected

The structural pattern matches on the name value alone, which is why it
is usable wherever a name is. A geometric predicate needs the entity, so
it is a second stage, `select_where`, not a field of the pattern: the
pattern narrows the names, and each survivor is resolved and tested
against the conjunction of the atoms. A union is two calls.

A decided atom may have no answer, and a kept one may find none kept.
Neither silence is honest, so `select_where` can refuse where `select`
cannot:

- **A margin in the band refuses, naming the candidate.** Including it
  or dropping it would each be a guess.
- **A face whose lean nothing bounds refuses, naming it**, where its lean
  could change the answer: never for the set of all four or of none. The
  atoms are asked in the order written and the first that fails settles a
  candidate, so a surface kind put ahead of the lean leaves such faces out
  of the answer, unread: they are the caller's to look at. *Not yet:* a
  lean over a spline or a spindle face
  (`work/demould/a-spline-or-spindle-faces-lean-is-not-bounded.md`).
- **An edge that the body keeps no turn for refuses, naming it**, under
  any set of turns, and counting the others asked about that are the same.
  An earlier atom that tells such edges from the rest leaves them out in
  the same way, but there may be none: a wrapped loft's unread seams share
  their role and their kinds with seams that are read. A query that asks
  for no turn at all refuses too.
- **A tied name is asked of each of its places (GS-Q4)**, and each that
  matches is a pick of its own: the name, and the witness that says which
  place (names README, N2). *Not yet:* all match and the name is in, still
  tied; none match and it is out; a mixture refuses
  (`work/borders/a-corner-whose-twin-was-cut-away-has-no-short-way-to-be-selected.md`).

No atom orders its candidates, so none ever picks one of several. A
"nearest to X" door would, and would owe an order by intrinsic
quantities, a tie and never a pick where the margin is in band, and a
documented residual (DESIGN `[determinism.equivariance]`).

## §3 — Nothing is detected or declared

A boolean glues every coincidence its margins decide zero and refuses
the undecided band (DESIGN `[coincidence.booleans]`). So no selector
offers a contact to declare, and no refusal does.

## §4 — A selection is one type

A GUI's selection is the value a recipe stores, a list of picks: each a
`StableName` and, where the name fits several places, the witness that says
which (names README, N2). It spans entity kinds. From the click onward the GUI is a library
caller: there is no second selection object, no conversion and no second
rule for a name that no longer resolves. What is the GUI's own (picking,
filters on offer, that undo leaves the selection alone) is
`crates/viewer/GUI-DESIGN.md`'s.
