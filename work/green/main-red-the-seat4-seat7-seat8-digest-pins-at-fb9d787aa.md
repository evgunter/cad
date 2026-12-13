---
id: main-red-the-seat4-seat7-seat8-digest-pins-at-fb9d787aa
kind: issue
title: Main red (slow set) at fb9d787aa: the seat4, seat7 and seat8 committed-digest pins
status: open
opened: 2026-12-13
priority: P2
cost: E
---



Found by SCALAR's edge-door unit (PR 9142) while running editor-core's
slow digest pins on its merged head. They are red the same way on main's
own tree.

## Measured

On main `fb9d787aa` (a clean worktree, `CARGO_TARGET_DIR` of its own),
`cargo nextest run -p editor-core --all-features --ignore-default-filter`,
filtered to these three rows, at the default ε. All three fail with
"these documents' evaluations moved — body or name table":

- `seat4_verb_lowering::the_blend_documents_evaluate_to_their_committed_digests`
- `seat7_sweep_lowering::the_sweep_documents_evaluate_to_their_committed_digests`
- `seat8_split_lowering::the_split_documents_evaluate_to_their_committed_digests`

The documents and hashes (got, then pinned):

- `boss_union: 0x9af2d73e091fb731 (want 0x38bc596c0ed07f95)`
- `cut_cylinder: 0x885fc121a1fda815 (want 0x99c1525e17a3bba9)`
- `die_fillet: 0x01d0b00cc95d63c1 (want 0xf4faea2b5cc17e41)`
- `kitchen_sink: 0x839c73b96345e555 (want 0x1981eade2e8c0957)`

PR 9142's head (main merged in at `47311a42`) prints the same four lines
byte for byte, so the move is main's. Which landing moved them is not
bisected. The editor-core slow set runs these only when a diff edits
their files, so a merge that moved them could have shown green.

## Done when

The three rows are green on main, and the change that moves the pins
(or fixes the evaluation) names what moved and why.
