---
id: the-seat-digests-of-four-documents-moved-at-9108-and-are-pinned-unjudged
kind: issue
title: The seat4/7/8 digests of die_fillet, cut_cylinder, boss_union and kitchen_sink moved at PR 9108 (bare fields) and nobody has judged the bodies; they are pinned at main's reading
status: open
opened: 2026-12-15
priority: P1
cost: M
---


Filed by PICKUP, closing GREEN's `main-red-the-seat4-seat7-seat8-digest-pins-at-fb9d787aa` by pinning.

**What moved.** Three `editor-core` slow-set digest rows turn at **PR 9108** (`boxfinish/bare-fields`, merge `4a190a50144`, 2026-12-13). Hosted probes (`probe.yml`, default ε, `--features 'probe test-support'`) found:
- every merge through `1c993cdea2d` (#9202, tracker-only) reads the old pins;
- `4a190a50144` reads all four new values;
- the bisect ran over the 877 first-parent merges since the pins were set (PR 8435, `b9d98fbb29f`).

| row | document | was | at 9108 |
|---|---|---|---|
| seat4 | `die_fillet` | `0xf4faea2b5cc17e41` | `0x01d0b00cc95d63c1` |
| seat7, seat8 | `cut_cylinder` | `0x99c1525e17a3bba9` | `0x885fc121a1fda815` |
| seat7 | `boss_union` | `0x38bc596c0ed07f95` | `0x9af2d73e091fb731` |
| seat7, seat8 | `kitchen_sink` | `0x1981eade2e8c0957` | `0x839c73b96345e555` |

`cut_cylinder` moved once more, at PR 9159: `work/conic/cut-cylinders-seat-digest-moved-again-at-9159-and-is-pinned-unjudged.md`. Main pins its later value.

**A lead, not a judgment.** PR 9108's body says `recertify` (n2) "now always derives where it used to read the row's record when its support matched". A re-derived row in place of a stored record is the kind of change that moves a body, and the slow digest rows did not run on that PR (its diff edits none of their files).

**Owed.** Say what PR 9108 changed in each body and whether the new body is right. If right, re-cut the constants with that sentence in the PR, and strike this row's naming from the seat files' `Pinned, unjudged` paragraphs. If wrong, fix the evaluation and restore what the bodies should read.

Reproduce:
`gh workflow run probe.yml --ref <ref> -f package=editor-core -f filter='test(/seat4_verb_lowering::the_blend_documents|seat7_sweep_lowering::the_sweep_documents|seat8_split_lowering::the_split_documents/)' -f slow=true -f features='probe test-support'`
