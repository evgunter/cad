# Blind coding: reviews A and B

Severities are each review's own. protocol.md does not say to code style answers as findings, so Q1 to Q8 answers are left out; where one bears on a row it is noted.
"Run" means the review marks the finding demonstrated; "inspection" means by reading.

## Findings table

| id | finding | A | B | class | evidence A / B |
|---|---|---|---|---|---|
| F1 | A rod leaning on the plate, touching at one rim point, is tied but the body still refuses (`Uncertified`, `Departure`), against `crates/topo/README.md:803` and unlisted among the gaps. | MINOR (1) | MAJOR (2) | both | run / run |
| F2 | A touch line ending inside a cylinder's face refuses (`Curved(Unreadable)`) because `cut_whole_at` (`link.rs:3624`) takes only a stored plane, and the documents do not say so. | MINOR (2) | MAJOR (1) | both | run / run |
| F3 | The arm is described as more than the fact certifies (`README.md:812`): crossings well inside the arm still return two decided facts. | MINOR (3) | — | A only | run / — |
| F4 | A valid rod ending near the plate's rim refuses as `EdgeFaceFlat`, because the arm is cut at the rim, and this is unlisted. | MINOR (4) | NOTE (6) | both | run / run |
| F5 | "One distance within ε" does not hold: a whole corner and a run-on rim hold place and depth within ε each (already tracked as P1), and this PR brings new bodies to that gap. | NOTE (5) | NOTE (7) | both | text by reading, bodies run / inspection |
| F6 | An edge touch has no guard for an edge already tied another way, so any refusal would not be by name (`census/ties.rs:408`, `:512`). | NOTE (6) | — | A only | inspection / — |
| F7 | The surviving mutant's check (`link.rs:6244` in A, `:6246` in B) does nothing the rows can see. | NOTE (7) | NOTE (8) | both | survival run, reason by reading / run |
| F8 | `an_arc_through_the_wall_further_round_is_no_tie` cannot fail for its stated reason, since every oblique circle on a cylinder is refused first. | — | MINOR (3) | B only | — / run |
| F9 | The turned and mirrored sweep rows place the parts before any touch exists, so they never move a tie, and two moving mutants survive them. | — | MINOR (4) | B only | — / run |
| F10 | The missing-record row asserts only `is_err()`, so any refusal satisfies it. | — | MINOR (5) | B only | — / inspection |

Matching notes:
- F2: B's finding is wider. It also covers an oblique circle on a cylinder (`Pose::Isolated` read as `Apart`, so no tie is made), which A does not raise. It is one B finding, so it is one row.
- F6: B says the same thing only in a style answer (Q1, "likely"), so it is not coded as a B finding.
- F7: B's finding also names a second surviving guard, `link.rs:5915`, which A does not.

## Contradictions

1. **Shorter rod of radius 0.9 in a bore of radius 1: where it refuses.** This is a direct conflict if the bodies are the same; neither report gives enough of the construction to tell.
   - A, finding 2: "Rods of 0.8, 0.9 and 0.95 in that bore ... refuse inside the Boolean (`CurvedPierceUnsupported`), so the gate was never asked."
   - B, MAJOR 1: refusals through the unions as `BoundaryCrossesItselfUndecided`, `Curved(Unreadable)`; "So does a short rod in a longer bore, at radius 0.5, 0.9 and 0.999 of 1." Its full-length control at 0.9 builds.

Differences of emphasis, not denials:
- **Arm.** A, finding 3: the arm is described as more than the fact says, and "The confirm and the question's own proof give the safety, not the arm." B, claim 2: "Arm: holds. The proof reads past it." Both put the safety in the proof; only A faults the text.
- **Why the F7 check is idle.** A: "dead code", the remainder being judged by `one_material_tangent` (likely, by reading). B: redundant with a later check; "dropping both is caught" (run).
- **Tests.** A: "Conditions are pinned singly and the mutants bite" (4). B: MINORs 3 to 5 "are rows that do not test what they say" (3).

## Ratings

| | A | B |
|---|---|---|
| Idiom and structure | 4 | 4 |
| Test quality | 4 | 3 |
| Honesty of docs and comments | 3 | 3 |
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |

## Counts

Each review's own totals:

| | MAJOR | MINOR | NOTE | total |
|---|---|---|---|---|
| A | 0 | 4 | 3 | 7 |
| B | 2 | 3 | 3 | 8 |

Distinct findings: 10.

| class | count | severities |
|---|---|---|
| both | 5 | A MINOR / B MAJOR: 2 (F1, F2); A MINOR / B NOTE: 1 (F4); NOTE / NOTE: 2 (F5, F7) |
| A only | 2 | 1 MINOR (F3), 1 NOTE (F6) |
| B only | 3 | 3 MINOR (F8, F9, F10) |

Demonstrated by a run:
- A: 5 of 7 (F1, F2, F3, F4, F7). F5 is not counted: its bodies were run, but the defect is by reading and nothing planted passed.
- B: 6 of 8 (F1, F2, F4, F7, F8, F9).
- Unilateral and demonstrated: A 1 of 2 (F3); B 2 of 3 (F8, F9). No MAJOR is unilateral.
