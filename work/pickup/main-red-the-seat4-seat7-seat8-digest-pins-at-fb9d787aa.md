---
id: main-red-the-seat4-seat7-seat8-digest-pins-at-fb9d787aa
kind: issue
title: Main red (slow set) at fb9d787aa: the seat4, seat7 and seat8 committed-digest pins
status: closed
opened: 2026-12-13
priority: P2
cost: E
closed: 2026-12-15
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

## Closed

Bisected on hosted probes over the 877 first-parent merges since the pins were set (PR 8435). All four documents moved together at **PR 9108** (`boxfinish/bare-fields`, merge `4a190a50144`), and `cut_cylinder` moved once more at **PR 9159** (`conic/anchor`, merge `93632ed8468`). No one has judged the new bodies. So, as the seat files' `Pinned, unjudged` paragraphs prescribe, they are pinned at main's reading (branch `pickup/seat-digests-9108`): seat4 `die_fillet` `0x01d0b00cc95d63c1`; seat7/seat8 `cut_cylinder` `0xf03da07d3174c8c9`; seat7 `boss_union` `0x9af2d73e091fb731`; seat7/seat8 `kitchen_sink` `0x839c73b96345e555`. The judgments are owed on BOXFINISH's `the-seat-digests-of-four-documents-moved-at-9108-and-are-pinned-unjudged` (P1) and CONIC's `cut-cylinders-seat-digest-moved-again-at-9159-and-is-pinned-unjudged` (P2), which the paragraphs now name.

While this was in review, **PR 9006** (`oneround/squaring-cross-form`, merge `1750091ffea`) moved `cut_cylinder` once more and also moved seat4's `die_chamfer` (`0xbacc688c54ffb021` → `0x6b52775fff3ca461`), which had been judged. That PR changes the last bits of every frame minted by squaring. Folding `−0` in the digest does not explain the move. Both are pinned at main's reading, and the judgment is owed on ONEROUND's `the-seat-digests-of-die-chamfer-and-cut-cylinder-moved-at-9006-and-are-pinned-unjudged` (P2).
