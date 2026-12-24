# The problem

**Ev asked for this fork in these words** (2026-12-24), about a change to
how faces and edges are named that is under discussion: "possibly [the
designers] should run first, with an explicit direction to think out of
the box and feel free to propose solutions that are very different from
what the kernel currently does", "to make sure that this is the direction
we want to move in and there's not a better one". Take that literally.
Nothing is released, no document has to be kept, and the present naming
scheme, the document's node kinds and the ratified text about both are all
open. An answer that keeps today's scheme is as welcome, if it is the
best one.

The change under discussion is on PR 10510 and on branches named
`perf/an-operation-costs-what-it-changes`, `perf/probe-insertion` and
`analysis/design-fork/perf-chain`. **Please do not read those before you
have reported**: you will be shown it in the next round, and your first
report is worth most if it is your own. Read `main` alone.

## What happens

A person builds a part as a recipe: a run of operations, each reading the
bodies that earlier ones made. Along the way they *select* faces and edges
of a body: a fillet's edges, the face that a shell opens, the face that a
sketch stands on, the sides of a mate in another document, a colour. Then
they go back and change the recipe near its start. What should become of
the selections?

Today a selection is stored as a body (a variable of the document) and a
name in that body's table, and a name is a derivation path. All of these
were run, at an edge or face that the edit does not touch at all:

| The edit | A selection made later in the run |
|---|---|
| change a hole's radius | holds |
| add, drop or swap a tool in one cut's list of tools | holds |
| add a boss to a union's list | holds |
| insert a hole as a cut of its own | breaks |
| insert a fillet of another edge | breaks |
| swap two cuts | breaks |
| insert a union with a boss into the run | breaks |
| insert a hole in a part, and move an assembly to the new version of it | its mates and its fillets on the part break |

Where a selection breaks, the entity is there and whole. The program does
not offer it, the edit usually does not say what it broke, and seven
selections took seven repairs in three rounds, since each repair uncovers
the next. The same solid, written down in two ways, keeps its selections
in one and loses them in the other.

And where an edit does touch the entity (run):

| The edit | The selection |
|---|---|
| a hole is moved so that it cuts the selected edge in two | breaks |
| a hole is widened, so that a selected face is trimmed and stays in one piece | holds, and nothing is said |

## What needs deciding

**What is a selection: what does the author mean by it, what does the
document store, and what does it denote after an edit upstream?** And so:
what is the name of a face or an edge, if it needs one at all; which
operations leave it, change it or end it; and what, if anything, has to be
different about the operations or the document for that to be simple and
the same everywhere, over cuts, fillets, shells, unions, intersections,
assemblies, patterns, copies, mirrors, splits, and across documents.

## What Ev has said that bears on it

- On changing selections for the author (2026-12-24): "i think so far
  there's been a pretty strong stance against automatically mutating things
  like this, and i don't want to erode that unless it really doesn't work
  conveniently otherwise."
- On names that survive an edit (same day): "it seems like this kind of
  naming makes a lot of sense when we know that the operations commute,
  but it seems challenging to know that, and i'm not sure about what to do
  if they actually don't commute."
- On a face that is trimmed and keeps its selection: that it "doesn't seem
  like it needs to be loud."
- On scope: "it feels like it might require kind of a lot of changes to
  become consistent, which is ok if that's what is needed, but i want to
  know."

These are Ev's concerns, and not constraints on the answer.

## What must stay true

Output is deterministic. A selection that no longer denotes anything says
so, and never lands on something that the author did not mean. An
operation does work only for what it changes (DESIGN `[operations.local]`,
ratified today): so neither may naming cost the whole body at each step.

## Where to look

- `docs/DESIGN.md`: `[pure-model]`, `[one-way]`, `[identity]`,
  `[operations]`, `[repetition]`, `[assertions]`, `[loud-failure]`.
- `crates/editor-core/src/names/README.md` (the naming design, N1 to N5
  and NS1 to NS5) and `crates/editor-core/REFERENCES.md` (DM4, DM6, DM7).
- `crates/editor-core/src/names/`, `src/resolve/`, `src/continuation.rs`,
  `src/take_over.rs`, `src/appearance.rs`; the birth records in
  `crates/topo/README.md`.
- What other systems do (feature-based CAD's persistent naming, queries
  over geometry or history as in Onshape's FeatureScript, tags that the
  author gives), from what you know. Say what fails there as well as what
  works.
