---
id: a-cut-renames-every-face-it-keeps
kind: issue
title: a cut, a fillet, a chamfer and a shell rename every face and edge that they keep
status: closed
opened: 2026-12-24
closed: 2026-12-25
pr: 10961
priority: P1
cost: H
---

**What is wrong.** A cut, a fillet, a chamfer and a shell each continue
one body, and wrap the name of every face, edge and vertex that they keep
in `From { read, of }`. So a name records how many operations the entity
has passed through, and an edit early in a chain breaks every selection
made after it, on entities that it never touched. Each step also pays for
every name in the body.

**Run, on a plate with ten cuts** and a fillet on the tenth, of an edge
that no cut touches (2026-12-24, branch `perf/probe-insertion`):
inserting a cut before the fifth, swapping the fifth and sixth, deleting
the fifth by hand, and filleting another edge early all break the fillet and paint on the tenth. The edge is whole and
has one name in the new table, and is offered in none of them. Seven
selections, two of them chained on others, take seven repairs in three
rounds.

**The rule** is N1's in `crates/editor-core/src/names/README.md`: such an
operation passes the names on, and re-points nothing.

**Where to look.**

- The wrap: `name1` in `name_boolean`, and the blend and shell emitters
  under `crates/editor-core/src/names/`. The `RoleSeg::From` doc in
  `role.rs` lists the one-input operations and has to change.
- Two cases that would collide, both read and not run. An instance passes
  its part's names in the part's own ids, and a part can hold an id that
  this document also minted (`Doc::spelled_at`). And
  `wire/distribute.rs` cuts each piece of a `⊔` under one node, so what
  the cut mints keeps the piece's key.
- Readers that peel or match a `From` alone: `names::successors` (through
  `take_over::rebinds_of`) must match the minting node too, since one
  tool cut twice in a chain gives two rows with one read; `verbatim_edge`,
  `passed_on` and `carried_back` gain the continued seat; an n-ary
  subtract wraps its `from` through `member_view` like any member.
- `appearance::resolve` paints every read downstream whose table holds
  the name, so once names pass it must stop at an operation that
  continues a body. Paint then shows where it does today.
- Diagnosis: the ladder's first rung walks the operations that passed the
  name on.

**Test it on** one tool that cuts twice with a fillet between; a part
whose instance is cut in a document that shares its first edits; a cut of
two copies; paint on a body that is then cut; and an insertion, a
deletion and a reorder below a selection made at the end of a chain.

**Done when** those hold, and naming a cut costs in proportion to what
the cut changed.

**The second half of that is not met** (PR 10961). Naming the last cut of a
chain grew with the square of the cuts, and grows with the body now: a cut
copies the whole table of the body that it continues, though every name in it
passes on. `work/perf/an-operation-that-keeps-a-body-copies-its-whole-name-table.md`
has the rest.

**Two controls, run on the same branch.** The ten holes as one cut with a
list of tools: adding, dropping or swapping a tool loses no selection.
And across documents: after the early insertion, an assembly's mate and
fillet on the placed part fail when the assembly takes the new version,
with nothing reported by `UpdateReference` and nothing offered.

**Where the order matters, run on the same branch**
(`i_two_operations_in_both_orders`): twelve pairs of operations, each in
both orders, with the wrappers over the continued body taken off today's
names. Seven pairs build in both orders. In the four that give one solid,
no name that both hold has two shapes. In the three that do not (a hole,
a bite or a fillet, with a shell), 10 of the 108 names that both hold do,
all of them faces of one role on one carrier with another extent. In the
other five a fillet or chamfer selects an edge that the first operation
shortened, and does not resolve. The build should keep these as rows.

**The mark goes on at the instance**, by its node id, and not at the first
operation that reads the placed part: an operation put between the two would
become the first reader, and rename every later name on the part (run). It
needs the changed sentence of `crates/editor-core/ASSEMBLY.md` A3. And an
operation that continues a member of a family writes `Member`, as today (DM3).

**A piece goes bare too.** With the wrapper left on the pieces of a
divided face or edge, an operation put before the one that divided it
renames them: in the pair of bites that overlap, 17 of 28 names hold in
both orders, against 21 with the pieces stated on their parent's own name.

**An edge that is shortened and stays in one piece keeps its selection**
(Ev, 2026-12-24, in chat: "a shortened edge can keep its selection yes"),
as a trimmed face does. Today the lone piece takes `Ends` and the
selection of the edge fails, in 5 of the 12 pairs above. To settle in the
build: a selection of one piece, when that piece is shortened again.

**No report of a trimmed face** (Ev, 2026-12-24, PR 10510: "the third
case doesn't seem like it needs to be loud").

- 2026-12-24: dispatched, on `perf/names-pass-through-what-continues-a-body`. Letter H, tier DUAL, decided before any draw: every stored selection is read through this, two entities under one name would be a wrong answer that nobody sees, and names are hard to change later.
