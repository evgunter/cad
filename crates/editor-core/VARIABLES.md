# Variables (VARIABLES-DESIGN VR1–VR9)

How a document variable is represented and stored. What a variable is
(its kinds, free and defined, poses, the constants a formula may hold)
is DESIGN `[variables]`. Every kind shares this representation; only the
payloads differ.

**VR1 — Identity is minted.** A variable is a `VarId`, minted from the
document's chain beside node and step ids: a function of the edit
sequence, never reused, never positional. Every reader, coincidence
token, content key and symbol carries the id, so nothing that identifies
a variable is text.

**VR2 — A name is separate, optional and unique.** It is held beside the
variable, resolved only by the formula text door and written only when a
formula is printed, so changing it recomputes nothing. It must resolve
and be unique because a formula reads it, where a node's label is never
resolved.

- The kernel mints no name and the GUI proposes none: a person types one
  when a value is first shared, and a caller gives one when it declares.
- **An unnamed variable has exactly one reader**, an operation's output
  apart, which its operation already identifies. The reader is a slot or
  a definition, and the variable reads as its value and that reader ("5
  mm, the depth of Extrude "base plate""), or as a hex tag in
  diagnostics, as a node does. A placement's own mate sides are part of
  its reading of its source, so they are no second reader.
- An output reads as its operation and port, with a name optional.
- A table of threads and a thread's size each keep a name while they stand,
  since a formula reads a size by it (`screw.pitch`) and neither is a value
  that a slot could show. A declaration without one, and an edit that clears
  one, refuse.

**VR3 — A variable is a kind and a definition**, `Var { kind, def }`.

- The kind is fixed at minting: a new kind is a new variable.
- `def` is `Free { value, unit, distribution }`, `Defined(Expr)`,
  `Sketched { profile, drawn, unit, held }`, or a read or construction:
  `Output { node, port }`, `Select { body, names }`, `Source(body)`, a
  `Pose`, a `Pick`, an `Index`. A `Count` holds an exact integer, and may
  be a binder's index. A `Text(string)` and a
  `Font(reader, file)` are free too (DESIGN `[variables.text]`):
  - a text has a minted id for each of its characters, and an edit of it
    keeps the ids of the beginning and the end that the two strings
    share, unless it says which characters are the old ones;
  - a font is spelled by two hashes, its reader's and its file's, so
    canonical bytes and pins hold no file. A saved document has each file
    once beside it, and a store has it once for every version that names
    it. Neither the edit door nor a load asks whether a font reads: that
    is found when something is drawn with it (DESIGN `[recipe.doors]`).
- A sketched number is a `Length`, an `Angle` or a `Scalar` drawn in the
  one profile it names (DESIGN `[sketches]`; `README.md`, W1). Its unit
  gives its kind, and no unit measures a count.
- Two kinds hold threads (DESIGN `[variables.threads]`). `Threads` is a
  table: its rows as they were written, and what they were taken from.
  `Size` is a row of a table by its name, or a diameter and a pitch as two
  `Expr`s; it holds none of a row's lengths.
- A definition may not reach its own variable, refused at the edit door
  and at load, down any chain of sources.
- Only a free variable has a distribution. A defined one's uncertainty
  is its inputs' pushed forward.
- Every kind has families, keyed by index tuples. A binder yields one,
  and no free variable holds one (DESIGN `[repetition]`).

**VR4 — A slot holds a read and nothing else**: one variable's id, or a
list of them where the slot takes several (REFERENCES DM4). A read of a
family carries one `Count` per index (DM3), and a read of a finer pose
carries its role (DESIGN `[variables.poses]`). So a slot showing `w * 2`
holds an anonymous defined variable, one showing `5 mm` an anonymous
free one, and formulas have one home, the definitions.

**A placement's source** is a `Body` variable defined as a read of one
body (a plain body, a member, a pick, another source), and never an
operation's output read directly. It is a variable like any other, so
the rules above decide everything about it:

- a lone placement's source is anonymous and its own, and placements
  share one only by its name, which the person gives when the body is
  placed a second time;
- re-pointing the placements of a body is redefining their source
  (`bracket = F`), one action with the rebinds of what reads the copies;
- whatever reads a source reads its body, so it evaluates after it;
- it adds no name segment, so a mate's side selects the source
  (`bracket.top`).

(Ev chose this on PR 6672 knowing that not all its downsides were
foreseen, and asked that a later reader who finds one push back.)

**VR5 — `Expr` holds no float.** Its leaves are a `VarId`, a length of a
thread's size (`screw.diameter`, `screw.pitch`: the size's `VarId` and which
length), an exact rational, `turn` (one full rotation, so a right angle is
`turn/4`), and `0`, the one constant that takes any dimension, since it is
the same in every unit.

**VR6 — A person writes a `Formula`; the document stores an `Expr`.** A
formula may hold names and written quantities. The edit door resolves
the names and mints an anonymous free variable for each quantity, so `w
+ 5 mm` is stored as `w + v`, with `v` editable, nameable and offerable.

The spelling decides which numbers are values. A written quantity (`90
deg`) is one of a continuous family and becomes a variable; `turn/4` is
the exact constant. A lone number at a slot's root is a typed value too
(`3` a `Count`, `0.5` a `Scalar`, `0 mm` a `Length`). A number inside an
operator tree is a constant, and so is a lone `0`.

**VR7 — An unnamed variable belongs to its reader and goes with it.**

- An edit that would give it a second reader, or clear the name of one
  that has two, refuses until it is named.
- **Deleting a named variable leaves its readers unresolved**, never
  re-pointed, and evaluation refuses at each.
- A named variable may stand unused, and is then reported (the `unused`
  check), never removed. An operation's output is a byproduct unless
  named, so the operation is what is reported.
- **A variable whose definition belongs to a node goes with the node**,
  named or not: a deleted operation's outputs, and the numbers sketched in
  a deleted profile (`README.md`, W1).
- The doors: declare; set value, unit or distribution; define (free to
  defined and back, one identity); sketch, hold, let go and redraw
  (`README.md`, W4); rename; delete; set a slot from a `Formula`.

**VR8 — Coincidence and analysis read ids.** The coincidence door
expands a slot through its definitions to free ids and exact constants:
two slots reading one variable are equal, two typed `5 mm` are distinct,
and a rename moves nothing. A size is a definition like any other: a
written length expands to what it reads, and a row's to that length of that
row, known by the table's id, the row's name and which length. So two sizes
that name M6 of one table are equal, and M6 and M7, whose pitches are one
number, are distinct.

**A variable is an axis of an analysis only if it carries a tolerance**,
a band or a distribution, named or not. Without one it is a constant in
every lane, the symbolic one included. A query that names a variable
itself (`range`, an explicit seed) widens it whatever it carries.

**VR9 — A variable belongs to its document.** Tokens are prefixed by
their part (`ParamScope`). A file holds the variables, the names and the
mint log, and loading checks what no edit of another thing can break
(DESIGN `[recipe.unresolved]`): names unique (VR2), definitions acyclic
and of their kinds (VR3), slots of their kinds, a source's included
(VR4), and one reader for each unnamed variable but an output (VR2).
Whether a body is one or a family is no part of its kind here, since its
definition can change that.

In the façade and in Python, a slot takes a variable, a `Formula` or a
written quantity, which mints an anonymous variable for that call; two
slots share a variable by being passed it. A placement likewise takes a
body or a source. Splitting a part out moves a variable with its
readers, and inlining one carries every variable under a new id.
