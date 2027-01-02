# Persistent naming (NAMING-DESIGN N0–N7)

Recipe steps and picks refer to faces, edges and vertices of bodies that
are rebuilt at every edit. An arena key cannot be that reference, since
it belongs to one body's history. A **stable name** can: it says how the
entity was made, as the recipe node that minted it and the role it plays
there. Replay is a function of the recipe (DESIGN D9) and every birth is
recorded (`[identity]`), so evaluation emits the table of names and
resolving one is a lookup, never a match.

## Where in the code

| What | Where |
|---|---|
| N1 `StableName`, `RolePath`, `RoleSeg`; N2 `Qualifier`; the pass-through set (`verbatim_edge`) | `role.rs` |
| Minted ids (`Mint`) | `crates/editor-core/src/mint.rs` |
| N2 discriminators and ties | `borders.rs`, `plane_pieces.rs`, `discriminate.rs`, `defer.rs` |
| A path's canonical form | `canonical.rs`, `seam_pair.rs` |
| N4 the table; emission, one file per operation | `table.rs`; `emit.rs`, `emit_*.rs`, and `join_names.rs` for closing joins |
| N1 a copy's mark (`PlacedPart`) | `placed.rs` |
| N5 resolution, diagnosis, offers; hit-testing | `crates/editor-core/src/resolve/` |
| N6 the walk to a cell's construction | `crates/editor-core/src/coincide.rs` |
| A name's minter and its geometry | `attribute.rs`, `interrogate.rs` |
| Selectors and filters | `select.rs`, `geompred.rs`; `docs/SELECT-DESIGN.md` |

## N0 — What a name is

**A name is decided by what matters to the entity, never by how the
operation happened to compute it** (DESIGN `[intrinsic.contingent]`).
Every rule below is this one applied, and where a case has no rule this
decides it. Five principles spell it out, each with the check that holds
it.

- **NS1, what a name may read.** Only:
  - the operation's kind and authored structure, up to its symmetries.
    An input is a *sequence* where its place means something (a
    subtract's two seats, a loft's sections, a profile's steps, a
    pattern's index) and a *set* where it does not (the members of a
    union or intersect, a seam's two sides, the constituents of a
    `Merged`, `Borders` walls, `Ends`, the lines of an `EdgeCrossing`);
  - the reads it takes, by minted identity, and the names in their
    tables;
  - the entity's descent, from the kernel's birth records;
  - the verdicts that decided it, which for a union are the pairwise,
    order-free ones (REFERENCES DM4) and never a fold step's.

  So never an order, a frame or a value. A set is written in name order,
  which is a spelling and never a choice. *Check:* the table is the
  same, up to ties, at `f64` and `Interval`, under a permuted set input,
  a changed frame of a split's plane, a tilt within one topology, two
  separately authored identical operands, another edit history (up to
  minted ids), and a permuted arena.
- **NS2, one grammar.** Every entity takes one of four forms, read off
  the finished body:
  - **Carried**: one input entity, by its own name, under a copy's or a
    piece's mark where the operation makes one.
  - **Merged**: it covers several, `Merged(flat set)`.
  - **Met**: it arises where input entities meet and lies in none of its
    own dimension (`Seam`, `Crossing`, `EdgeCrossing`), spelled as the
    set it is made of.
  - **Made**: the operation builds it in a role its kind fixes (`Cap`,
    `Band`, `BlendFace`, a profile piece). A role's arguments are names,
    reads, locators, verdicts and integers the author wrote, never a
    counter.

  A form that does not tell an entity from its siblings takes a
  `Fragment` qualifier (N2). *Check:* one exhaustive map from each
  `RoleSeg` to its form, and a verifier, independent of the emitters,
  that confirms each name's claim on the finished body.
- **NS3, locality.** A name reads only the closures of the entity and
  its parents, and a qualifier only the entity's own relation to its
  siblings: never how many there are, nor which came first. Whether it has
  what its name cites to itself is such a relation (N2). *Check:* a
  feature added elsewhere renames nothing that survives, except a piece
  that comes to share a wall, an edge or a line with another, or ceases
  to.
- **NS4, totality and identity.** Every live entity has exactly one name
  and distinct entities have distinct names. Two that nothing covariant
  tells apart are a tie. A naming refusal on a legal body is a defect.
  *Check:* `check_total`, `NameTable::insert`, and a fuzzer over legal
  arrangements that admits no refusal but `Escalated` and `Band`.
- **NS5, complete records.** A name reads descent from the birth records
  and never reconstructs it, so a missing record is a kernel defect,
  fixed there. *Check:* the birth-record validator, and NS4's fuzzer.

Coincidence rows are records, not names (REFERENCES DM4).

## N1 — A stable name is a derivation path

`StableName { kind, node, path }` is an entity kind, the `RecipeNodeId`
that minted it, and a path of role segments (`RoleSeg`, one closed enum
grouped by operation). A role's arguments are themselves names. A name
holds no float and no arena key, and belongs to its document.

**N1, the scope.** There is one table per output variable, and a name
tells apart only what that variable holds.

- **A name says what made an entity, which copy it is on, and which piece
  of an assembly it is in. It never says which operations the entity
  passed through.** How a body came here is the recipe's to state
  (`[one-way]`), and an operation that keeps an entity did not make it. So
  a cut, a blend, a shell, a draft, a split, a union and an intersect pass
  on the names of what they keep, of every body that they read.
  - What an operation makes or merges is named at it. A piece that it cuts
    is its parent's name with the piece's qualifier (N2).
  - **It re-points nothing and rebinds nothing** (REFERENCES DM6, N5). A
    selection is a read and a name, and an edit upstream changes neither.
    A name passed on denotes the same entity, or what is left of it in
    one piece: a face trimmed, or an edge shortened. Where it is divided,
    merged into something larger, or gone, the name does not resolve, and
    says so. The current means, for an edge: a piece states its ends (N2),
    and the table keeps what is left of an edge that was shortened (N4).

    *Not yet:* a divided face can leave its name on one piece, in
    silence (`work/borders/a-divided-face-or-edge-leaves-its-name-on-one-piece.md`),
    as a piece of a face that an earlier cut divides does
    (`work/borders/a-piece-of-a-face-that-is-divided-upstream-keeps-its-name-on-one-part.md`).
    N2's rule on what a name cites bare is the cure, and is built for edges, but
    not for a seam along a wall that an earlier operation divided: the parts of
    the wall then hold no member face in common, and one piece of the seam can
    keep its name, in silence
    (`work/borders/a-piece-of-a-face-that-is-divided-upstream-keeps-its-name-on-one-part.md`). It
    does not hear a tool that is moved so that the parts share nothing that
    the name cites
    (`work/borders/a-moved-tool-can-divide-a-face-with-no-wall-left-in-common.md`).
    *Not yet* for a face that a split leaves whole and whose edge lies in
    its plane: in one facing it is named as a piece of itself
    (`work/refs/a-split-calls-a-whole-face-a-piece-in-one-facing.md`).
  - **It never asks whether operations commute.** Each states what it did
    to its own inputs, in the recipe's order. So a reorder that changes
    the body changes what the names that it reaches denote only through
    those statements, and needs no comparison of one order with the other.
  - Paint stays on the body that it was put on, and on that body's copies.
    A paint key states its read, so paint stops at an operation that makes
    a new body, although the name goes on.
- **What makes a second one of something says which one it is**, and does so
  itself, not the first operation that reads it.
  - A placement, a mirror and an instance mark every name of the copy with
    the id of their own node. So the mark holds when the source is
    re-pointed. The current means is one segment, `OfPart(of)`
    (`names::PlacedPart`), which the instance writes on each name of its
    part's product as it comes in, a piece's of an assembled product too.
    The segment says that what stands under it is a part's, so whose a name
    is can be read off the name alone, with the instance deleted too.
    Within an instance's mark the ids are the part's, and nothing reads them
    as this document's: a part and its host can mint one id. A part that
    holds a part has the inner mark under the outer one. A name that leaves
    a mark out is asked of the body's table (`names::left_out`): where the
    marks are all that it lacks, the refusal says so and offers the name that
    has them, if one does. It is taken for this document's own where the
    document minted every id that this would read as the part's.
  - A family's names carry `Member { at, of }`, keyed by the ids of its
    index variables, where the family is read whole or an operation carries
    an entity on from a member (REFERENCES DM3).
    A list's entry reads members, and leaves them out, by the same index
    values. An entry's key may be shorter than the family's: it is then a
    prefix, outermost index first, and names every member under it
    (`Spell`, `operand.rs`). The names carry each member's whole `at`
    however the entry was written.
  - An assemble (`⊔`) keeps its members apart, so which piece an entity is
    in is a fact about the result. It marks a piece by an id that the member
    gets when it is listed. Re-pointing the member keeps the id.
- **One name on two cells is told apart by what the cells are. What that
  leaves is a tie, and says so** (NS4). One made thing can reach a body twice with no copy made: a
  plate cut in two ways, and the two united.
  - Where the two glue, they are one entity with one name. A cell that covers
    a face and a piece of that same face is the face, as at a union. A cell
    that lies in both is the piece, as at an intersection.
  - Where they lie apart, they are pieces of it, told by the walls on their
    rims (N2). What a split makes or divides says which half it is in. A body
    that holds an entity both as a draft moved it and as it was says which.

  *Not yet:*
  - A union, an intersect, an assemble and a cut's tools wrap what they
    keep in `From { read, of }`, keyed by the variable that each read, so a
    name tells the entity's way through them. In a cut the seat decides who
    is wrapped, never the read: `xs[1] − xs[0]` reads one variable in both.
    A cut of a `⊔` keys what it mints by the piece's read, since one wall of
    one tool can stand on several pieces. The work is
    `work/refs/a-union-renames-what-its-members-hold-when-one-is-re-pointed.md`.
  - Over a copy of a part that is an assembly, what a cut makes is keyed by
    the part's read of the piece, and so is every name of an intersect, with
    no mark over it. So a selection past an intersect goes over to the other
    copy without a word when the intersect is re-pointed
    (`work/refs/a-boolean-over-a-copy-of-an-assembled-part-spells-the-parts-read.md`).
  - A placement and a mirror mark nothing: their copies hold the source's
    names as it spells them
    (`work/refs/a-union-renames-what-its-members-hold-when-one-is-re-pointed.md`).
  - A member read alone answers without `Member`, so an operation put
    between it and its reader renames what the reader selected
    (`work/refs/a-selection-on-a-member-read-alone-breaks-when-a-cut-goes-in-before-its-reader.md`).

**N1, the profile pieces: authored things are named by minted ids.**
What the author made is named by the id it was minted with. A position
would rename everything after an insertion.

- **The id.** Every step of a profile, every node, every section of a
  loft and every character of a text gets an id from the document's mint
  chain when it is authored, never at a rebuild. The chain is a digest that each minting edit
  extends by that edit's bytes. An id is its place in the mint log and
  64 bits of the digest.
  - One sequence of edits mints the same ids (D9), and two branches of
    one document mint different ones. So a name carried across branches
    denotes nothing there, rather than something else.
  - Ids order as they were minted, are unique in the document and are
    never reused. The log keeps every one, deleted things' included.
  - A name may spell only a step the document has minted. The doors that
    write a name refuse any other, and loading checks the log itself.
- **An imported cell** is named by the entity of the file that states it,
  under an id minted by the edit that put the file in the document. So one
  number in two files is two names. An edit that replaces the file states
  which cells keep the name of an old one, as an edit of a program states
  which steps keep an old id (DESIGN `[import.revision]`). *Not yet*
  (`work/export/a-document-cannot-hold-an-imported-body.md`).
- **The address.** An author reaches a step's id by an address: its
  index in its loop, and the program's shape up to it, values erased. A
  value edit leaves an address valid, and a reshape before it refuses
  it. Only the prefix is checked, so an address read against another
  loop of the same shape binds without error. Across a `SetProgram`,
  hold the `StepId`.
- **The role.** Each verb draws its pieces from a fixed list of roles:

  | The step | Its roles |
  |---|---|
  | a verb that draws one segment, the close included | `Leg` |
  | a verb that only binds a point, direction or junction | none |
  | a fillet | `RunIn`, the run into it where no leg draws that run; `Arc` |
  | the fused fillet verbs | the same, and `RunOut` where the arrival is an arc; an arc they author is a run |
  | `circle_split` with `n` pieces | `Piece(k)`, from vertex `k`, at `phase + 2πk/n`, to `k + 1` |
  | `circle` | `Piece(0)`, `Piece(1)`: the split with `n = 2`, phase 0 |
  | `ellipse` | `Piece(0)`: one turn, from the end of its first semi-axis |
  | `rectangle` | `Piece(0)` to `Piece(3)`: bottom, right, top, left |

  A fillet trims the legs it meets and takes none of their segments, so
  inserting one renames neither. A `circle_split`'s phase is a value, so
  moving it moves every piece and renames none.

  A piece, and any refusal about it, belongs to the step that authored
  it: a fillet's run and arc to the fillet, whichever later step
  resolves the corner. So the edges a step drew are the pieces it owns,
  and a segment is named by the step that draws it.
- **One namer: the walk's schedule.** For a loop drawn in steps, a walk of
  the written steps, with no values, decides the pieces, their owners and
  their order. The
  replay only computes the geometry of the pieces it is handed, or finds
  one not drawn. So the two agree by construction.
- **The locator.** `ProfileEdgeRef::Piece { step, role, member }` is a
  piece, with `member` the indices of the blocks around the step, empty
  outside any. `ProfileVertexRef` is the vertex where a piece starts. A
  section that a kernel door builds, a tube's circle or bore, has no
  authored step and is named by its place in that node's construction
  (`Section`).
- **A letter's outline** is drawn by a text, which is one step
  (`LoopEntry::Text`), and how many outlines there are is the string's and
  the font's to say. So an outline is named by the step and a `LetterRef`:
  the ids of the characters that it is of, which glyph of theirs it is in
  (an accent can be a glyph of its own), and which contour of that glyph.
  Its side is named by the font's first segment in it, since segments in
  one line are one side. These are `ProfileEdgeRef::Letter`,
  `ProfileVertexRef::Letter` and, for the region inside, `RegionRef::Letter`.
  - An edit of the string renames nothing of a letter that keeps its
    characters, wherever the letter moves to. A character keeps its id
    while the string's beginning or end does, or where the edit says so
    (`TextDecl`). A string written in place in the sketch keeps them as one
    in a variable does, while the step that reads it is kept.
  - A font's rules can draw a letter another way beside another neighbour,
    as with a dot or a joined form. The letter keeps its characters, so an
    edit of the neighbour renames nothing, and the letter's names then say
    the outlines and the sides with those numbers in the new glyph. Where
    the new glyph has none of that number, the name resolves `Vanished`.
    Where the font draws the two characters as one glyph, that glyph is
    named by both, and the names of the letter alone resolve `Vanished`.
  - No document says without the font which outlines a text draws. So no
    edit of a string or a font takes a name from the document, and a name
    of a letter that is not drawn resolves `Vanished`.
  - Another font draws other outlines. A name then says the outline and the
    side with those numbers, where the new font has them.
- **What cannot move it.** A value edit; a change in which loop is outer
  or which way one runs; a parameter passing through values that do not
  replay; a `SetProgram` or a pin update that keeps the step.
- **Undrawn pieces vanish rather than alias.** A piece the current
  values do not draw, as a run a fillet uses up, resolves `Vanished`
  until they draw it again, and nothing else ever takes its name. A step
  that is dropped takes its id with it for good.
- **The canonical numbering is not a name.** It is only the order the
  emitters iterate in. The naming anchor (`eval/anchor.rs`) pairs each
  canonical segment with the piece that drew it.

**N1, a face's own loop.** A profile drawn on a face may hold one of that
face's loops (DESIGN `[variables.kinds]`). It is read and not drawn: its
author wrote one thing, the loop, and the body says what is in it.

- **What is swept from a face's loop is named by the edges of the face.** A
  wall is named by the edge that it came from, and a corner by the two edges
  that it lies between, in the order of the face's walk. Each is said with
  the id of the loop's one written step.
- **The edge is cited as itself, however much is left of it**, so a cut that
  shortens it renames nothing. A wall says which stretch it has only where
  the face holds more of that edge, a longer edge that took some of it in
  included. Today a stretch is said by its two ends (N2). A corner never
  says one.
- **Without the body, the text answers what it knows**: that the step is
  there, and that its pieces are edges of the face. So an edit that keeps
  the step takes nothing from it, and one that drops it says at once whose
  selections went.

*Not yet:* no profile holds such a loop
(`work/faceloop/a-profile-on-a-face-holds-that-faces-outline-or-a-hole.md`).

**What each sweep builds:**

- **Swept walls over a run.** Extrude and revolve build one wall per run
  of pieces on one carrier (`crates/sweep/README.md`, "Walls"), and its
  name holds the run, in authored order; so do its rims and a partial
  revolve's meridians and axis edge. Nothing is named inside a run,
  since nothing is there. A run is not a `Merged`, but N3's covers and
  offers read both as sets of constituents, so a selection made before a
  station was inserted is offered the run's wall.
- **The caps of a region.** A profile holds one region or several
  (`crates/profile/README.md`, V3), and each sweeps a cap at each end.
  `Cap(end, region)` and `RevolveCap(end, region)` hold the region, by
  the id and the member of the step that opens its outer loop
  (`RegionRef`), or by the letter's outline, where a text draws it. A
  tube's section is one region, `Section`. A cap holds
  its region even where the profile has only one, because NS3 lets no
  name read how many siblings there are. So:
  - **A cap is there while its loop opens a region**, which is while an
    even number of the profile's other loops contain it. Any edit that
    makes that number odd takes the cap, a value edit included: a loop
    drawn or moved round this one, this one moved into another, or the
    hole that an island stands in deleted. The loop bounds a hole then.
    The old name resolves `Vanished`, and nothing else takes it. An edit
    that makes the number even again brings the cap back by the same name.
  - The cap is named by the step that opens its loop. If another step comes
    to open it, because the first was replaced or one was inserted before
    it, the cap is named by the new step and the old name vanishes.
  - No other edit renames it. Drawing another region, or a hole or an
    island in this one, does not, nor does writing the loops in another
    order, nor moving a region past another.
- **Loft walls.** A wall holds a (section id, locator) pair for each
  section it spans, and so do the seams between walls. A wall's locator
  is a piece, or the point where the wall comes to one there: a vertex,
  or a place part way along a piece. The ids tell apart two walls drawn by the same steps, and leave every section's
  names alone when another is inserted or reordered. A section is not
  keyed by its station's reads, since retyping a value mints a new
  variable. If a value edit changes which pieces pair, the old name
  vanishes rather than following the position.
- **Loft struts.** A wall runs from one strut of the loft's match to the
  next, and so does its rim in each section. Where both struts are at
  vertices of every section the part lies on, its pieces name it alone,
  and the seam there is the pair of vertices. Where one ends part way along
  a side, several parts can lie on one tuple of pieces, so **a part states
  both of the struts it lies between** (`Between`, on a wall, a rim or an
  interior section's edge), as a piece of an edge states both its ends
  (N2). What is *at* such a strut, a seam or a vertex, states that one
  (`AtStrut`, `AtFacing`). An end is a vertex that the pieces say, or a
  strut:
  - A listed strut is said by its minted id (`StrutId`).
  - A wrapped loft lists none, so what the author drew stands there: a
    section's id and the piece whose direction the strut is at. That is a
    straight side, an arc at its start or its end as drawn, or a vertex
    part way along a straight run that is carried to a parallel one. Where
    several pieces of a section face so, its straight side names the strut,
    or else the arc that starts there, or else the one that ends. Where
    several sections have one, the section of the least id does.
- **What an edit renames in a loft.** Both ends are stated because a part
  named by its first alone would keep its name when another strut came
  between, or passed it, and the name would then be of another part (the
  scope rule above).
  - Sliding a strut or turning a side renames nothing while the struts stay
    in one order round every section, and neither does the order of a list
    of struts.
  - A strut added, dropped, or moved past another renames the parts on both
    sides of where it was and is. The rest keep their names. A part that is
    divided, or that grows, does not keep its own.
  - Listing the sections in another order never changes what names a strut.
    A wall holds its sections in the loft's order, so a wall between two
    sections that are no longer next to each other goes, and one between
    two that change places is another name.
  - A reference to a name that went is refused, and is not bound to what is
    there now.
- **A loft's edge that turns.** Where a seam or a rim ends because its
  faces turn from convex to concave there (DESIGN
  `[topology.conventions]`), the vertex is the edge's name and the way it
  turns, `Turn(Convex)` or `Turn(Concave)`: a seam's from the first
  section on, a rim's as its loop is walked. Its pieces are pieces of the
  edge, named by their ends (N2). So neither says how many turns there
  are, and a turn that slides along the edge renames nothing. A seam that
  does not turn keeps its name, and a reference to it fails once it does,
  with both pieces offered (N5). Two turns the same way along one edge
  tie.
- **A loft's sub-arc pieces** add `SubArc(q)` and `SubArcJoint(q)` to
  the whole's name, and an edit that changes a sub-arc count renumbers
  them.
- **A pattern that names a loft entity's whole matches its pieces.** A
  piece is a part of the same thing, so a pattern may leave out which piece
  a name is, at any depth of the name and whatever follows the piece: a
  pattern of a wall matches its pieces, and one of a wall's fragments the
  fragments of its pieces.
  - A pattern of a seam, or of a set of flush edges, finds each stretch of it,
    since a name says its stretch wherever the line is shared (N2).
  - `SubArc` and `Between` say a piece today (`RoleSeg::is_piece`). A joint,
    a strut's end and a turn are other things, so a pattern of the whole
    matches none of them.
  - Any choice of what is left out will do. So a pattern of the sub-arc
    pieces finds them between two struts as well.
  - A pattern cannot ask for the walls that nothing divides.
  - *Not yet:* the pieces of an edge that ends where it turns are not
    matched, since `Fragment` is also what tells a divided thing from a
    whole one
    (`work/refs/a-pattern-of-a-loft-edge-misses-its-pieces-where-it-turns.md`).
- **Path sweep legs.** Extrude's names, each composed with the leg it is
  on (`Leg(k)`, `LegJoint(k)`). Legs count as the sweep reads the path,
  a sharp corner being a leg of its own, so filleting a corner renumbers
  nothing. Adding or removing a leg renumbers those after it. Legs built
  as one, and a plane wall running on across a joint, take the first
  leg's name.
- **Screw sweeps.** Extrude's names. A segment of the section draws one
  wall however many turns there are, so no name holds a turn, and every
  name survives an edit of the climb, the hand, the turns or the axis.
  The end cap is the one that the axis leaves through, whichever the
  hand. A loop of one segment is built as two walls, which add
  `SubArc(q)` and `SubArcJoint(1)` to the whole's name whatever the
  numbers. What no name tells apart is one turn from another, or a place
  along a wall. An outline's last end is its first corner one turn on,
  and the edge there is named by the first corner.

**N1, the revolve poles.** `Pole(v)` is the one body vertex that a
profile vertex on the axis revolves to. A partial revolve keeps the axis
run, so every vertex of the run is a pole. A full revolve deletes it,
and a plane wall meeting the axis is a whole disc with no vertex at its
centre, so there only the tips that a cone or curved wall ends on have
one. The sweep answers `None` for the rest, and `check_total` proves
that nothing live went unnamed.

## N2 — Pieces of one thing are told apart by covariant predicates

When one source yields several pieces, `Fragment(Qualifier)` follows the
name of the source. What tells pieces apart depends on what was cut, and
equal qualifiers tie (N4). Nothing breaks a tie by an order.

**What a name cites bare, its entity has alone: no other entity of its
kind in the body holds or lies along any part of it. Where another does,
each name says which stretch is its own.** So when an edit divides a thing
and its parts still share something that its name cites, none of them has
that name, and a selection of it says so (N1). Whether a thing is shared is
read off the finished body, and never off the other names, since one name
can cite a part of what another cites whole. Today a stretch is said by the
names of its two end vertices.

- It holds for a wall in `Borders`, an edge in `Keeps`, a seam, and a set
  of flush edges. Two walls are the same wall where they hold a member face
  in common: `Merged` of two tools' walls, and the wall of one of the two.
- Whether another edge has a part of the thing is asked of what the name
  cites. A seam is cited by its two walls, so an edge with the same two walls
  beside it lies along it, however that edge is named. A member's edge is
  cited itself, so only an edge that runs along that same edge has a part of
  it. A member's whole edge therefore has its name to itself, though another
  edge has the same two walls beside it, or begins where it ends.
- A thing that is only trimmed keeps its name while it has what the name
  cites to itself. Where it shares that, moving an end of its stretch
  renames it, as it does a piece of an edge.

*Not yet:* today a wall in `Borders` and an edge in `Keeps` are cited alike
whether they are shared or not
(`work/borders/a-divided-face-or-edge-leaves-its-name-on-one-piece.md`).

**Faces.**

| Pieces of | Qualifier |
|---|---|
| a face, at a boolean | `Borders`: the walls that divide it here, each cited by its parent, and with the piece's stretches where another piece shares it |
| a face, within one half of a split | `Keeps`: which of the parent's boundary edges each holds a stretch of, and which stretches where another piece holds one too |
| the tool plane, or a merged face that holds it, in one half (a split's section faces) | none if there is one; otherwise `Borders`, since a plane has no edges to keep |

A wall is cited only where it divides. An *obstacle* is a connected part
of the parent that no piece holds, connected through its closure, and it
divides when it borders two or more pieces. So a notch in one piece is
not cited, and nothing in a name lies beyond its own boundary. A face of a
cut's tool lost what uniting the tool's parts took of it
(`[topo.cut-material]`) as much as what the cut left out, so the two are one
obstacle where they touch.

*Not yet:* where an earlier cut divides a piece, and its parts meet
different walls of the cut that told it, the part that meets the walls of
the whole keeps its name, and a selection of the piece resolves to that
part in silence. The walls differ where the cut has several, and where
another cut made part of the one
(`work/borders/a-piece-of-a-face-that-is-divided-upstream-keeps-its-name-on-one-part.md`).

A piece that crosses to the other half when a split's plane moves leaves
one variable's table for the other's. It is not renamed, and N5 reads
the flip off the split's recorded classification.

**Edges.** A piece is named on its parent's *line*, the edge's name with
every piece qualifier removed at every depth, and told apart by `Ends`,
the names of its two end vertices. This covers a lone piece too, so no
name says how many siblings it has, and a cut made elsewhere on the edge
shows in none. A section line's several chords in one face are the same
case.

**Vertices** are named before edge pieces, and cite edges by their
lines.

- **An operand's vertex keeps its name**, wherever the other operand
  meets it, and where several members have a vertex there it is the
  `Merged` of them. So it is where one operand holds several vertices at a
  point and the result one: two parts of a tool that touch at a corner. The
  set is a corner of its own, whatever else the result holds of either. Where
  a corner of the other operand is there too, the vertex is named for one
  operand's alone.
- **Where one face meets one line, it is a `Crossing`** with its
  *sense*: where the crossed edge lies, on each side, against the closed
  body the face belongs to (`Enters`, `Leaves`, `Outside`, `Inside`). A
  side lying on the face counts as inside. The split's `CrossingVertex`
  says the same against its half, and **reads it at the vertex**: where the
  half holds one point as several vertices, each reads its own part of the
  material. So a bore's rim that the plane touches enters the half at one
  cusp and leaves it at the other. A boolean reads the crossed edge whole,
  against the other operand's body, so at the same touch its two vertices
  say one thing and tie. A blend's `BandCross` says it against the stretch
  that its band takes from the line.
- **Where two or more lines meet, it is an `EdgeCrossing`** over all of
  them, each with its sense. Edges flush on one line are one line, their
  `Merged` set. At a union, a seam through the vertex is a line where
  its faces bound none of those edges. So is a seam along which a cut
  united its tool's parts (`[topo.cut-material]`). A seam between two faces of
  one operand that runs along edges of that operand is those edges' line. A
  face that bounds no line there is not cited.
- **A direction is read, never chosen.** One edge is read as its body
  stores it. A line of several things may hold them running opposite
  ways, so its transversal crossing says which of them run inward
  (`Through { entering }`).
- **A union reads a member edge's sense from the pairwise judgements**,
  a side being inside when any judgement says so. A side that none
  classed refuses. A seam's is read off which of its pieces survives.
- **An operand's corner that the result holds as several vertices** is a
  fragment of it: `Borders` at a boolean, `Keeps` at a split. A line that a
  face was parted along divides the corners that it ends at, whichever face
  it runs in.

**Flush edges at a union.** An edge is named for the member edges it
lies on, read off the finished body, so it is the same in every member
order:

- **Within one member edge**: a piece of it. *Within* means along its
  carrier, with both its faces holding that edge's two faces. An edge
  whose member face was glued away is a seam instead.
- **Within several that run flush, or along several that together cover
  it**: `Merged` of them. No member is chosen over another.
- **Along member edges for part and a seam for the rest**: named from
  its two faces, as a seam is.
- *Not yet*: an edge on a spline that runs along several member edges is
  named from its two faces too, and the vertices at its ends as seams
  meeting
  (`work/splice/a-unions-flush-reading-cannot-follow-a-nurbs-carrier.md`).

A member edge that such a set lists keeps its own name, qualified by its
ends, for any stretch outside the set: they are different cells. The set
then states its ends too, since the two share that edge.

**An edge between two distinct faces of one operand, along no edge that they
share, is named from its two faces, as a seam is**, whatever the operation.
At a union the other operand filled the gap between the two and was
consumed. A lump whose parts touch along a line holds two edges there and
shares neither, so where it is cut from a slab, the walls left on either side
of the line meet in such an edge. Nothing in the names asks why an edge lies
past the end of the one that its faces share: that the body is right is the
kernel's to say.

**A cut that united its tool's parts** (`[topo.cut-material]`) reads each
edge it keeps of the united tool by the same rule, over the parts' edges
(`tool_edges.rs`). A stretch within one part's edge is a piece of it, a
stretch along several that cover it is their `Merged` set, and any other is
the seam of its two faces. So one edge of the united tool can leave pieces
of both kinds in the cut. A part's edge that the union took is no edge to
lie on, though its two faces meet along it still in the part. *Not yet*: on
a spline, where more than one of the parts' edges may be the one, the cut
refuses its names
(`work/splice/a-unions-flush-reading-cannot-follow-a-nurbs-carrier.md`).

**An edge made by a closing join** is read the same way in every other
operation. A subtract reads it along the carrier, and off the join's
record on a spline, which places no point. A split, a shell and a blend
read it off that record (`join_names.rs`), each saying only
which input edge a covered edge is the image of. A whole edge keeps its
name, a part is a piece, and several are their `Merged` set. An edge
that a split leaves in its plane is an operand edge's, for any stretch,
only where both its faces descend from that edge's two faces. Otherwise the
cut drew that stretch, and `Keeps` does not count it. Drawn for all its
length, the edge is a chord of the face it crosses. Drawn for part, it is
named from its two faces, as a seam is. A blend's join that takes an end
arc, a mitre or a slit refuses, since they are the image of no edge.

**A cavity's edge that the shell parted anew** is named the same way. An
inset can carry a round wall's seam, or a ruling between two of its faces,
into a hole, or off one (`crates/geom-brep/README.md`, O4). The twin of the
seam is then in pieces, each a piece of the seam's `Inner` name by its ends,
or one edge that is several twins, their `Merged` set. A corner that only
the cavity has is the `Crossing` of the seam's twin and the hole wall's, or,
where the seam ends on an edge inside its own wall, as the circle that two
lengths of one rod meet at is, the twin of the wall's next face. Its sense is
the seam's against what lies beyond: it enters where it ends there, and leaves
where it starts. A name of an opening's rim that is made of the cavity's edges
is made of these names.

**A boolean's face is named for the operand faces whose area it holds**,
read off the finished body. A member face lying under another's coplanar
one is held by the face over both. One is that face, several are their
`Merged` set, and where several finished faces hold area of one, each
takes `Borders`, unless it meets no divider, where what it holds already
tells it apart. This is one rule for the union, the intersect and the
subtract. **What the name says is defined by the finished body and the
members.** A record that the fold kept may supply it and never decide
it: what is read from one is the same whichever member came first. So
every member order names alike, and an edit renames only the faces whose
own holdings or walls changed.

*Not yet*: a piece can still miss a wall, or cite one too many, silently,
and mostly in some member orders only. It happens

- on a carrier that is no plane, and at a corner held as several vertices.
  There lost regions are one obstacle by the edges and vertices that the
  fold's steps left in common, and not, as on a plane, by whether the
  regions themselves meet
  (`work/borders/off-a-plane-lost-regions-are-linked-by-the-cells-they-share.md`);
- where a piece's edge lies along one operand's *curved* rim and the region
  lost across it was the other operand's, so that no step saw the two side by
  side. On straight edges the kernel says which edges share a line, and the
  wall is found
  (`work/borders/a-wall-along-a-curved-rim-is-missed-from-the-other-operands-side.md`);
- where tops a fraction of ε apart stand under a leaning wall, since the
  finished body itself then differs by member order
  (`work/partorder/near-coplanar-tops-under-a-shallow-wall-refuse-their-names-in-some-orders.md`).

**A conventional vertex.** A closed edge needs a vertex somewhere, and
where is the kernel's convention (`crates/topo/README.md`, maximal
edges). So it is named for its edge alone, `ConventionalVertex(edge)`,
and nothing may depend on it: `Ends` skips it, no name cites it, no
listing or selector hands it out, and a pick on it resolves to the edge.
A later cut through that point names what a cut a hair away would. A
construction's own seam vertex (`MeridianVertex`) is not one, and keeps
its name.

**Verdicts and ties.** Each discriminator is a recorded verdict, so a
fragment's identity changes only at a recorded flip.

- **An in-band margin refuses** (`Escalated`), never a silent pick. A
  tolerance that forms no band at all refuses `Band`, with the band's
  own diagnostic.
- **Where nothing covariant discriminates, the table records a tie.**
  Naming one succeeds, and referencing it by the name alone is
  `Ambiguous`. Ties propagate downstream. A filter is asked of each place,
  and each that matches is a pick of its own (`docs/SELECT-DESIGN.md` §2).
- **A name that fits several places is a tie, however many of them the body
  still has.** It is asked of the things that the name cites, as they were
  made, so neither a later cut nor the order of the steps has a part in it.
  - What is left of a trimmed face or a shortened edge is part of what was
    picked, and keeps its name (N1). One corner is no part of another.
  - It ends where the reference itself says which place it means: by its
    witness (below), or by a read of one half of a split, since the half
    holds the place.
  - *Not yet:* a tie is asked of the finished body, so a corner whose twin
    was cut away resolves, and its selection can move to the twin in silence
    (`work/borders/a-selected-corner-jumps-to-its-twin-when-a-cut-changes-sides.md`).
- **Which place of a tie a reference means is what the person was shown**
  when they picked it. The reference keeps that beside the name, as a
  *witness*: a point of the place, and the values that the things the name
  cites were built from. It means the place that this one becomes as those
  values go to today's, and refuses where that is not proved. It never
  moves to another place.
  - The way is a sketch's (DESIGN `[sketches.drawing]`): today a straight
    line, for every value at once. A value is kept by the slot that read
    it, since typing a number in a slot makes a new variable.
  - Between the two ends a place is followed as the point where its
    surfaces cross or, at a touch, where one is nearest the other. Whether
    they touch there, and how far they reach, is judged at the ends.
  - Only an act of a person or a script writes it: a pick, or a `Rebind`.
    A candidate's number is never kept, since it is storage order and
    nothing the author wrote.
  - A bare tied name is `Ambiguous`. A feature that tells the places apart
    settles the tie too.
  - *Not yet:* a reference keeps a name alone
    (`work/borders/a-corner-whose-twin-was-cut-away-has-no-short-way-to-be-selected.md`).

## N3 — A merge retires its constituents, and says so

A merged face is `Merged(sorted, flat set)`, whatever made the merge,
declared or not. Its constituents are never themselves merged faces, a
nested one being an emission bug that refuses, and a set of one is that
one.

- **It covers its constituents.** A reference to one fails with the
  merged face offered, and when an edit removes the coincidence the
  merged name vanishes with its constituents offered.
- **A split's sections may be constituents.** The plane is a parent like
  a face, cited once however many sections joined.
- **A seam's side is the parent as this operation's own table names
  it**, a merged face's whole set, and never a retired constituent. So a
  seam along a merged face is named the same wherever the cut crosses
  it. Which operand a side came from is in the side's own name. Where the
  merged face is divided, the seam's pieces can lie along different
  constituents. They share a line all the same, and state their ends (N2).
  *Not yet:* where an earlier operation divided a wall, one piece can keep the
  whole seam's name, in silence
  (`work/borders/a-piece-of-a-face-that-is-divided-upstream-keeps-its-name-on-one-part.md`).
- **Merges change only at a re-evaluation.** Nothing rebinds itself. A
  coincidence glues at the current values whether or not it was
  intended, and the lint reports one the document does not establish
  (DESIGN `[coincidence.door]`).

## N4 — The table is eager, total, and rides the memo

Every operation names every boundary entity of every body it outputs,
from birth data alone. The table is read both ways, one per output
variable, and travels with the geometry on a memo hit. An unnamed live
entity refuses, and so do two names on one entity, one name on two, and
a name of the wrong kind. The kernel never sees a `StableName`, and the
GUI never sees an arena key.

**A tie's candidates keep their identity.** The node that mints a tie
numbers its candidates, and a row that narrows to one, as in the split
half holding it, keeps that number. An operation that leaves one candidate
leaves it tied, and a reference to it says that the others were removed (N2).
The number is not part of the name, and reaches no digest.

**The table also keeps what is left of an edge that was shortened.** An
operation that continues a body knows what it made of each edge
(`EdgeDescent`), and its table keeps, for each edge whose name is no row
any more, the edges that are stretches of it (`NameTable::denotes`). An
edge's name denotes the one that is left. It denotes none where several
are, or where one of them runs on past the edge.

- It holds for an edge that is itself a piece, by every operation after
  the one that made the piece. An operation put in before that one gives
  the piece other ends, and so another name.
- The record is descent and never a match: the pieces that are left on an
  edge's line cannot say which of them a piece that is gone became.
- **Nothing stands in for the record.** An answer comes from it, or there
  is none. The edge's line is empty where a blend named what is left anew
  (`BandCut`), and it shows one row of an edge that is in two stretches
  where a longer edge holds the other or a blend named it. So the line
  says what to offer, and never what a name denotes.
- **The record says what became of every stretch, or it answers nothing.**
  A stretch is here, under whatever name; or it was removed, or is whole in
  another body, as in a split's other half; or nothing follows it, as one
  that a split's plane divides. One of the last kind leaves the edge
  without an answer, since the stretches that are left are then not all
  of them.
- The record holds only what an operation changed. An edge that it leaves
  whole has no entry, and is found by its name.
- Every table that is made from another takes the record over with the
  rows (`NameTable::made_from`): a copy's, a mirror's, a draft's, a
  split's, an assembly's, a piece's and a family member's.
- *Not yet:* a union and an intersect follow no stretch through their fold,
  so past one a shortened edge refuses, and what is left of it is offered
  (`work/refs/a-shortened-edge-loses-its-selection-past-a-union-or-an-intersect.md`).
- *Not yet:* a name that cites an edge cites the piece, so the band of a
  fillet is renamed when its edge is shortened upstream
  (`work/refs/a-blends-band-is-renamed-when-its-edge-is-shortened-upstream.md`).

**The row is a shared handle** (`NameRef`). A downstream name embeds its
operand's row instead of copying the descent below it, and one that
passes on is the operand's row. A finished table
is also stamped with its own order, a cache that lets two names compare
without walking them. It reproduces the structural order, so no output
depends on it; `NameTable::seal_order` asserts that where it stamps, and
the root `clippy.toml` says why that makes the interior mutability
sound.

## N5 — Resolution fails typed

A reference is sited at a read and names a cell of that read's table, so
either can fail. In order:

| `ResolveError` | Meaning | Repair |
|---|---|---|
| `ReadGone` | the document has no such read | re-site or remove the reference; `Rebind` never moves a read |
| `NodeGone` | the minting node is gone | `Rebind` |
| `Ambiguous` | the name is a tie | pick the place, `Rebind`, or a discriminator |
| `Vanished` | the name denotes nothing in the table: it is no row, and no one edge is what is left of it (N4) | `Rebind` |

A read that is no body output, such as a scalar, is no question, and the
door refuses it.

**A reference that picks out a hole by one of its edges asks which hole, and
not which edge.** It resolves while something is left of the edge and all of
it lies in one hole of the face: in one stretch or several, or as part of a
longer edge that it was joined into. It refuses where nothing is left, where
the stretches lie in different loops, and where the table cannot say what
became of every stretch (N4). *Not yet:* it is built with the loop that
asks it
(`work/faceloop/a-profile-on-a-face-holds-that-faces-outline-or-a-hole.md`).

**`Vanished` says why, as far as the evidence goes.** Every node records
its verdicts, each as a *choice* (another sign would build or name
something else) or a *check* (it can only refuse). A flip is the first
choice that two runs of a node take differently along one recorded path.
A check is never a cause.

**The ladder** puts causes before effects, and what decided the name
before what only fed it:

1. evidence on the reference's own path, which is the nodes the name
   mentions, the node defining the read it is sited at, and the
   operations between them that passed the name on:
   `PredicateFlip`, `StructuralParam`, `RecipeEdit`, `IndexCount`;
2. `Cascade`: a name inside this one vanished first;
3. `BorderDelta`: a face piece's walls changed, against the nearest
   current piece of its parent, declining where two are equally near;
4. `Upstream`: evidence at an ancestor of the operation that decided the
   name, in the last good document or this one. That is the one it went
   at, where operations passed it on, and otherwise the minting node;
5. `Parted`: two runs part where a query handed on different candidates.
   This proves where they stopped being comparable, not why;
6. `GroupResized { was, now, cutters }`: the group a fragment's parent
   was divided into changed in number, with the seams that only one run
   spells;
7. `cause_not_in_evidence`: the minting node, as a site and not as a
   claim that an edit happened.

**The group-size rung** reads the group the emitter itself recorded
(`FragmentGroups`), by the emitter's own descent, and never one rebuilt
from names. It counts every entity descended from the parent, however it
is spelled. Its cutters are the seams each run spells on the parent, not
a claim about which divided it, and where the tables cannot say, it says
why. The details are `resolve::group_resized`'s and
`resolve::group_cutters`'s.

**A cited line** is not a row, since no table publishes an edge with its
qualifiers removed. It is read as every row of the table lying on it,
and is present while any does. A union reads one as its least member row
on it. The offers for an edge, or a piece of one, that denotes nothing are the
pieces of its line.

**Offers, tombstones and repair.** A failure carries offers (a
fragment's undivided parent, a merge's constituents) and the last good
entry as a `Tombstone` for drawing a ghost. A tool holds a name and its
tombstone, never a key. The only repair is `DocEdit::Rebind { body,
from, to }`, a recorded edit: with a body it rewrites that body's
selections, and without one the names no selection holds. Nothing
rebinds automatically.

## N6 — A cell's construction is read from the document

A recorded cell is named by the read it entered the deciding operation
through, and its name there. The coincidence door reads its carrier at
that name from the symbolic evaluation (DESIGN `[coincidence.door]`). A
placement adds no segment to the name, so it is the read that says where
the cell was placed. The kernel carries no recipe provenance.

## N7 — Where topology can change

Exhaustively: a structural parameter changed; a recorded predicate
flipped, N2's discriminators included; the recipe was edited, which
stable node ids confine to the paths through the edited node. Anywhere
else a replay is identical, arena keys included.

## Open

- A failure says that the name broke, and not that the edit left the
  design's family. No membership predicate exists.
