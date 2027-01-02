# What a recipe reference may be (DM1–DM8)

What a node of the recipe may point at, what each kind of pointer means,
and what an edit owes the pointers it touches. Identity across time is
`crates/editor-core/IDENTITY.md`; how a name is spelled is
`crates/editor-core/src/names/README.md`.

## 0. The two shapes of reference

- **A read is a DAG edge**: an operand's read of a variable (DESIGN
  `[variables]`), typed by the kind its slot admits, checked at the edit
  door to be live and acyclic. Ids are minted and never reused, so it
  names one thing for good.
- **A stable name is frozen, and is not an edge.** It is written once
  and resolved at each evaluation through the N5 ladder (`NodeGone`,
  `Ambiguous`, `Vanished`), so a set of names never shrinks silently.

The names a node depends on sit in one of two places:

- **A selection**, `Select { body, names }`, pairs the two shapes: the
  body is an edge, saying which value to read, and the names say which
  entities of it. What selects reads the selection like any variable,
  and the ladder runs in the selection's evaluation and nowhere else.
- **A payload**, a name a node holds itself. `Node::payload_names` is
  the one list of these.

A name is checked when it is written, and `split` refuses a cut whose
taken nodes name what stays behind. Nothing else refuses on one: a later
delete strands it and says so (DM7).

A pose read off geometry or built from other poses is a variable, each
of its reads an edge (DESIGN `[variables.poses]`).

## DM1 — What stands on a face reads the face

**What is built on a face locates itself by reading the face's geometry,
never by copying numbers off it.** Copied numbers would lie about why
the thing is where it is, and would stay behind when the face moved.

- **A sketch on a face is drawn on a frame read off the face**
  (`DrawnOn`). The frame is the one a placement onto the face would give
  under the same orientation, spin and slides, computed by that
  placement's own chart and decided over each body that stands in it
  (DESIGN `[placement.datums]`). It may trace faces of that body; there
  is no second frame rule for one that does. The profile and every sweep
  of it are in the body's own space, and nothing is placed. A signed
  depth then sweeps above the face, a boss, or into it, a pocket's tool.
- **A body on a face is placed against the face's plane**, by a `Plane`
  mate from its own start cap, flipped so that it looks along its own
  `z`, to the pose `Plane { face }`, with values setting the freedoms
  left. Which way it is turned on the face is the spin's, since a plane
  has no direction in it.

In both, the face is a `Face` selection. So the body follows the face
when it moves, and a face name that stops resolving fails typed exactly
as a fillet's edge does, with the same repair, `Rebind`.

- **DM1a — The read-back returns the chart's axis and the face's sense
  side by side**, uncorrected, because they are two facts. DM1's plane
  states its normal as sense times axis.
- **DM1b — A face that is not planar refuses at evaluation**, naming the
  kind it found, so a caller without a GUI gets the answer the GUI
  pre-empts (DM2).
- **DM1c — A pose read off a face is read at the scalar in hand**, so at
  `Interval` it is an enclosure, which is what a face's plane is there.

## DM2 — A carrier's kind is a value, not a verdict

Read-back gives values and never verdicts. "Is this at z ≈ 1" is a
numeric predicate and owes a margin; "is this face planar" compares a
stored tag, which is where the intent is kept, and owes none. So
`topo::readback` and `names::interrogate` answer a face's kind
(`face_carrier_kind`), and the GUI offers DM1's sketch only on a planar
face.

## DM3 — A member is read by index; a split's halves are ports

- **A split defines two `Body` outputs**, `above` and `below`, each a
  variable with its own table of names. What the split only passes on
  keeps its name, and the variable says which half it is read in. What
  the split makes or divides says its half (N1), since the halves can
  meet again in one body.
  Reading the split as a whole names no one output, and refuses.
- **A member of a family is read as `xs[i]`**, one `Count` expression
  per index, inside a binder or outside one, and that is the only way to
  reach one. It is a read with its index written in the slot, not a
  variable, so two readers wanting one member share the family and a
  named `Count`. An index outside the range leaves the reader
  unresolved, never re-pointed, and so does a count of an index that is
  not the family's at that place (DESIGN `[repetition.keys]`). An edit
  that writes a read writes its key: a count written by its place is of
  the family's index there, and one taken off the document stays of the
  index that it was of. Where a list's entry is pointed at another
  family, the keys that it leaves out are not written, and keep their
  counts there, a member's key a member's and a row's a row's; where the
  families do not allow it, or the first is gone and the key is not as
  long as the second's indices, the edit is refused and says which key.
- **The index is said once.** A member read alone answers with its
  source's names, unqualified, since the read already says which. The
  names carry `Member { (i, …), of }` where the family is read whole, or
  where an operation carries an entity on from a member. So `Union(xs)`
  and `Union([xs[0], …])` name alike: they read the same things.
- **A selection reads one body**, so it reads a member the same way:
  `Select { body: xs[i], names }`.
- **A mate's side is a seat like any other**, so its index may be any
  `Count` expression. What has to know the member without evaluating
  refuses, naming the mate, where an expression picks it: today that is
  `split`, which records a mate that crosses the cut. *Not yet*: such an
  index is refused at a mate's side (`SideIndex`), and `split` passes
  over the mate in silence
  (`work/refs/a-split-passes-over-a-mate-whose-member-an-expression-picks.md`).
- **A slot admits its kind.** A body slot refuses a profile, and refuses
  a family with the recourse `{k in xs: op(xs[k])}`. A list slot takes a
  family whole (DM4).

*Not yet:* the flat listing of a pattern of patterns
(`work/refs/an-indexed-read-of-rank-two-has-no-family.md`).

## DM4 — Union and intersect take a list, subtract a pair

**An operator's shape is its algebra's.** `Union`, `Intersect` and
`Assemble` do not care how their operands are grouped, so each takes one
list. Difference neither commutes nor associates, so `Subtract { from,
tool }` has two named seats. Its tool is a list too: the cut is `from −
t₁ − … − tₙ`, free of order in the tools, and fuses none of them
together.

`Assemble` keeps its members as separate pieces, glues nothing, and runs
the at-rest census (DESIGN `[operations.operators]`, `[assertions]`).

**A list is a `Bodies`**, a family a binder yields or reads written out,
and a family is spliced into a written one as `[a, …xs]`, or as
`[a, …xs less xs[k]]` for all of it but a member. A left-out key is read
as a member's is: one outside the family's range, or of other indices
than the family's, is unresolved and typed, and the members that stay
keep their own keys and names. An edit that points the entry at another
family without writing its left-out keys keeps what each says, by its own
indices where the new family has them, and refuses where that is not
known. Every reader of
a `Bodies` takes any of these. A list of one builds that body, and an
empty one builds the typed empty body, so a family whose count reaches 1
or 0 still builds. *Not yet:* naming a written-out list so that several
readers share it
(`work/selfref/a-written-out-list-of-bodies-cannot-be-named.md`).

### Why not a chain of pairs

A chain wraps every operand's names once per link, so a name would
record how deep its body joined, and removing one body would rename all
that joined before it. In the die, whose 21 pips are fused into one
tool, one deletion would break up to twenty fillets.

- **A name records neither the depth nor the read.** An operation that
  gathers bodies passes on their names (names README, N1), since in a run
  of operations the read is the depth. What has to be told apart is told by
  what made it several: two placements of one body by the placements' marks,
  and an assemble's pieces by the ids that its members got when they were
  listed.
  - No position is recorded, so removing a member leaves the others'
    names alone.
- **`SetMembers` is the one edit to a list**, and it states the whole
  new list. It refuses a member that is not live, a cycle, and a family
  written as one member. A loft's sections may be re-pointed by it, but
  are added, dropped and reordered by `SetLoftSections`, since each
  after the first carries a station. The same edit writes the loft's
  match, since each strut of one ends once on every section.
- **What follows the list's order says so.** The order is the author's
  statement. It decides which description a glue keeps (the first
  listed; a subtract keeps `from`'s) and which member a refused fold
  step names; a fold step's own rows follow it too (below). An empty
  step is the empty body for an intersect, and a kernel bug for a union.

### Contact is judged pairwise, before the fold

**Whether two members meet does not depend on the others.** So every
pair whose closed bounding boxes meet is judged first, as the union of
those two (an intersect's, as their intersection), and the fold decides
no carrier pair again: it reads the verdict through each face's member
parents. This is why:

- **A contact that a third member covers is still recorded**, and a pair
  the band leaves undecided refuses the union in every order, even where
  a third member covers it.
- **The judged rows are free of the order.** What a fold step itself
  decides, a coincidence among three or more members, is a row of that
  step and follows it. Every row says which it is, and together they are
  the evaluation's whole list of decisions.
- **A row names member cells.** One the fold minted is spelled as the
  member cells it is made of, so one fact has one spelling. Its relation
  is `Meet`, the carriers sharing a point; `OnCarrier` stays only for
  one member's own vertex or edge on one member cell.
- **A step builds the same body and rows from a verdict it is handed as
  from one it decides.**

The cost is up to n(n − 1)/2 two-member unions, less what the boxes
prune. If that is ever a measured problem it goes to Ev, rather than
being optimized around the rule. Copies of one body have a certified
fast path that changes no answer (`crates/editor-core/README.md`).

## DM5 — A read repeated is answered by the operation

`Union([A, A])` asks what two variables that evaluate to one body ask,
so it gets the same answer. Refusing it at the door would refuse a
spelling and admit the geometry; collapsing it to a set would rewrite
what the author wrote.

- **Union and intersect** judge the pair like any other. Every cell
  meets its twin, structurally, and the result is `A` with `A`'s names.
- **Subtract**: `A − A` is the typed empty body.
- **Assemble**: two coincident pieces, an interference.
- **Loft**: a section listed twice is degenerate, and refuses.

A meeting *within* one operand is that operand's record, and no operator
above judges it again (DESIGN `[coincidence.booleans]`).

## DM6 — No edit infers a re-point

**A read changes only by an edit that names its new variable.** Every
slot is written through one door, which runs the checks the insert door
runs (`check_written_node`) and reports, without refusing, the names it
strands downstream. The kernel's `DeleteNode` leaves its readers
unresolved and picks no survivor.

The *gesture* that deletes a node may do more, by writing the edits out
in one action (`continuation::splice`): it hands each reader to the body
the node **continues**. A node continues a body when it is that body
changed in place, in its space, carrying its entities:

- an operation that works one body in place (a fillet, a chamfer, a
  shell and a draft today) continues its input;
- an operator left with one operand continues it;
- a cut whose tool is deleted continues what it cut.

Nothing else does (a placement, a mirror image, a split's half, a
pattern, a construction), and its readers go with it. A source is a
reader like any other. A member handed back to a list that shows its
family less that member rejoins the family. A name the node carried
returns to what it carried; a name it minted is stranded.

## DM7 — A stranded name is reported by the edit that strands it

The edit stays legal, because a name is not an edge. But a consequence
nobody sees until the next evaluation is what an edit's maintenance
report exists to prevent. A read that an edit leaves unresolved is
reported by that edit too (DESIGN `[recipe.unresolved]`). For names, the
door reports every one whose referent the edit removed, typed, on `Applied.maintenance`. That covers names in
payloads, in selections and in the appearance store
(`StrandedAppearance`). The N5 ladder still diagnoses them, and `Rebind`
repairs them.

**What a reshaping strands.** `SetProgram` removes a referent in two
ways. A piece's name spells its step's minted id (N1), so:

- **A dropped step** strands every name on it, and its id is never
  minted again. A kept step's names follow it to wherever the new
  program draws it.
- **A kept step's piece the new program no longer draws** is removed
  too, as when a `circle_split`'s count is lowered.

The door decides the second off the program's shape alone, evaluating
nothing (`profile::path::shape`). It compares the pieces, the runs and
the corners the two programs draw *at generic values*: it counts a piece
as drawn though some value might suppress it, and a joint as a corner
unless the step order itself continues the carrier across it. It reports
a name that denoted something under the old and nothing under the new.

**A value edit reports nothing**, since what a value moves (a fit going
to zero, which loop is outer, two runs joining) is a predicate flip,
which it may move back. Resolution diagnoses it.

## DM8 — From an authored step to its canonical segments

The map from a profile step's argument (`SlotId::Profile`) to the
segments it became (`CanonicalSegment`) is a function in `program.rs`
over the records the evaluation already produced, so it cannot disagree
with the geometry, and it is not persisted. Derived again elsewhere, it
could; and `crates/profile` has no word for an authored step.

- **Replay says the span of each step and where each radius landed**,
  which is not always the step it was written on.
- **The naming anchor carries that into canonical numbering.** The
  canonical form keeps the author's start and hole order, and normalizes
  only the direction, so a segment keeps its number or is reflected (`s
  ↦ n − 1 − s`).
- **A canonical segment is a position, not a name**, and the same anchor
  pairs each with the piece whose name it has. A loft's match says which
  point of each section a strut joins; `in_order` takes vertex `k` of
  every section, which is a position. A wall is named by the pieces it
  lies on.
- **The anchor is checked** against canonicalization's own record of the
  reversal. A disagreement is the evaluation contradicting itself, and
  asserts. A record that is absent or misshapen refuses.
