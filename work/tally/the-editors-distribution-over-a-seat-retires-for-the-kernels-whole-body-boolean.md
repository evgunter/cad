---
id: the-editors-distribution-over-a-seat-retires-for-the-kernels-whole-body-boolean
kind: issue
title: Once the kernel reads a declared seat locally, retire editor-core's distribution over ⊔ and key result pieces from the boolean's lineage
status: open
opened: 2026-11-09
priority: P2
cost: M
refs: [a-vertex-piercing-two-declared-coincident-faces-reads-as-one, a-cut-across-its-tools-seat-leaves-a-sliver-between-the-seats-two-sections]
---


Filed by SEAL from fork `seat-vertex-one-interface` (2026-11-09). All three designers agreed: once the kernel reads a declared face–face pair as one two-sided wall, every boolean runs on the whole body and carries the seat through its lineage. At that point `crates/editor-core/src/eval/wire/distribute.rs` is a second implementation of D10's "`−` and `∩` distribute over `⊔`". It is also the one that re-decides the seat (`a-cut-distributed-over-a-seat-re-decides-the-seat-and-reports-its-split-tool`).

Retiring it needs the kernel's result to say which operand solid each result solid came from, so that the editor can still key pieces by read, for picks and names (ASSEMBLY A2: piece structure is recipe structure, derived here from lineage). See `work/seal/a-vertex-piercing-two-declared-coincident-faces-reads-as-one.md` § Design.

- 2026-11-09 — opened: its trigger closed. The kernel reads a declared seat as one wall for every op the distribution covers (`⊔ − t`, `⊔ ∩ t`, `t ∩ ⊔`), at tier 3 and 3′ with the record carried (`crates/topo/tests/a_vertex_through_a_declared_seat.rs`), where the seat is an area record of two planar faces. A curved seat (a shaft in a bore) is not read as a wall (`work/seal/a-declared-wall-is-read-only-by-a-vertex-crossing-it.md`), and a seat the operation divides along a ring refuses `CarryRefused`: the distribution stays the editor's only path for those until that row lands. A `⊔` as a cut's tool still refuses (`ToolSeatCrossed`, `work/seal/a-cut-across-its-tools-seat-leaves-a-sliver-between-the-seats-two-sections.md`), which the distribution never built either. (SEAL lane)
- 2026-11-12 — a `⊔` as a cut's tool needs no distribution: the kernel reads it as its material, fusing its pieces on their seats' records before the cut (`crates/topo/README.md` `[topo.cut-material]`), and names the result through the tool's own cells, so `subtract_from` hands the `⊔` whole as before. The editor's one change was naming: two faces of the tool meeting along a seam the fuse made name a seam between them, as a union's do (`names::emit_topo`, `topo::BooleanNaming::fused_seams`). (SEAL lane)
- 2026-12-25 — the kernel's result now says which operand solid each of its solids came from, for `−` and `∩` in either operand and for `∪`: `topo::boolean_by_solid` (`crates/topo/README.md`, `[topo.by-solid]`), whose `SolidRuns::run_of` answers for a solid of the result. Where no two solids may overlap it is one run, so the run names every solid of the operand and the piece is still to be read from the naming; where two may, a run is one solid's. Two things it does not settle: a record between two solids that two runs read is found again by the assembly's census and cites that, not the operand's record; and what two runs both hold has no name in a document (`work/bypiece/a-split-sides-cut-takes-one-run-over-pieces-that-overlap.md`). (BYPIECE lane)
