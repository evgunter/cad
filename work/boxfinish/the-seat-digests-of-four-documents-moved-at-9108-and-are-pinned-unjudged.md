---
id: the-seat-digests-of-four-documents-moved-at-9108-and-are-pinned-unjudged
kind: issue
title: The seat4/7/8 digests of die_fillet, cut_cylinder, boss_union and kitchen_sink moved at PR 9108 (bare fields) and nobody has judged the bodies; they are pinned at main's reading
status: closed
opened: 2026-12-15
priority: P1
cost: M
closed: 2026-12-19
pr: PRNUM
branch: boxfinish/seat-digests-9108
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

## Judged

**All four bodies are right, and none moved.** PR 9108 renamed the type
of `EdgeCurve`'s `turn` from `CertifiedTurn` to `SpanTurn` (`geom_brep::certify`,
"a selection, not a bound"). `EdgeCurve`'s hand-written `Debug` prints
`turn`, and the digest reads an edge's curve through
`fixture::digest::canonical`, which drops field names but keeps type
and variant names. So every edge on a periodic carrier (whose `turn`
is `Some`) reads `SpanTurn` where it read `CertifiedTurn`, and each
document that has one moved its digest. Nothing the body stores moved.

**How it was measured.** A throwaway test in `editor-core`'s `all`
binary wrote, per document, the exact text `digest` feeds (every
node's name rows, value kind, contacts, and `KeyFree::body`: faces with
senses, carriers and loops, edges with ends and curves, point bits,
census), at `4a190a50144^1` and at `4a190a50144`, at the default ε.
The two runs printed the old and new digests of the table above, so
the dumps are the hashed inputs. Then the post-9108 dump with
`SpanTurn` replaced by `CertifiedTurn` is byte-identical to the
pre-9108 dump, for every document:

| document | lines fed | lines that differ | `SpanTurn` (post) / `CertifiedTurn` (pre) | differing lines after the rename |
|---|---|---|---|---|
| `die_fillet` | 458 | 176 each side | 288 / 288 | 0 |
| `cut_cylinder` | 220 | 104 each side | 156 / 156 | 0 |
| `boss_union` | 337 | 88 each side | 144 / 144 | 0 |
| `kitchen_sink` | 1161 | 48 each side | 72 / 72 | 0 |

No vertex, face, edge, carrier, curve, interval, turn value, edge
certificate field (`samples`, and `max_residual` as finite), name row
or contact moved. The documents the seat rows hold that did not move
(`die`, `corner_table`, `die_chamfer`, `part_select`) carry no periodic
edge: their dumps on main hold no turn at all, as the rename predicts.

**The lead is refuted as a cause.** `recertify` now derives where it
read a row's record, but the digest feeds no pcurve row or row
certificate (a face is fed by its carrier and loops), and its results
are the same by D9; the dumps show nothing beyond the type name moved.

**Right.** Each body reads what it read before 9108, so it reads what
its document asks at the precision it read then; the field that moved
is a type name, not a record, so no certificate got looser or came
from a dual. (What the bodies were before 9108 is judged, or owed, on
the other rows the seat files name: onecopy's, germ's 8072, formwords',
oneround's 9006.)

**Constants.** Main's pins are already the judged values: `die_fillet`
`0x01d0b00cc95d63c1`, `boss_union` `0x9af2d73e091fb731`, `kitchen_sink`
`0x839c73b96345e555` are 9108's own readings. `cut_cylinder` is pinned at
`0xf03da07d3174c8c9`, its reading after PRs 9159 and 9006, which are
CONIC's and ONEROUND's rows; main's `cut_cylinder` body still carries
9108's change (its dump on main reads `SpanTurn` on all 156 turns and
no `CertifiedTurn`), and the rename is all 9108 changed in it. The other
three documents' dumps on main (`eb7d6574d6`) are byte-identical to
their dumps at `4a190a50144`.
The seat4, seat7 and seat8 `Pinned, unjudged` paragraphs no longer name
this row as owing a judgment; each says what 9108 changed and that it
is judged right.
