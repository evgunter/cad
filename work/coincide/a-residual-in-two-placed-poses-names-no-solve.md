---
id: a-residual-in-two-placed-poses-names-no-solve
kind: issue
title: The coincidence door's recourse for a residual in two placed poses: a solved pose is no opaque atom since stage 3, so which residual is 'two placed poses' is open
status: open
opened: 2026-12-21
priority: P1
cost: M
design: true
pr: 9858
branch: coincide/ev-a-finding-names-a-checked-edit
---


Split from `the-door-names-its-residual` (closed with its two-variable
half). Ratified ground: the "recourse (Q3)" paragraph of
`carriers-compare-in-canonical-form` (Ev, PR 4322, fork log row 93):
"a residual in two placed poses recourses 'place one relative to the
other'". The stage 4 spec added "Until H that names the two
placements" (`docs/INTENT-STAGE4-SPEC.md` §4, "Recourse (Q3)"), and
the paragraph's own sentence beside it: "Until stage 3, a solved pose
is one opaque symbol per solve". The parent row asked for "a way to
tell which opaque atoms came from which solve (one per solve until
stage 3)".

## Why it cannot be built as written

Stage 3 is built. The replay folds each bundle at `Sym` like any other
operation (`coincide.rs` module docs, "A row at rest the first rung
leaves"), and a solve records its expression: `Sym<T>`'s
`SolveScalar` takes the tier's own `atan2`
(`crates/editor-core/src/eval/mod.rs`, `impl SolveScalar for
geom_core::Sym<T>`). A solved pose is a function of the bundle's
coordinate values (slides, spins) and of the geometry its mates read,
with `atan2`, `sqrt` and quotient atoms in it, and no atom marks a
solve. So "a residual in two placed poses" names no shape the form
shows, and which residual it is is a choice the ratified text leaves
open.

Evidence, from the two-variable half's probe (2026-12-21) on
`blocks_on_one_floor` (`crates/editor-core/tests/corpus/blocks_on_one_floor.rs`),
two cubes each rested on one floor: the union's tops read
`|h₀ − h₁|` (the two heights; that half names it), while its side
pairs (the other two `SameOriented PlaneLadder` rows) and the abutting
`SameOpposite` pair read a `max` of `abs` atoms over a polynomial in a
dozen symbols divided by a `sqrt` atom: the rests' slides, the floor's
and the cubes' profile coordinates, multiplied by the turn the rests
solve.

## Options

- **A.** A residual whose symbols include the coordinate values of two
  placements' bundles, and none but those and constants, names the two
  placements: "place one relative to the other", read as a mate between
  the two copies. Needs a map from a symbol to the bundle coordinate it
  is (a `VarId` the placement's `Place` reads), and a rule for which
  copy is placed.
- **B.** Read the row's cells, not the form: an unproven row between
  two cells read through two different placements' copies (each cell's
  `Construction::maps` holds a `Map::World` of its own) names the mate
  that would state the pair, as the axis reading already does for two
  axes (`checks.rs`, `Component::Axis`: "Edit, for the axis: mate X's
  axis onto Y"), extended to a plane pair (a rest or a flush mate of
  one copy's face onto the other's). Its cost: reading the cells, not
  the form, it fires wherever two placed copies meet, whatever their
  residual says. `blocks_on_one_floor`'s tops are two such cells (two
  rests), and their residual is `|h₀ − h₁|`, two heights, which no
  mate between the copies makes one: `OneVariable` is the right
  recourse there, and B would have to yield to it or name the wrong
  edit.
- **C.** Retire the clause as superseded by stage 3: the door reads
  what the mates state (`[placement.placement]`), and a placed pair
  with no statement is one the user states by a mate, which the axis
  edit already names where it can; any other placed residual recourses
  one construction or the assertion.

A and B each also decide what "two placed poses" means (A: by the
symbols the form holds, B: by the maps the cells were read through),
which the ratified paragraph does not say, and C decides that it means
nothing to build. So the whole question, not only C, goes to the
designer pair and then Ev. B is the narrowest build and has a precedent
on the door's own ground, at the cost above; A reads the residual the
recourse is about, at the cost of a symbol-to-coordinate map; C changes
what the ratified paragraph decides.

## Provenance, and the question as put to Ev (2026-12-23)

The quoted sentence is not ratified text. PR 4322's body, diff and
comments do not contain it; commit `5d6c8f2783`, after that PR merged,
wrote it into the tracker from the stage 4 spec's own recommendation.
Two designers weighed this row and agreed: the finding names a mate
where the placement's bundle can still carry it, decided from the
bundle and never from the residual, else the one-variable edit, and no
edit is named unchecked. `[ev]` PR 9858 asks for that rule.

Two facts for the build, both read off the code and not run:
- `checks.rs` `axes_words` names "mate X's axis onto Y" without asking
  whether X's bundle admits an axis mate. A collar resting on a face by
  a plane mate would be sent to an edit that refuses `Overconstrained`.
- A row at rest never reaches `one_variable` in `replay::prove_row`
  (the census is not re-run), so a residual-keyed edit is silent there.
