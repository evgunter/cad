# Assemblies and mates (A1–A13)

How editor-core keeps DESIGN `[assemblies]`: an assembly is an ordinary
document whose leaves instantiate other documents. What a placement, a
mate and a value are is DESIGN `[placement]`; what checks an assembly at
rest is DESIGN `[assertions]`. The census and its contacts are
`crates/topo/README.md`'s, and the user's walk is
`docs/guide/assembly.md`.

## Where in the code

| Decisions | Modules |
|---|---|
| A2 evaluation seam, memo | `src/part.rs` (`PartResolver`, `ResolveFault`), `src/eval/parts.rs` (`PartStore`, `Reached`, `PartFault`); `graft_disjoint_all_keyed` in `crates/topo/src/instance.rs`; the copy's frame in `src/eval/framed.rs` |
| A2a pairing doors | `mispaired`, `Mispaired` in `src/ident.rs`; the doors in `src/product.rs`, `src/mate/solve.rs`, `src/checks.rs`, `src/resolve/mod.rs`, `src/resolve/pick.rs`, `src/stackup.rs`, `src/drive.rs`; the memo's drop and the dual's build of record (`evaluate_recorded`, `RecordMispaired`) in `src/eval/mod.rs` |
| A3, A11 placements, mates, solve | `Node::Place`, `Node::World`, `Node::Space`, `InstantiatePart`'s `target` and `constraints` in `src/node.rs`; `src/mate.rs` (`Constraint`, `Mate`, `Value`, `Coord`, `MateRef`, `MateFault`), `src/mate/orient.rs` (`Orientation`), `src/mate/coset.rs`, `src/mate/solve.rs`, `src/mate/value.rs`, `src/mate/pin.rs` (`Placed`, `stand`), `src/mate/corner.rs` (`corner_frame`), `src/mate/unobservable.rs`; the fold in `src/eval/wire.rs` (`fold_with`); `DocEdit::SetConstraints`/`AddConstraint`/`RemoveConstraint` in `src/edit.rs` |
| A4, A13 identity, pins, update | `src/ident.rs`, `src/update.rs`, `DocEdit::UpdateReference` in `src/edit.rs` |
| A4 split, inline and flatten | `src/refactor.rs`; `InterfaceRecord` in `src/node.rs` |
| A5 at-rest check | `src/checks/at_rest.rs` (`AtRestEvidence`, `InterferenceFinding`, the quieting rule), `src/checks/at_rest/carried.rs` (`Route`, `CarriedInterference`, `CarriedAtRestFinding`, `CarriedCoincidence`, `AtRestRow`); `CheckId::AtRest` in `src/checks.rs` |
| A6 improper frames | `src/placement.rs` (`Frame`); `Node::Mirror` in `src/node.rs`, `wire_mirror` in `src/eval/wire.rs`, `mirror_body` in `crates/topo/src/mirror.rs` |
| A7, A8 interchange | `PlacedInstance` in `crates/step-import/src/lib.rs` |
| A9 partitions | `relative_freedom_components` in `src/mate/solve.rs` |
| A11 (2) bundles, spaces | `solve_bundle`, `fold_bundle`, `overconstrained`, `pins` in `src/mate/solve.rs`; the space derivation (`Doc::space_of`, `node_space`, `space_fault`) in `src/doc.rs`; the one cross-space predicate `Doc::across_spaces`; an instance's copy in `src/eval/wire.rs` and `src/eval/parts.rs`; picks (`VarDef::Pick`, `pick_fault`) in `src/var.rs` and `src/edit.rs` |
| A10 the product slot and the gather | `Node::Place`, `Node::World`, `Node::Assemble` in `src/node.rs`, `Doc::product` in `src/doc.rs`, `src/product.rs` (`product_recorded`, `assemble_gathers`), `DocEdit::SetProduct` and `DocEdit::place` in `src/edit.rs`, `mate::Placed` and `mate::stand` |
| Store (AQ1) | `Workspace` in `crates/pncad/src/workspace.rs` |

## Scope

**A1 — The scope ladder.** (a) Instances of pinned parts, rigid frames
and patterns. (b) Mates between copies, solved constructively. (c) Mates
solved numerically, under the witness contract
(`crates/editor-core/README.md` W8). (d) Kinematics. *Not yet built:*
(c), which is what A11's refusals point at
(`work/msolve/mates-that-need-a-numerical-solve-refuse.md`), and (d)
(`work/msolve/an-assembly-has-no-kinematics.md`).

## Evaluation

**A2 — An instance evaluates its part and places the body.** An
instantiate node resolves its reference through the evaluation's
`PartResolver`, evaluates the pinned document at the ambient ε, and
takes its product (A10). Its copy is that body, shared and not rebuilt,
under the instance's map.

- A part whose recorded ε disagrees refuses `EpsilonSeam`.
- Each `(reference, ε)` is entered once per evaluation. A part the prior
  carried under the same pin is reused, and one that faulted is asked
  again.
- A reference already on the way down is a cycle, and refuses naming the
  loop.

**A2a — The pairing doors.** A door that takes a document together with
a value of one refuses a mismatch before reading the value (DESIGN
`[assemblies.pairing]`). All compare the identity stamp by one predicate
(`ident::mispaired`), each refusing in its own error vocabulary:

- `product` and its variants; `checks::run_checks` and `run_checks_on`;
- `SolvedPoses::placement`, whose value is a solve;
- `resolve::apply_with_names`, which reads the evaluation's names;
- the pick doors: `NodePick::patch_names`, `NodePick::boundary_names`,
  `pick_face`, `pick_front`, `mark_in_front`;
- `drive::certifying_vector`, which reads which rows are assertions;
- `range::admit`; `stackup::sensitivities` and `stackup::stackup`; and
  `eval::evaluate_recorded`. The last three bind a build of record, so
  they compare more than the document (DUAL-DESIGN DL3).

The memo reads the stamp as well. It has no `Result` to refuse in, so it
drops the prior whole and records that (`Evaluation::prior_refused`).

A pairing is about identity and never version, so a later evaluation of
the same document is admitted. A value that carries no identity, such as
a bare `StableName`, is outside the rule, there being nothing to
compare. A pick is therefore stamped: a `NodePick` keeps the document it
was built from and puts it on every `PickTarget`, whose only mint it is
outside this crate's own tests. The document is compared before a
target's node, because two documents built from one recipe mint the same
node ids.

## Nodes and mates

**A3 — A placement copies one body, and its constraints say where.**

- `Place { source, target, constraints }` copies the body it reads into
  a space. `InstantiatePart` does the same with a pinned document's
  product. A copy marks its source's names as its own (names README,
  N1), so a selection names a part's face by the part's own name under
  the instance's mark.
  *Not yet:* a placement marks nothing
  (`work/refs/a-union-renames-what-its-members-hold-when-one-is-re-pointed.md`).
- The world's space is minted with every document, and `Node::Space`
  mints others. Only a placement's target reads a space.
- A reader of one piece of a copy reads a pick (`VarDef::Pick {
  placement, of }`), a path that crosses only placements and `⊔`s.
- Repetition is an index variable (DESIGN `[repetition]`). No node is a
  pattern.
- **A constraint is addressed by its placement and the id minted with
  it**, never by its position: constraints have no order.

**A mate equates two poses of one kind**, and the kind is the primitive:
frames coincide, axes are coaxial, planes rest, points are a ball,
directions are parallel, pivots seat a rim on a rim, and flags lay two
faces in one plane with an edge of each on one line.

- `on` is read off the body being copied, `to` off geometry in the space
  the copy joins. There is no world frame and no part frame to read.
- A mate holds no number. A plane, axis, pivot or direction mate holds a
  sense, `Same` or `Opposed`, beside its orientation; two faces stacked
  are `Opposed`. A point, flag or frame mate has none, and turning a
  flag or a frame over is a `Flip` on its side. A flag's keeps its side:
  the half-turn about the line in its plane perpendicular to its own.
- Two flags mated as read look the same way, as two faces laid flush do.
  Two faces are stacked by a flip on one side: `flag(block.bottom,
  its front edge) ≡ flip(flag(plate.top, its front edge))` stands the
  block on the plate, and without the flip it stands inside it. No
  refusal says so, since a mate declares no contact.
- **A finer mate is built by a cut** (`PoseDef::Cut`), which holds its
  first pose whole and reads the second only for what the first leaves
  open: a plane by a plane is a flag, a plane by an axis or an axis by a
  plane a pivot, and a flag by a plane or an axis a frame. So a block goes
  into a corner by three pairs of faces, and no value is left.
- **A direction ends the turn about an axis**, by the way it points across
  it: an axis taken with one is a flag, and a pivot a frame. It is a role, a
  face's normal or the way an edge runs, so a flat beside a bolt's hole says
  which way the bolt faces, and its distance from the hole is not stated. A
  face that leans to the axis is read for the part of its normal across it.
- **How near its axis a direction may run** has two limits. One that the
  band cannot tell from the axis refuses where the pose is read. Past that,
  the turn is a quotient by the sine of the angle between the two, so
  rounding moves the copy's far points by its arm over that sine: the
  placement holds that lever to the run's rounding reach
  (`crates/geom-core/README.md`, "Float rounding"), as it does the least
  turn's, and refuses `Unleverable`. A direction or an axis read off a turn
  that was itself ended so carries that turn's error, so the two are held
  to the product of their sines. *Not yet*: a datum, or a profile's
  frame, built so is asked only the first
  (`work/coincide/a-meet-decides-a-sine-against-a-length-band.md`).
- **A flip of the pose cut turns over what it makes**: the pivot's axis, or
  the flag with its side kept. The frame of a flag turned over is
  half-turned about its `y`, and so is no `Flip` of the frame, which turns
  it about its `x`. Two faces that meet are written by flipping the plate's
  plane inside the innermost cut.
- **A flip of what cuts is no flip of the result**, with two exceptions. A
  plane cut by a plane reads which side the second faces. There it says
  which side of the line is kept, which is another flag; the line then runs
  the other way, so an axis mate that reads it counts the flip. And a
  direction says which of two opposite turns is meant, so an opposed pair is
  a flip of the target's.
- **A flip inside a carried pose is that pose's own**, so it refuses no
  mate, except a flip of the plane that a line is cut by, or of the axis
  that a frame is built through. Those were not counted at first, and
  counted silently they would turn a copy the other way by the spin that
  its document already holds.
- **A copy that a mate stood before those two were counted** keeps its
  place once the flip is taken out only with its spin, and its slide along
  the mate's own direction, negated. The refusal says so where it holds.
- **Which mate says what two say** is `mate::finer_mate`. It evaluates
  both, and writes the one mate only where every place it leaves the copy
  holds both. Else it says why: one of the two would refuse alone, one is
  enough, they
  face opposite ways, they stand to each other otherwise on the copy than
  on the target, or an axis is square to its plane on neither part, where a
  pivot leaves a turn that the two fix. Where only the parts' shapes differ, the
  refusal carries by how much, and the mate that holds the first all the
  same: a script stops there, and its author takes that mate in one line.
  An edge of the plane's own face cuts it
  nowhere, and the one mate is the flag of the two. A flag's line lies in
  its plane, so where the plane mate stands off, that flag does not hold
  the axis mate as it was given: the two edges stand off too, one over the
  other.
- **Which mates a cut mate says** is `mate::said_apart`, the way back,
  read off the definitions: each pair with its sense, or none where the
  cut does not read one. The placement editor lists a mate's pairs by it.
- **An overconstrained bundle's refusal names the one mate** by kinds
  alone, since an edit door reads no geometry, and says where it holds.
  The placement editor writes it as the second pair is picked, and where the
  parts differ it lands the mate that the refusal carries and says the
  difference in the pair's row, since somebody is looking there.
- **A cut written by hand holds its first pose exactly** and reads the
  others only for what is left, so a side whose angle differs comes to the
  line and not level.
- A mate declares no contact. Whether two copies touch is the census's
  to find (A5).

**A value sets one freedom that the mates leave**, to a `Length` or an
`Angle`, and says along or about what:

| The mates | Leave | A value may run |
|---|---|---|
| plane | two slides, a spin | along a target axis, or a direction or axis read in the target space |
| axis | one slide, a spin | along the mated direction, or either of those |
| direction | three slides, a spin | the same |
| point | a rotation | as a chain of at most three spins |
| pivot | a spin | about the target's own axis |
| flag | one slide | along the target's own line (`Slide` with no axis), or a direction or axis read in the target space that runs along it |
| frame | nothing | |
| none | everything | as slides, and a chain of spins |

A spin is about the target's own direction where a mate fixes one. In a
chain, each is about a target axis or an axis read there, no two in a
row about one, applied in the order written.

**The chart** says what the numbers mean (`mate/value.rs`):

- **The turn.** The mate's orientation, one of 24, puts the copy's mated
  direction `d_c` at `n = O·d_c`. The least turn `S` carries `n` onto
  the target's `d`. The spin turns by `θ` about the target's own
  direction `a`, so the turn is `rot(a, θ)·S·O`. `a` ignores the flips
  on the target's side, so a flip written on either side of a rest
  leaves the spin turning the same way.
- **The slides.** The copy stands at the point of what the mates leave
  that is nearest the target's origin, plus its slides. A slide moves it
  exactly its value, along a unit direction in what the mates leave: the
  mated direction, or the shadow there of a target axis carried by `S`,
  or of a read direction.
- **A flag mate** fixes every turn, so it writes no orientation and has no
  chart to carry a target axis: a slide along one refuses
  (`NoCarriedAxis`). Its slide is the copy's origin measured from the
  target's along the target's own line, which runs with the face on its
  left as seen from outside. A flip on either side leaves that way
  unchanged. A pivot mate's spin is read through the chart, as an axis
  mate's is.
- **What is admitted.** The slides must be independent and span what the
  mates leave (`SlidesDoNotSpan`, naming the ones to write). A read
  direction must also lie there within the band, measured by the length
  its value would leave the copy off it. Target axes are decided once,
  from the source; a read direction at each evaluation, since it moves
  with its body.
- **The one pole** is `n = −d`, the orientation written backwards. It
  refuses `Backwards`, naming the orientation to write.
- The chart reads no body that a pose is read off, so a value edit never
  moves with one. Zero says that the copy's coordinates agree with the
  target's as far as the mates allow.

**A bundle says every freedom.** The one constructor (`Placed::of`)
writes the constant `0` on each that its caller did not name, so a copy
stands exactly where its author means. A gesture names the slides off
the source's geometry before calling it (`mate::seat`). The raw edit
doors read no geometry, so what does not span is the solve's to refuse.

**Where a turn is decided.** Near the pole the least turn's answer is
not determined at ε. That is where its chord from the pole, levered by
the reach of what the turn carries, is within the band, or where twice
the arm over that chord passes the rounding reach
(`crates/geom-core/README.md`, "Float rounding"). If even the
orientation nearest the target does not clear the second, none would,
and the refusal names none. So what matters is what the turn carries,
for each reader (DESIGN `[placement.datums]`):

- a placement: its copy, along its written slides;
- a sketch on a face: the profile's loops, and each sweep of them;
- a trace: the crossing it takes, and nothing past it, since the turn
  does not move the traced face;
- a read of a datum's roll (its x or y axis, or whole frame): the
  reader's own points. A read of its z axis or xy plane: the datum's
  origin. The datum itself decides only the pole, over the session box.

Slides are decided at the placement over the session box, not at what
reads it, since the freedom ranges wherever the copy may stand.

**A12 — Mate sides are reads.** So a mate depends on the bodies its
faces are read in, and everything true of a read is true of a side:
deleting its body leaves the mate unresolved, a name that stops
resolving is repaired by `Rebind`, and a cut that separates the two is a
severed read. A mate places nothing by itself.

## Identity, pins, split and inline

**A4 — Identity, pins, and the split/inline pair.** The rules are DESIGN
`[assemblies.pins]`, `[assemblies.saving]` and `[assemblies.split]`. A
resolver returns a document only when its store holds bytes that hash to
the pin, and otherwise refuses `NotHeld`, which is that seam's refusal
alone (IDENTITY DI2). All three refactors are pure, compute no frame,
and return values plus edit lists.

*Split* (`refactor::split`) cuts a set of nodes into a new document and
leaves one instance in its place, standing where they stood. Its product
is the cut's one world copy, or the `⊔` of them.

- A severed read refuses. A cut takes whole placements, so a cut
  placement whose constraints read a kept copy severs that read.
- A read of the cut from what remains crosses only where the instance
  carries what it reads: a selection whose every name one cut copy
  holds, or a read of a cut copy. Each is written afresh over the
  instance's copy. A read of the body behind a copy crosses only where
  the copy stands at the identity, decided by evaluation.
- Names re-anchor by recorded `Rebind`s.
- A variable moves with its readers, and one that nothing reads follows
  what it reads.

*Inline* (`refactor::inline`) mints a new space, copies the other
document into it with that document's world read as the space, and
rewrites the instance as one placement of the spliced product under its
own constraints. No motion is composed, so every variable keeps driving
its copy and nothing refuses for its numbers.

- What the host reads of the instance's copy, it reads of the new
  placement's: the same piece, by the same names, whether a node, the
  product, a definition or nothing but its own name reads it. A named
  source, pick, selection or pose keeps its name and gets a new id, as one
  of the part does.
- One that cannot be written so refuses, and the document is unchanged: a
  named direction, pivot or flag that no node reads, and a selection that
  lies in two members of a family.

*Flatten* (`refactor::flatten`) is an edit of its own. It takes a
placement written as the identity, whose source is in a new space that
nothing else copies out of, moves the space's contents into the target,
and deletes both. Anything else refuses. What read the copy reads what it
copied, by inline's rule. It refuses too where what was copied cannot hold
what the copy does: its name where both have one, its appearance where
that is a pick or one member of a family, and the product's read, or a
pick's, where it is such a member. A name that says an entity as a member
of the placement's own family refuses too, since nothing says it after.

*Acceptance.* Split-then-evaluate equals the unsplit evaluation at
structural and name-resolution identity, up to the order of copies.
Inline-of-split, flattened, returns the document split was given, up to
minted ids and order.

*Crossings.* A constraint whose two sides fall on opposite sides of a
cut is recorded in the instance's `InterfaceRecord`, which feeds the
content key. Evaluation refuses `CrossingUnverified` when the part-side
name no longer resolves in the pinned product. **Only a mate both of
whose sides resolve to a member crosses** (AQ8): any other never solved,
and a record of it would assert a relation no evaluation established.
Split and the solve ask one predicate, `member_of`.

**A13 — Update is per reference.** `DocEdit::UpdateReference` moves one
pin, recorded, and does not resolve it. `update::update_references`
writes one such edit for each site of an id and applies none, and
applying the list whole is what makes it atomic. Several pins of one id
are legal, and `update::mixed_pins` reports them.

## Mirror

**A6 — Every pose is proper.** A reflection is not a pose, so a mirrored
body is a construction, `Mirror { body, plane }` (MIRROR-DESIGN P1–P4),
and not a placement. A frame handed in is an origin, an axis and a
reference direction, never twelve numbers, so a mirror, a scale or a
shear has no spelling. STEP import refuses a mirroring placement.

## Interchange

**A7 — What is kept open.** World geometry is materialized, so volume
and clearance queries read it directly. A verdict is never cached into a
pin.

**A8 — Interchange flattens.** Import gives the multi-solid body and one
`PlacedInstance` per solid (component, occurrence, transform), so that
the import can be re-adopted as an assembly without parsing it again.
Export writes each positive shell as its own `MANIFOLD_SOLID_BREP`, and
neither assembly structure nor contact records. *Not yet built:* import
as an assembly document
(`work/importgate/an-import-does-not-arrive-as-an-assembly-document.md`).

## Relative freedom and the product

**A9 — Relative freedom is component structure.** Two copies are
relatively free exactly when they lie in different connected components
of the recipe under its reads. That takes no solver and no geometry.
Every copy pinned to the world has a world pose, and a copy in another
space is compared with nothing outside it. Free-moving is display state
(IDENTITY DI5).

**A10 — The product is a slot.** A document's product is the body its
product slot reads (`Doc::product`, set by `SetProduct`): one copy in
the world, or a `⊔` of several.

- Only an edit that says so places a body or sets the slot. Nothing
  derives a product from what reads what.
- A slot that reads nothing is a valid document, and a door that needs a
  product refuses `EmptyProduct`. A slot whose body was deleted is a
  stranded reader, and refuses `StrandedProduct`.
- `product::product` gathers what the slot reads. A `⊔` it does not read
  is gathered and checked by itself.

## The constructive-solve boundary

**A11 — Five rules, decided structurally.**

**(1) A placement's mates fold by subgroup algebra, measuring nothing.**
Each mate pins the copy to a coset of a subgroup of SE(3), the symmetry
of its target pose (`Subgroup`). A constraint is admitted by family:

- two mates only where their families meet transversally, which only a
  ball's and a direction's do;
- a value only on a freedom that every mate leaves, set once. A slide is
  a translation equation and a spin a rotation one. So a slide beside a
  ball refuses (`SlideTurnsABall`): the ball leaves no translation to
  set.

What remains decides whether the copy is determined, by codimension
alone. So a copy's space is the recipe's and never a value's. The edit
doors ask both each mate's own admission and the bundle's. Loading asks
the first, and the fold the second, for a state that no edit door saw.

**(2) A placement is the bundle of its constraints**, folded where the
placement evaluates (`eval::wire::fold_with`). Every face is a value
there, so a mate reads a face of any copy.

- **It is parametric.** Its numbers are values, so a variable can drive
  where a copy sits.
- **Every bundle pins its copy.** One that leaves a freedom unwritten
  refuses `Unpinned` at the door.
- **A read across two spaces refuses**, decided from the recipe.
- **No edit records a frame**, so removing a constraint or a body is
  never refused for the placement it removes, and replay solves nothing.

**(3) A constraint beyond the pin refuses** (`Overconstrained`), naming
every constraint any of whose equations the rest already fix, and never
"the later one". Where two copies meet beyond what their mates fix is a
contact, and the recourse is an assertion.

**(4) The solve is total and per placement.** No cycle is ever solved,
because a placement that reads its own copy is a read cycle, which the
door refuses. An instance's `on` side is no such read: it is of the
part's face in the part's own coordinates, which the instance's motion
carries and does not compute. A bundle that refuses faults its own
placement and nothing else. The solve says where each copy is, never
that there is a product, so a document can solve whole and have none.

**(5) World poses, members, and what the solve reads.**

- **A copy pinned to the world has a world pose**, its targets' composed
  onto its own, and one pinned at a pose returns that pose bit for bit.
  A copy in another space has only its pose there.
- **The fold reads the poses its mates read**, at the evaluation's own
  scalar, its values, and one more number: the copy's **reach**, an
  upper bound off its own geometry, which levers the chart's decisions
  with no floor and no constant. It constructs, and fits nothing. So a
  seed run's poses carry tangents, and a box run's are enclosures.
- **The member walk** (`mate::member_of`) resolves a face selection from
  its operand down to a live placement, through indexed reads, families
  and unions. It decides what a crossing names; the fold does not use
  it.
- **Faults.** A side that does not evaluate is `SideUnevaluated`,
  carrying the refusal, and a copy whose reach is not in hand
  `Unleverable`. A target read off a node that failed poisons the
  placement through that node.

## At rest

**A5 — The at-rest check reports what the census found.** The census
runs once, in the gather of each `⊔` (`product::Census`), in the world
or in any other space, and decides every pair of arrivals its pre-filter
cannot prove apart. Copies that no `⊔` joins are compared with nothing. The check
(`checks::at_rest`) reads those findings, and runs no predicate of its
own. It reports and refuses nothing (CHECKS DS6).

| Two arrivals are | Then |
|---|---|
| apart | nothing |
| in contact | a coincidence row of the product and a record that cites it, a mate's seat and an unmated touch alike. The coincidence door asks about it |
| flush: two faces on one plane, cylinder or sphere, facing the same way, sharing a run of an edge and no interior | a row that no record cites |
| overlapping | an interference finding |
| undecided | a could-not-look finding, saying why |

**An interference is decided by the census and localised by the kernel's
own intersection.** The verdicts that decide it are a vertex of one
inside the other, two faces on one carrier facing the same way and
sharing interior, a touch where the materials meet, a pierce, a crossing
or edge wedges that overlap. Each connected solid of the intersection is
one finding, named by the faces that bound it. An intersection that
cannot be formed, or a scalar that builds no body, leaves one finding
for the pair, loud, which nothing quiets.

**Quiet is an assertion about this very row:**

- **A contact or a flush pair** is quieted by a holding `offset = 0`, or
  the `min` or `max offset` that touches (DESIGN `[assertions.quiet]`), whose
  two selections are the row's two cells, each at the read its arrival
  came through. It matches cells, so another contact of the same two
  copies stays loud.
- **An interference** is quieted by a holding `offset ≤ b` or `offset = b`,
  `b` decided negative, over an opposed pair of faces that bound the
  overlap, where the overlap lies between their carriers, which the
  kernel's own boolean decides. An undecided pair beside it keeps it
  loud, unless that pair bounds the overlap too: a pin pressed into one
  bore and slipped into another is not all said by one offset.

**Across the seam, a part's findings stay the part's.** A part crosses
as one copy, and its own censuses decided its insides.

- Its records ride with its product and cite the part. Nothing is
  verified again, and what a host census finds inside one arrival is
  discarded. Every finding about a pair names its two cells, an
  escalation included, so the discard places it by them.
- Its interferences, could-not-look findings and unproven rows ride too,
  from its product and from every other `⊔` it holds, in whatever space.
  Each has its route. An interference and a could-not-look finding have
  the read of the `⊔` they are of too.
- Each is reported once per part, against the first instance it came
  through, however often the part is placed. An instance that no `⊔`,
  boolean or product reads reports them all the same
  (`carried_findings`).
- What a cap kept a part from looking at is not known, and the host says
  so (DESIGN `[failure]`). Today: one could-not-look finding for each node
  that a cap refused, `AtRestEvidence::CapReached`.
- They are quiet only as the part's own assertions quiet them. A host's
  assertion quiets none, since a finding belongs to the door that decided
  it. A loud unproven row still takes the host's severity.

*Not yet:* a cut or a union of an instance's copy censuses the part's
pieces again, and reports what it finds between them beside the part's own
row
(`work/atrest/a-cut-of-an-instances-copy-reports-its-census-row-in-the-parts-reads.md`).

## The document store (AQ1)

The store (`pncad::Workspace`) keeps every version it is given and only
grows, so a pin it served once it always serves.

- **Versions and heads.** A version is a document's canonical bytes,
  named by its pin; the id is left out, so a fork shares its original's
  versions. A `*.pncad` file is a document's *head*, its current state
  alone. The store has a *versions area*, every head and all that heads
  pin, transitively, which is the only thing `resolve` reads, and a
  *history area*. The door that writes a version fixes which. A file that
  a version names by its hash (a font) is kept once beside the areas,
  written before the version, so a version held is held whole.
- **What a pin is owed.** `resolve(id, pin)` serves any version held for
  `id`, whatever the head. A reference is current, behind or not held.
  One that is behind is drawn at its pin and offered the update, and
  only one not held refuses.
- **A door that moves a head** writes the version and everything it pins
  into the folder, copied from the source store or the evaluation. It
  refuses `NotHeld` when neither has a pinned version, and only a caller
  that asks to keep it saves anyway. It names the head it replaces, or
  asks to overwrite, and a named head that moved meanwhile refuses.
- **History.** A node is (document, parent, pin), one for each action,
  named by its hash, with no clock and no stored edits. It is written as
  the action is taken, so unsaved work survives a crash, and a fork
  copies it. **History never costs the head**: what the folder cannot
  read or write of it is said, and never refused.
- **Backends.** A directory, and memory, for the browser, tests and an
  untitled session, copied into the folder at the first save. Files
  never change and are named by hash, so clones of a folder merge as a
  union. Git tracks both areas, and the store's ignore file names what a
  copy does not need.

*Not yet:* pruning, and version reads for a session with no folder
(`work/versions/`).

## Open questions

- **AQ4 — Per-instance arguments**, `InstantiatePart { …, args }`,
  applying the pinned recipe at `args`. Not implemented.
- **AQ5 — In-context capture**: what an edit made to a part from inside
  an assembly means.
