---
id: a-union-renames-what-its-members-hold-when-one-is-re-pointed
kind: issue
title: A cut put just before a union, or a union put into a run, renames every face and edge that the union carries
status: open
opened: 2026-12-24
priority: P2
cost: H
---

**What happens.** An operation that gathers bodies (a union, an
intersect, an assemble, and a cut for its tools) wraps the name of what
it carries in `From { read, of }`, keyed by the variable that the body
came through (`crates/editor-core/REFERENCES.md`, DM4). So the names
change when that variable does, and when such an operation is added.

**Run** (2026-12-24, branch `perf/probe-insertion`,
`j_a_union_in_the_run`), on a plate, two cuts, a union with a boss and two
more cuts, read at the plate's top front edge, which nothing touches.
The names are read as `[ev]` PR 10510 proposes, with cuts passing them on:

| Edit | The edge's name after the last cut |
|---|---|
| a cut before the first | the same |
| a boss added to the union's list | the same |
| a cut between the second cut and the union | another (`read` is the new cut) |
| a second union, between the last two cuts | another (one wrapper more) |

The same holds, by the definition of the key and not run, for a fillet put
on the end of a cut's tool: every face the tool left is renamed.

NS3 asks that a feature added elsewhere rename nothing that survives
(`crates/editor-core/src/names/README.md`).

**The rule** is N1's (`crates/editor-core/src/names/README.md`): a name says
what made an entity, which copy it is on, and which piece of an assembly it
is in. How it was weighed, and the experiments, are on the branch
`analysis/design-fork/what-a-selection-means`.

**The units, in order**, after
`work/perf/a-cut-renames-every-face-it-keeps.md`, which puts the mark on at an
instance:

1. A placement and a mirror mark their copies, by their node.
   - An instance marks its copy since PR 11250, with `RoleSeg::Copy`, and
     every walk that reads a name's ids stops at a mark, since a part's ids
     stand under it (`Doc::spells`, `SegRewrite::marked`,
     `StableName::copied`, the words, split and inline). Under a placement's
     or a mirror's mark stand **this document's** ids, which those walks have
     to go on into. So it takes a second segment, or a walk that asks which
     kind of node the mark is.
2. An assemble marks a piece by an id that the member gets when it is listed.
   `SetMembers` states a whole new list today, and has to carry the ids.
   `VarDef::Pick` names pieces by the read, and takes the same id.
3. A union, an intersect and a cut's tools pass names on. `From` goes.
   - Start with the cases that share a name, as failing rows: two cuts of
     one plate united apart; a split body whose half is chamfered along the
     section, united again; a body and its drafted self, where edges are
     shared as well as walls; `(plate - slot)` met with `(plate - pocket)`,
     where the slot divides the face.
   - The readers that take the operand off a name, of which the coincidence
     door's walk (`coincide.rs`) and the mate's member walk
     (`mate/member.rs`) are the real work: both answer from the document
     alone.

**Not shown yet.** The experiment rewrote the names of finished tables. It
does not show that an emitter can decide without the read (which of two equal
names comes first, whether a set is one face), so the third unit starts with
that.
