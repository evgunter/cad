# Blind coding, PR 12038

Severities are each review's own. "Demonstrated" follows protocol.md rule 6 (a probe, mutant or measured value from a run). protocol.md does not say style answers are findings, so the Style sections are not coded.

## Findings table

| Id | Finding | A | B | Class | Demonstrated |
|---|---|---|---|---|---|
| F1 | The doc in `sheets_part_on_slanted_rims.rs` (A cites :252, B :251) says `A ∪ B` is `Embedded` "where `A` is cut flat", but some flat tilts, (0, 0.05) among them, are refused. | MINOR (A2) | MINOR (B1) | both | A yes, B yes |
| F2 | New guards are pinned by no row and not marked as defence: `on_its_tie` in `tied_rims`, `th.stops` in `present_curved_as`, `closed`/`is_curved` in `tied_rim`. B alone adds two more: the exactly-two-edges test, and the `past` zero given to every `OnShared::Alone` reading. | NOTE (A3) | MINOR (B2) | both | A yes, B yes |
| F3 | Docs in `injective.rs` (:17583, :14315, :5727, :27455) on who may set `past` or build an `Alone` corner are made false by this PR. | MINOR (A1) | — | A only | no |
| F4 | `tied_rim_rows` has only rulings as the other edge; a flat-edge corner is held only by a slow-set body. | NOTE (A4) | — | A only | no |
| F5 | The unit rows' pieces are hand-made with placeholder space curves, so the "nothing else in reach" step is not exercised. | NOTE (A5) | — | A only | no |
| F6 | A valid boss with an internally tangent hole under it answers `Crosses(Coincidence)`; not this PR's. | NOTE (A6) | — | A only | yes |
| F7 | The PR body does not say that the newly certified pairs inherit the uncounted miss of the vertex along the parting. | NOTE (A7) | — | A only | no |
| F8 | `tied_rims` runs only when both faces' own presentations are `Ok`, while its docs and step 5 of the separator list read as if every such corner were asked. | — | NOTE (B3) | B only | no |
| F9 | With two ties at one vertex between the same faces, `tie_between` takes the first stored, which can leave the pair unread (conservative, inherited). | — | NOTE (B4) | B only | yes (fixture; body unsure) |

Notes on the coding:
- F2 is one finding in each review with the same core, so it is one row. B's two extra guards are not counted apart.
- A3 carries no "demonstrated" label of its own; it is coded so from A's mutant table (claim 8), which it cites.
- F7: B also reports the uncounted vertex error, and that this PR sends more pairs there, but in its falsification results and not as a fault of the PR body. So F7 stays A only.

## Contradictions

No direct contradiction between findings. Two points of tension:

1. **Whether the tracker already records the F1 refusal.** A: it is "another blocker that the tracker row already names", and the second tracker row "is right". B: "record the shallow tilt in the tracker row's 'What it does not reach'", which implies it is not recorded there.
2. **Flat-edge pairs.** A: "my fuzz certified such pairs in both orders". B: in its flat-rim fixture "the zero-dip control was not certified either". The fixtures differ, so both can be true.

## Ratings

| | A | B |
|---|---|---|
| Idiom and structure | 4 | 4 |
| Test quality | 4 | 4 |
| Honesty of docs and comments | 4 | 4 |
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |

## Counts

| Class | MAJOR | MINOR | NOTE | Total |
|---|---|---|---|---|
| both | 0 | 1 (F1) | 0 | 2, with F2 (NOTE in A, MINOR in B) |
| A only | 0 | 1 | 4 | 5 |
| B only | 0 | 0 | 2 | 2 |

- Distinct findings: 9.
- A: 7 findings (0 MAJOR, 2 MINOR, 5 NOTE); 3 demonstrated by a run (F1, F2, F6).
- B: 4 findings (0 MAJOR, 2 MINOR, 2 NOTE); 3 demonstrated by a run (F1, F2, F9).
- Demonstrated and unilateral: A 1 NOTE (F6), B 1 NOTE (F9).
