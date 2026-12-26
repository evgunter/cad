---
id: the-editors-distribution-over-a-seat-retires-for-the-kernels-whole-body-boolean
kind: issue
title: Once the kernel reads a declared seat locally, retire editor-core's distribution over ⊔ and key result pieces from the boolean's lineage
status: open
opened: 2026-11-09
priority: P1
cost: H
refs: [a-vertex-piercing-two-declared-coincident-faces-reads-as-one, a-cut-across-its-tools-seat-leaves-a-sliver-between-the-seats-two-sections]
parent: an-op-over-an-assembly-answers-only-for-what-it-made
---


Filed by SEAL from fork `seat-vertex-one-interface` (2026-11-09). All three designers agreed: once the kernel reads a declared face–face pair as one two-sided wall, every boolean runs on the whole body and carries the seat through its lineage. At that point `crates/editor-core/src/eval/wire/distribute.rs` is a second implementation of D10's "`−` and `∩` distribute over `⊔`". It is also the one that re-decides the seat (`a-cut-distributed-over-a-seat-re-decides-the-seat-and-reports-its-split-tool`).

Retiring it needs the kernel's result to say which operand solid each result solid came from, so that the editor can still key pieces by read, for picks and names (ASSEMBLY A2: piece structure is recipe structure, derived here from lineage). See `work/seal/a-vertex-piercing-two-declared-coincident-faces-reads-as-one.md` § Design.

- 2026-11-09 — opened: its trigger closed. The kernel reads a declared seat as one wall for every op the distribution covers (`⊔ − t`, `⊔ ∩ t`, `t ∩ ⊔`), at tier 3 and 3′ with the record carried (`crates/topo/tests/a_vertex_through_a_declared_seat.rs`), where the seat is an area record of two planar faces. A curved seat (a shaft in a bore) is not read as a wall (`work/seal/a-declared-wall-is-read-only-by-a-vertex-crossing-it.md`), and a seat the operation divides along a ring refuses `CarryRefused`: the distribution stays the editor's only path for those until that row lands. A `⊔` as a cut's tool still refuses (`ToolSeatCrossed`, `work/seal/a-cut-across-its-tools-seat-leaves-a-sliver-between-the-seats-two-sections.md`), which the distribution never built either. (SEAL lane)
- 2026-11-12 — a `⊔` as a cut's tool needs no distribution: the kernel reads it as its material, fusing its pieces on their seats' records before the cut (`crates/topo/README.md` `[topo.cut-material]`), and names the result through the tool's own cells, so `subtract_from` hands the `⊔` whole as before. The editor's one change was naming: two faces of the tool meeting along a seam the fuse made name a seam between them, as a union's do (`names::emit_topo`, `topo::BooleanNaming::fused_seams`). (SEAL lane)
- 2026-12-25 — the kernel's result now says which operand solid each of its solids came from, for `−`, `∩` and `∪`: `topo::boolean_by_solid` (`crates/topo/README.md`, `[topo.by-solid]`), whose `SolidRuns::from` answers for each solid of the result in one form, one run or many. A record between two solids that two runs read is carried and cites the operand's record, and only what the operation made is decided. One thing it does not settle: what two runs both hold has no name in a document (`work/bypiece/a-split-sides-cut-takes-one-run-over-pieces-that-overlap.md`). (BYPIECE lane)

## The unit (BYPIECE, 2026-12-26)

Moved from TALLY and raised to P1: it is the second implementation of one rule
(`−` and `∩` over a `⊔`), and what makes a user read one meeting six times.
It is piece C of `an-op-over-an-assembly-answers-only-for-what-it-made`.
Letter H, dual: it changes what every document that cuts an assembly names and
says. It starts stacked on PR 11130, once that head is frozen.

**What becomes true.** A document's Boolean over an assembly is one call of the
kernel's Boolean by solid (`topo::boolean_by_solid`, PR 11130) on the whole
operand. `distribute.rs` goes. The result's pieces are keyed from the solids
that the kernel says each result solid descends from. The operand's records and
findings are carried, and only what the cut made is read, by `topo::Made`, as
the split, the shell, the blend and the draft do.

**Facts to settle first, by probes on PR 11130's head**

- Which documents the distribution builds today and the kernel's door refuses
  (curved seats; a seat that a cut divides along a ring; near-round pieces,
  `a-cut-by-two-round-pieces-that-nearly-touch-refuses-unread`). A document that
  builds today must go on building, so a loss here is a kernel row that comes
  first, and no second path that stays.
- What the naming needs (BORDERS, on PR 11316): the parts' cuts are recorded
  before the union that glues them; each part's record is restated in the keys
  of the body that it is grafted into; a glue's regions are not turned, as a
  cut's are.
- Whether a pick or a name that a document stores today still finds its cell.

**Pins**

- `(bolt ⊔ plate) − pin` has one finding, the assembly's, where it had six.
- `⊔ − t` and `⊔ ∩ t` over the crossed bars have the `⊔`'s one finding, not two.
- The crossed bars with the centre cut out: four edge records, each citing the
  cut.
- Every document of the corpus that cuts an assembly: the same volumes, pieces
  and names as before, and each finding that goes away is accounted for.

**Closes with it**: `a-cut-distributed-over-a-seat-re-decides-the-seat-and-reports-its-split-tool`,
and `a-subtract-with-several-tools-takes-each-tool-once-for-each-piece-it-cuts`,
whose repeated takes are the distribution's. HELDRECORDS'
`a-cut-of-a-nested-assemble-piece-reads-its-own-records-not-its-census` is the
same subject: say there what becomes of it.
