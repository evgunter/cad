# Designer B, round 2

**I move to A on 1, 2, 3, 4 and 5, with one amendment each to 1 and 2, and hold on 6.** A gave me no reason
to doubt the agreed points. Everything below is by reading; I ran nothing.

A correction to my round 1: I wrote that a blend names anew (`BandCut`) an edge it shortens. The code says
"a survivor keeps its upstream name (N1), shortened or whole" (`emit_blend.rs`), and `BandCut` is put only on
`meridian_remnants`. It is a *cut* that respells a shortened edge, as its line with `Fragment(Ends)`.

## 1. What a piece's name cites: the edge's line (A). Needs Ev.

**Moved by a fact:** the record my answer depends on is absent exactly where it is needed.
- *What mine needs.* The sweep's table is not made from the face body's, so `made_from` and `keep_left` do
  not reach it: a new carriage of `Left` through the profile, which answers only where `Left` does.
  `NameTable::denotes` answers `None` "where no record follows it, as past an operation that gathers bodies".
- *What A's needs.* `names::role::edge_line` exists, strips `Fragment(Ends)` at every depth, and reads
  through `From`, `SplitFragment`, `Member` and `Copy` (`wrapped_edge`). The wall's row is hit directly.

| Upstream of the face | A (line) | B (row and carried record) |
|---|---|---|
| a cut shortens the side | name unchanged, direct hit | renamed; found only through the carried record |
| the same, past a union or intersect | name unchanged | **refuses**: the stretch is unfollowed |
| a fillet or shell shortens it | unchanged (a survivor keeps its name) | unchanged |
| shortened, then divided | resolves, then refuses with two rows on the line | the same, where a record exists |

A is never worse and holds past a union. My argument (the row is "the edge's own name") was answered: the
row's `Ends` are what the edge passed through, which N1 says a name never says. It is also the rule that
`work/refs/a-blends-band-is-renamed-when-its-edge-is-shortened-upstream.md` asks for.

**Amendment.** A states the stretch "only where two pieces of the loop lie on one line". Widen it to *where
another edge of the face lies on that line*. Otherwise a side whose other stretch lands in a different loop
of the face keeps `{step, E}` on one part in silence, which PR 10510 says refuses. Still local (NS3). *likely*

**Why Ev.** It is a persisted name form, it departs from N2's rule for edges ("this covers a lone piece
too, so no name says how many siblings it has"), and it is the rule PR 11176 has open: put it as that rule
applied here. **Still owed under A:** N5 offers a face only a merge or an undivided parent, so a wall whose
side is divided needs "the walls off the pieces of this line" offered.

## 2. What a corner's name cites: the two pieces it lies between (A), cited by their lines. Rides with 1.

**Moved by a fact:** a loop of one closed edge. Its only body vertex is `ConventionalVertex(edge)`, of which
N2 says "nothing may depend on it … no name cites it". My answer would cite it, or need a special case.

| Case | A, `Between { step, from, to }` | B, the body vertex's name |
|---|---|---|
| a fillet at the corner | refuses: `from` and `to` no longer meet | refuses: the vertex is gone |
| one closed edge | `Between(e, e)` | cites a conventional vertex, against N2 |
| two edges | told apart by the walk's order | two vertex names |
| the edge at one end divided or renamed far from the corner | see the amendment | unchanged |

A also lets `coincide`'s `bounds` be read off the names with no evaluation, which mine could not.
**Amendment.** Cite `from` and `to` by line always, with no stretch. With stretches, a notch far along `a`
renames the untouched corner between `a` and `b`, the one row my answer won. N2 already has a vertex cite
"edges by their lines"; two corners that then spell alike are a tie. *likely*

## 3. The stored type: a separate entry enum (A). The build's own choice.

**Moved by an argument:** `LoopProgram` means both "a loop in the vocabulary" and "an entry of a profile's
list", and `ProgramRefusal::NestedBlock` exists only to refuse what the type admits. My variant adds two more
such refusals (a block of a face loop, a face loop in a `Path`); A's enum makes all three unspellable. I had
no argument for the variant but its size. My round-1 objection was to loops kept *outside* the ordered list,
and A's keeps one list. It changes how a block is stored (announce on the persist channel); the profile
README's V4 and VQ1 are re-worded by it and decide nothing new.

## 4. A straight side as a revolve's line: not writable now (A). The build's own choice; file the row.

**Moved by designer.md §3**, "ask whether a thing is needed before asking when it is safe". My three-valued
`straight` built a static answer for a use nobody has asked for. With `DrawnPiece` left as drawn pieces only
the question cannot be put, and adding the locator later is purely additive. SELFREF's 2-D reads are moving
on the same type. That it would be useful stands, and belongs in the filed row.

## 5. A cusp in the face's loop: lowered as `.cusp()` (A). The build's own choice.

**Moved by the principle we agree on.** An extruded lune is a legal body and its cap's outline is that
face's boundary "as it is", so refusing to read it refuses a legal loop. The body states the cusp as it
states a tangent (U1 decides it, then refuses), the lattice has the declaration, and the profile README
leaves "whether a tangent cusp is a legal edge" to the sweep. My "later choice" was sequencing, no argument.
It changes U1's landed read: `LoopJointKind` gains the kind and `LoopJointRefusal::Cusp` goes.

## 6. A run's spelling: a set, in name order (B). I hold. Rides with the N1 text, no question of its own.

A's argument is that the spelling must not break at the loop's start vertex, since the start is storage. A
set meets that too. My argument was not answered: NS1 makes an input a sequence only "where its place means
something" and a set otherwise, "written in name order, which is a spelling and never a choice". In an open
run on one carrier the order is fixed by which pieces they are, so place adds nothing, and a walk order
makes the name depend on the face's sense. N3 already reads a run's constituents as a set. A whole-loop run
is one wall per piece and has no spelling to choose. Low stakes, but the form persists: choose once.

## What goes to Ev, in one place

- **One question:** a piece's name cites its edge's line, and a stretch only where the face holds another
  edge on that line (1), with the corner's and the run's forms beside it (2, 6) as N1's locator text.
- **Agreed already, and Ev's:** N1's "One namer" for drawn loops only; N5's *which loop*. **Build's:** 3, 4, 5.

## Not checked

- Whether an outline side can be a blend's `meridian_remnant`, and so `BandCut`, which `edge_line` does not
  read through (A's defect note); and whether `edge_line` reads through a `Merged` edge on the outline.
- A's two notes (the profile's memo key feeling its pieces' edge names; the first pass reading the nominal
  bodies only where `reads_a_trace()`) look right and I did not trace either.
