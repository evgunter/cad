---
id: main-red-the-split-documents-digests-moved-by-pr-10682
kind: issue
title: main red: the digests of the documents with a split moved between 5ad94b855 and 660d35cfd
status: open
opened: 2026-12-25
priority: P1
---


Found by PERF while running `editor-core`'s slow set for
`work/perf/a-cut-renames-every-face-it-keeps.md`. Run on main `660d35cfd`
alone (`cargo test -p editor-core --all-features`, f64, the default ε):

| row | document | pinned | read |
|---|---|---|---|
| `seat7_sweep_lowering::the_sweep_documents_evaluate_to_their_committed_digests`, `seat8_split_lowering::the_split_documents_evaluate_to_their_committed_digests` | `cut_cylinder` | `0xc719d5fab17fe4a7` | `0xfc485fece19b6611` |
| the same two | `kitchen_sink` | `0xa19a725f8f6c5499` | `0x5e9b4e1d75188b98` |
| `seat8_split_lowering::…` | `part_select` | `0x8606960edf7564be` | `0xa8433aeaea96de44` |
| `split_pinch_keeps::the_kite_moats_subtract_names_its_edges_where_its_result_stands` | (the kite moat) | `13253610302128117418` | `426598058748309287` |

They held at main `5ad94b855`. Every one has a split. The one merge between
the two that touches `crates/topo/src/splitting` is PR 10682 (`a6d8a9c36`),
so it is the likely cause: not bisected, and nobody has judged the new bodies.
The digests read bodies, values and what each name denotes, so a cell that
moved to another place in its body's order can move them.

PERF's PR re-pins the kite moat for its own move alone, so the row stays red
until this one is judged. `seat7`'s row for `kitchen_sink` ran on PERF's
branch and not on main; `seat8`'s, which reads the same digest, ran on both.
