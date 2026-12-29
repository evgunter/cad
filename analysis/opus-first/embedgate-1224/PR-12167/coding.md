# Blind coding, PR 12167: A.md against B.md

Severities are each review's own. "Demonstrated" follows protocol rule 6: a surviving or red mutant, a red probe, or a measured value. protocol.md does not say that style answers are findings, so they are not coded; their overlap is listed under the table for information only. (protocol.md points to DUAL-REVIEW-PROTOCOL.md for its fuller coding rules; that file was not available to the coder.)

## Findings table

| id | finding | severity in A | severity in B | class | demonstrated by a run |
|---|---|---|---|---|---|
| F1 | The two halves of the id the cut mints are held by no row: `face` always 0, or `touch` always 0, leaves every row green (`link.rs:1204`/`:1203`, `:3515`). | MINOR (3) | MINOR (1) | both | A yes, B yes |
| F2 | The doc of `another_face_is_not_cut_behind_the_line` (`touch_rows.rs:805`/`:802`) claims a cone, but the row builds only a sphere and a torus. | MINOR (2) | MINOR (2) | both | A no, B no (inspection) |
| F3 | Two rows cannot go red for what their docs say: `halves_that_do_not_join_refuse` (`touch_rows.rs:681`) stays green with `seamed` blinded, and `a_hollows_edge_behind_the_line_refuses` (`:597`) with `clear_of` skipped. | MINOR (1) | — | A only | yes |
| F4 | A valid half-disc rod touching a half-disc wall near the quarter point is refused on the pair budget after 1,059 s at 1e-6, and the PR body does not list it. | MINOR (4) | — | A only | yes (the refusal; its cause is "likely") |
| F5 | The two known losses (a valid end refused at 1e-12 in intervals 50 m out; the 1,000 ε rod that spends the pair budget in 61 s) have no tracker row. | — | MINOR (3) | B only | no (search of `work/`) |
| F6 | Leaning is conceded less than the body suggests: 0.6 ε over the metre is refused for every sink tried. | NOTE (6) | — | A only | yes |
| F7 | The body's reds cannot be checked from the body: "all known on the gate" names no test or row. | — | NOTE (4) | B only | no |
| F8 | The brief needs two corrections: the body certifies a lean of ε/2, not 0.9 ε, and "a plane that isn't exact" does not exist. | — | NOTE (5) | B only | no (inspection) |

Confirmations, counted apart:

| id | confirmation | in A | in B |
|---|---|---|---|
| C1 | The bend is stated with the right sign and no verdict reads it; zeroing or reversing it reddens only its own row. | NOTE (5), run | claim 3 and style, unnumbered, run |

Notes on matching:
- **F1**: same defect, same place, same two mutants. A adds that the case is probably unreachable; B says so of `face` in its style section.
- **F4 and F5** are not matched. Both concern unrecorded losses, but the losses are different.
- **F6 and F8** are not matched. A finds the body's ε/2 accurate and near the limit, and says the lean conceded is less than the body suggests; B corrects the brief. A does agree with F8's second half (its claim 5), but as an unnumbered confirmation.
- **F6** is a judgement call: its last sentence confirms the body's figure. It is coded as a finding because its heading qualifies the body. If read as a confirmation, A only drops to 2 MINOR.

Style points made by both, not counted: the bend is computed for no reader; `.filter(|_| matches!(self.face.surface, …))` tests something other than what it filters; `link/README.md:83` repeats a sentence, not from this PR. B's style point that `Seam::face` can never decide anything overlaps A's F1.

## Contradictions

None: no point where one review denies what the other says.

Nearest differences, both compatible:
- **The "left open" mutant.** A: "Seven of the body's eight are caught. The eighth, 'left open', looped forever in the form I wrote, so I have no verdict on it." B: "all eight in the body are caught". A withholds a verdict; it does not deny B's.
- **The bore with its rod sunk 30 ε at 1e-9.** A: "I stopped the 1e-9 case after about 11 minutes." B: it "refuses on the pair budget at 1e-9". A has no result there.

## Ratings

| | A | B |
|---|---|---|
| Idiom and structure | 4 | 4 |
| Test quality | 4 | 4 |
| Honesty of docs and comments | 4 | 4 |
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |

## Counts

| severity | both | A only | B only | A total | B total |
|---|---|---|---|---|---|
| MAJOR | 0 | 0 | 0 | 0 | 0 |
| MINOR | 2 | 2 | 1 | 4 | 3 |
| NOTE | 0 | 1 | 2 | 1 | 2 |
| All findings | 2 | 3 | 3 | 5 | 5 |

Confirmations, apart: A 1 numbered NOTE (C1), B 0.

Demonstrated by a run:
- **A: 4 of 5** (F1, F3, F4, F6). Of its A-only findings, 3 of 3.
- **B: 1 of 5** (F1). Of its B-only findings, 0 of 3.
