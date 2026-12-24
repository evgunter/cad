---
id: a-joins-finish-drops-an-edge-tier-3-found-lying-on-a-face
kind: issue
title: A join's finish drops an edge tier 3 found lying on a face of its own solid, and the question refuses the body for a tangency instead
status: closed
branch: embedgate/a-join-refuses-an-unrecorded-coincidence
opened: 2026-12-23
closed: 2026-12-24
priority: P2
---

## Finding

Tier 3 finds an edge lying on a face of its own solid inside the face's corner at a vertex (`crates/topo/src/edge_in_corner.rs`, `Along::Lies`) and hands it on (`EdgeOnFace`). `AtRestBody::validate` refuses it where no record backs it (`census::unbacked`). `validate_assembled`, the finish of a `⊔` and of a one-solid STEP file, drops it (`Coincidences::left_to_the_gate`, `crates/topo/src/validate.rs`).

Its census does not find it again. Pass 4 reads straight edges against planar faces and reports without refusing; a line in a cylinder or cone face is read too; a curved edge against a face is read by no pass. So nothing says the body holds the coincidence.

Shown by PR 9885's delta review: `closed(arch(0))`, 0.3 ε and 0.9 ε of `crates/step-import/tests/a_blade_over_a_floor.rs`, each alone in a file. The question refuses it: `EmbeddingUncertified`, `TangencyUnread` at the edge's vertex (PR 10025; the pair budget before it). The same bodies beside a second solid refuse `UnrecordedContact`.

## Why it matters

The body is refused, but not for what is wrong with it: the message asks about a tangency, and tier 3 had found an overlap. The refusal rests on the question having no fact of the edge.

Tier 3's facts do not hold the difference either: a vertex where an edge was found lying on a face reads the same as one with nothing along it (`Tier3Facts::edges_along` is empty at both), so a later reader cannot refuse for it.

## Fixed (`embedgate/a-join-refuses-an-unrecorded-coincidence`)

`validate_assembled` refuses each coincidence tier 3 handed on that no record carried in backs (`census::unbacked`), as `validate` does.

**No later step of a joining door records one.** What tier 3 hands on is two cells leaving one vertex, so of one solid and one arrival. The census mints a record only between two different arrivals (`record_at_rest`, `gx != gy`). The doors over it (the importer, editor-core's product and its assemble node) read the finished body's records and write none on it. Where every arrival came finished, the join carries their verdicts and hands on nothing: each was refused at its own gate or holds its record.

`a_blade_whose_edge_lies_on_the_floor_is_refused_as_an_unrecorded_overlap` asserts the same refusal at both finishes, for 0, 0.3 ε and 0.9 ε.

**Left as it is:** tier 3's facts still do not say an edge was found lying on a face, since both finishes refuse such a body. `validate_pseudomanifold`, a check and not the gate, still reports no curved edge lying on a face (read from the code).

**What it costs.** The import of the row's blade, `closed(arch(0))`, optimised, at 1e-9, refuses in 10 ms at both finishes: beside a second solid (10 to 48 ms, the first import of the process the slow one) and alone in its file (10 to 11 ms). Alone, it took 18 to 26 ms before, to be refused by the question for a tangency.
